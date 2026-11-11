// WG2 THE BAKE'S BYTES: `WG2B`, a little-endian header length,
// the header as JSON (the spec, the versions, the vector water and the sites) and the planes, each a typed array of
// the region's grid quantised to a fixed step. A runtime module: the terrain worker decodes it. The same bake encodes
// to the same bytes on every machine, and its print (FNV-1a of them) is what the manifest pins.
import { Field } from './field.js';
import { fnv1a } from '../../formats/fnv1a.js';
import { riverCourse } from './riverLaw.js';

export const BAKE_FORMAT = 1;
const MAGIC = 0x42324757;   // 'WG2B'

/** Each plane: its field, its store and the step a stored unit stands for (a value is round(v / step)); a `root` plane
 *  stores its square root, so a trickle and a great river both keep their digits. */
export const PLANES = Object.freeze([
  { name: 'elev', type: 'i16', step: 0.2 },
  { name: 'rock', type: 'u8', step: 1 },
  { name: 'soil', type: 'u8', step: 1 },
  { name: 'soilDepth', type: 'u8', step: 0.05 },
  { name: 'fertility', type: 'u8', step: 1 / 255 },
  { name: 'moisture', type: 'u8', step: 1 / 255 },
  { name: 'biome', type: 'u8', step: 1 },
  { name: 'water', type: 'u8', step: 1 },
  { name: 'lake', type: 'u16', step: 1 },
  { name: 'discharge', type: 'u16', step: 0.01, root: true },
  { name: 'table', type: 'u8', step: 0.5 },
  { name: 'temp', type: 'i16', step: 0.1 },
  { name: 'precip', type: 'u16', step: 1 },
  { name: 'humidity', type: 'u8', step: 1 / 255 },
  { name: 'exposure', type: 'u8', step: 1 / 255 },
  { name: 'solar', type: 'u8', step: 1 / 170 },
  { name: 'season', type: 'u8', step: 0.25 },
  { name: 'theatre', type: 'u8', step: 1 },
]);
const ARRAY = { i16: Int16Array, u8: Uint8Array, u16: Uint16Array };
const LIMIT = { i16: [-32768, 32767], u8: [0, 255], u16: [0, 65535] };
const quantise = (value, steps) => Math.round(value * steps) / steps;

/** The planes a client reads to stand the ground (the sampler: height, the biome's grain, the lakes; its rivers are the
 *  header's courses); the rest are the authoring tools' (the editor, the towns' sites, the plants). A lean bake carries
 *  these alone - a published tile's cut. */
export const RUNTIME = new Set(['elev', 'biome', 'lake']);
/** The bake as bytes; `lean`: the runtime planes alone. @param {ReturnType<import('./regionBake.js').bakeRegion>} bake
 *  @param {{ lean?: boolean }} [options] @returns {Uint8Array} */
export function encodeBake(bake, options = {}) {
  const { spec } = bake, w = spec.rect.w * spec.res, height = spec.rect.h * spec.res, planes = options.lean ? PLANES.filter((plane) => RUNTIME.has(plane.name)) : PLANES;
  const header = {
    format: BAKE_FORMAT, id: spec.id, rect: spec.rect, res: spec.res, seed: spec.seed, fit: spec.fit, generator: bake.generator, stages: bake.stages,
    ...(spec.tiling ? { tiling: spec.tiling, blend: spec.blend, core: spec.core } : {}),
    canon: bake.canon ?? null, planes: planes.map((plane) => plane.name),
    rivers: bake.rivers.map((river) => ({ id: river.id, order: river.order, into: river.into, raw: river.raw.map((point) => [quantise(point.x, 1024), quantise(point.y, 1024), quantise(point.q, 1000), quantise(point.s, 100)]) })),
    lakes: bake.lakes.map((lake) => ({ id: lake.id, kind: lake.kind, level: quantise(lake.level, 100), cells: lake.cells, x: quantise(lake.x, 64), y: quantise(lake.y, 64), inflow: quantise(lake.inflow, 1000) })),
    falls: bake.falls.map((fall) => ({ x: quantise(fall.x, 64), y: quantise(fall.y, 64), drop: quantise(fall.drop, 10), kind: fall.kind })),
    springs: bake.springs, resources: bake.resources, edits: bake.edits ?? null, towns: bake.towns ?? [],
    roads: (bake.roads ?? []).map((road) => ({ width: road.width, pts: road.pts.map((point) => [quantise(point[0], 1024), quantise(point[1], 1024), quantise(point[2], 100)]) })),
  };
  const text = new TextEncoder().encode(JSON.stringify(header)), pad = (4 - ((8 + text.length) % 4)) % 4;
  const sizes = planes.map((plane) => w * height * ARRAY[plane.type].BYTES_PER_ELEMENT);
  const pixels = spec.rect.w * spec.rect.h;
  const total = 8 + text.length + pad + sizes.reduce((a, b) => a + b, 0) + 2 * pixels;
  const out = new Uint8Array(total), view = new DataView(out.buffer);
  view.setUint32(0, MAGIC, true); view.setUint32(4, text.length, true);
  out.set(text, 8);
  let at = 8 + text.length + pad;
  planes.forEach((plane, i) => {
    const src = bake.fields[plane.name].data, arr = new ARRAY[plane.type](w * height);
    for (let k = 0; k < w * height; k++) {
      const stored = Math.round((plane.root ? Math.sqrt(Math.max(0, src[k])) : src[k]) / plane.step), [lo, hi] = LIMIT[plane.type];
      arr[k] = stored < lo ? lo : stored > hi ? hi : stored;
    }
    out.set(new Uint8Array(arr.buffer), at);
    at += sizes[i];
  });
  out.set(bake.bytes, at); at += pixels;
  out.set(bake.climates, at);
  return out;
}

/** @typedef {{ header: any, fields: Record<string, Field>, bytes: Uint8Array, climates: Uint8Array, print: string }} DecodedBake */

/** A bake from its bytes: the header and every plane as a Field of real values (Float32 for the measures, the ids as
 *  stored). Throws on a file that is not a bake of this format. @param {Uint8Array} bytes @returns {DecodedBake} */
export function decodeBake(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (view.getUint32(0, true) !== MAGIC) throw new Error('wg2: not a bake');
  const len = view.getUint32(4, true), header = JSON.parse(new TextDecoder().decode(bytes.subarray(8, 8 + len)));
  if (header.format !== BAKE_FORMAT) throw new Error(`wg2: bake format ${header.format}`);
  const w = header.rect.w * header.res, height = header.rect.h * header.res, frame = { x0: header.rect.x, y0: header.rect.y, res: header.res };
  let at = 8 + len + ((4 - ((8 + len) % 4)) % 4);
  /** @type {Record<string, Field>} */
  const fields = {};
  for (const plane of PLANES.filter((candidate) => header.planes.includes(candidate.name))) {
    const Arr = ARRAY[plane.type], n = w * height, raw = new Arr(bytes.buffer.slice(bytes.byteOffset + at, bytes.byteOffset + at + n * Arr.BYTES_PER_ELEMENT));
    at += n * Arr.BYTES_PER_ELEMENT;
    if (plane.step === 1) { const field = new Field(w, height, frame, /** @type {any} */ (Arr)); field.data.set(/** @type {any} */ (raw)); fields[plane.name] = field; continue; }
    const field = new Field(w, height, frame, Float32Array);
    for (let k = 0; k < n; k++) { const value = raw[k] * plane.step; field.data[k] = plane.root ? value * value : value; }
    fields[plane.name] = field;
  }
  const pixels = header.rect.w * header.rect.h;
  // the rivers' courses made again from their cells (hydrology.js riverCourse): [x, y, q, s, w, d] a point
  for (const river of header.rivers) river.pts = riverCourse(river.raw.map(([x, y, discharge, surface]) => ({ x, y, q: discharge, s: surface }))).map((point) => [point.x, point.y, point.q, point.s, point.w, point.d]);
  const out = { header, fields, bytes: bytes.slice(at, at + pixels), climates: bytes.slice(at + pixels, at + 2 * pixels), print: bakePrint(bytes) };
  return out;
}

/** The bake's print: FNV-1a of its bytes, hex. @param {Uint8Array} bytes */
export const bakePrint = (bytes) => fnv1a(bytes).toString(16).padStart(8, '0');

/** A bake's bytes with its towns replaced and every plane as it was: the header written again (its length and padding
 *  with it), the rest copied. The town editor stands a town laid out by hand in the live world this way, its ground's
 *  pads with it, without baking the region again. @param {Uint8Array} bytes @param {any[]} towns */
export function withTowns(bytes, towns) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (view.getUint32(0, true) !== MAGIC) throw new Error('wg2: not a bake');
  const len = view.getUint32(4, true), header = JSON.parse(new TextDecoder().decode(bytes.subarray(8, 8 + len)));
  const body = bytes.subarray(8 + len + ((4 - ((8 + len) % 4)) % 4));
  const text = new TextEncoder().encode(JSON.stringify({ ...header, towns })), pad = (4 - ((8 + text.length) % 4)) % 4;
  const out = new Uint8Array(8 + text.length + pad + body.length), outView = new DataView(out.buffer);
  outView.setUint32(0, MAGIC, true); outView.setUint32(4, text.length, true);
  out.set(text, 8); out.set(body, 8 + text.length + pad);
  return out;
}
/** A bake's header alone, its planes unread. @param {Uint8Array} bytes */
export function bakeHeader(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (view.getUint32(0, true) !== MAGIC) throw new Error('wg2: not a bake');
  return JSON.parse(new TextDecoder().decode(bytes.subarray(8, 8 + view.getUint32(4, true))));
}
