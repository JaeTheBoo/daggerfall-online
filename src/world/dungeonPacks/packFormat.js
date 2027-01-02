// @ts-check
// A dungeon pack as Daggerfall Dungeon Maker writes it: `pack.json`, checked whole before anything is laid from it, and
// its models' geometry. The files ship with the game, but a pack somebody edited by hand must fail with a plain reason,
// not lay a broken dungeon. Pure: the page and the game server both read packs through here.
import { PACK_ENTRANCES_FROM, PACK_ITEMS_MAX } from './packNumbers.js';

export const DUNGEON_PACK_FORMAT = 'daggerfall-dungeon-pack';
/** The newest format this build reads. */
export const PACK_FORMAT_VERSION = 1;

/** The most steps an animation has, and the longest one of them lasts, in seconds. */
const STEPS_MAX = 100;
const STEP_SECONDS_MAX = 3600;
/** A corner of an entrance's land stands at most this far off the level ground, in centimetres. */
const LAND_CM_MAX = 10_000;
/** Corners to a side of a one-block entrance's land. */
export const LAND_CORNERS = 17;

/** @typedef {{ do: 'move'|'turn'|'wait', by: readonly number[], seconds: number }} PackStep */
/** @typedef {{ active: boolean, steps: readonly PackStep[] }} PackAnimation */
/** @typedef {{ scale?: readonly number[], passable?: boolean, animation?: PackAnimation, toggles?: number }} PackExtras */
/** @typedef {{ id: number, block: string, name: string, random: boolean, start: boolean, triangles: number, monsters: number, objects: ReadonlyMap<number, PackExtras> }} PackCell */
/** @typedef {{ id: number, block: string, name: string, random: boolean, land: readonly (readonly number[])[], objects: ReadonlyMap<number, PackExtras> }} PackEntrance */

/** @param {boolean} ok @param {string} what */
function need(ok, what) {
  if (!ok) throw new Error(`dungeon pack: ${what}`);
}
/** @param {any} v @param {string} what @returns {any[]} */
const list = (v, what) => {
  const items = v ?? [];
  need(Array.isArray(items), `${what} is not a list`);
  return items;
};
/** @param {any} v */
const text = (v) => (typeof v === 'string' ? v : '');
/** @param {any} v @param {number} least @param {number} most */
const whole = (v, least, most) => Number.isInteger(v) && v >= least && v <= most;
/** @param {any} v @param {number} n */
const numbers = (v, n) => Array.isArray(v) && v.length === n && v.every((x) => Number.isFinite(x));

/** A file inside the pack's folder: a plain relative path in one of its own folders. @param {any} v */
const packFile = (v) => typeof v === 'string' && /^(?:models|pictures|music|sky)\/[\w-]+(?:\.[\w-]+)+$/.test(v);
/** @param {any} v @param {string} what @returns {?string} */
function optionalFile(v, what) {
  if (v == null) return null;
  need(packFile(v), `${what} names ${JSON.stringify(v)}, which is no file of a pack`);
  return v;
}

/** @param {any} v @param {string} where @returns {PackAnimation} */
function readAnimation(v, where) {
  const steps = list(v?.steps, `${where}: steps`);
  need(steps.length > 0 && steps.length <= STEPS_MAX, `${where}: ${steps.length} animation steps`);
  const read = steps.map((s) => {
    need(['move', 'turn', 'wait'].includes(s?.do), `${where}: an animation step that does ${JSON.stringify(s?.do)}`);
    need(Number.isFinite(s.seconds) && s.seconds > 0 && s.seconds <= STEP_SECONDS_MAX, `${where}: a step of ${s.seconds} seconds`);
    need(numbers(s.by, 3), `${where}: a step with no direction`);
    return Object.freeze({ do: s.do, by: Object.freeze([...s.by]), seconds: s.seconds });
  });
  return Object.freeze({ active: v.active === true, steps: Object.freeze(read) });
}

/** @param {any} v @param {string} where @returns {PackExtras} */
function readExtras(v, where) {
  /** @type {PackExtras} */
  const out = {};
  if (v?.scale != null) {
    need(numbers(v.scale, 3) && v.scale.every((/** @type {number} */ s) => s > 0), `${where}: a scale of ${JSON.stringify(v.scale)}`);
    out.scale = Object.freeze([...v.scale]);
  }
  if (v?.passable === true) out.passable = true;
  if (v?.animation != null) out.animation = readAnimation(v.animation, where);
  if (v?.toggles != null) {
    need(whole(v.toggles, 0, 2 ** 31), `${where}: switches no object`);
    out.toggles = v.toggles;
  }
  return Object.freeze(out);
}

/** What a block cannot say about its objects, by their place in it. @param {any} v @param {string} block @returns {ReadonlyMap<number, PackExtras>} */
function readObjects(v, block) {
  const objects = new Map(
    Object.entries(v ?? {}).map(([position, extras]) => {
      need(/^\d{1,10}$/.test(position), `${block}: an object at ${JSON.stringify(position)}`);
      return [Number(position), readExtras(extras, `${block}, object ${position}`)];
    }),
  );
  for (const [position, extras] of objects)
    if (extras.toggles != null) need(!!objects.get(extras.toggles)?.animation, `${block}, object ${position}: switches an object with no animation`);
  return objects;
}

/** @param {any} c @returns {PackCell} */
function readCell(c) {
  const block = text(c?.block);
  need(/^[A-Z0-9]{1,8}\.RDB$/.test(block), `a cell's block is named ${JSON.stringify(c?.block)}`);
  const objects = readObjects(c.objects, block);
  const count = (/** @type {any} */ v) => (whole(v, 0, 2 ** 31) ? v : 0);
  return Object.freeze({
    id: Number(c.id) || 0, block, name: text(c.name) || block, random: c.random === true, start: c.start === true,
    triangles: count(c.triangles), monsters: count(c.monsters), objects,
  });
}

/** @param {any} e @returns {PackEntrance} */
function readEntrance(e) {
  const block = text(e?.block);
  need(/^[A-Z0-9]{1,8}\.RMB$/.test(block), `an entrance's block is named ${JSON.stringify(e?.block)}`);
  const land = list(e.land, `${block}: land`).map((corner) => {
    const [column, row, height] = numbers(corner, 3) ? corner : [];
    const stands = whole(column, 0, LAND_CORNERS - 1) && whole(row, 0, LAND_CORNERS - 1) && whole(height, -LAND_CM_MAX, LAND_CM_MAX);
    need(stands, `${block}: a corner of land at ${JSON.stringify(corner)}`);
    return Object.freeze([column, row, height]);
  });
  const objects = readObjects(e.objects, block);
  return Object.freeze({ id: Number(e.id) || 0, block, name: text(e.name) || block, random: e.random === true, land: Object.freeze(land), objects });
}

/** The Daggerfall song a dungeon names, as MIDI.BSA files it, or null. The file has Daggerfall Unity's name for it.
 *  @param {any} song */
const songFile = (song) => (/^[a-z0-9_]{1,16}$/i.test(text(song)) ? `${song.toUpperCase()}.HMI` : null);

/** @typedef {{ x: number, z: number, block: string, start: boolean }} PackPlace */
/** @typedef {{ id: number, name: string, dungeonType: number, blocks: readonly PackPlace[], exterior: ?{ width: number, height: number, blocks: readonly string[] }, song: ?string, music: ?string, sky: ?string }} PackDungeon */
/** @param {any} d @returns {PackDungeon} */
function readDungeon(d) {
  const name = text(d?.name);
  need(!!name, 'a dungeon with no name');
  const blocks = list(d.blocks, `${name}: blocks`).map((b) => {
    need(whole(b?.x, -128, 127) && whole(b?.z, -128, 127) && !!text(b?.block), `${name}: a block at ${JSON.stringify([b?.x, b?.z])}`);
    return Object.freeze({ x: b.x, z: b.z, block: b.block, start: b.start === true });
  });
  need(blocks.filter((b) => b.start).length === 1, `${name}: it needs one block the player arrives in`);
  const ext = d.exterior ?? null;
  if (ext) {
    const right = whole(ext.width, 1, 8) && whole(ext.height, 1, 8) && list(ext.blocks, `${name}: exterior`).length === ext.width * ext.height && ext.blocks.every(text);
    need(right, `${name}: an exterior that is not whole`);
  }
  return Object.freeze({
    id: Number(d.id) || 0, name, dungeonType: whole(d.dungeonType, 0, 255) ? d.dungeonType : 0, blocks: Object.freeze(blocks),
    exterior: ext && Object.freeze({ width: ext.width, height: ext.height, blocks: Object.freeze([...ext.blocks]) }),
    song: songFile(d.song), music: optionalFile(d.music, `${name}: music`), sky: optionalFile(d.sky, `${name}: sky`),
  });
}

/** @typedef {{ id: number, name: string, file: string, offset: number, length: number, triangles: number }} PackModel */
/** @param {any} m @returns {PackModel} */
function readModel(m) {
  const right = whole(m?.id, 0, 2 ** 32) && packFile(m.file) && whole(m.offset, 0, 2 ** 31) && whole(m.length, 20, 2 ** 31);
  need(right, `a model that is not whole: ${JSON.stringify(m?.id)}`);
  return Object.freeze({ id: m.id, name: text(m.name), file: m.file, offset: m.offset, length: m.length, triangles: Number(m.triangles) || 0 });
}

/** A picture of the pack's own in `file`, or one of Daggerfall's, which no pack holds: its archive and record in `from`.
 *  @typedef {{ file: string | null, from: readonly [number, number] | null, width: number, height: number, seeThrough: boolean }} PackPicture */
/** @param {any} p @returns {PackPicture} */
function readPicture(p) {
  const named = p?.file === undefined && Array.isArray(p?.from) && p.from.length === 2 && whole(p.from[0], 0, 999) && whole(p.from[1], 0, 255);
  need((named || packFile(p?.file)) && whole(p.width, 1, 8192) && whole(p.height, 1, 8192), `a picture that is not whole: ${JSON.stringify(p?.file ?? p?.from)}`);
  return Object.freeze({
    file: named ? null : p.file, from: named ? Object.freeze(/** @type {[number, number]} */ ([p.from[0], p.from[1]])) : null,
    width: p.width, height: p.height, seeThrough: p.seeThrough === true,
  });
}

/** @typedef {{ id: string, title: string, author: string, version: string, share: number, provinces: readonly string[], cells: readonly PackCell[], entrances: readonly PackEntrance[], dungeons: readonly PackDungeon[], models: readonly PackModel[], pictures: readonly PackPicture[] }} DungeonPack */
/**
 * A pack's `pack.json`, checked and frozen. Throws an Error that says what is wrong with it.
 * @param {any} json
 * @returns {DungeonPack}
 */
export function readDungeonPack(json) {
  need(json?.format === DUNGEON_PACK_FORMAT, 'the file is no dungeon pack');
  need(whole(json.formatVersion, 1, PACK_FORMAT_VERSION), `format ${json.formatVersion}, which this game does not read`);
  need(/^[a-z0-9][a-z0-9-]{0,63}$/.test(text(json.id)), `the id ${JSON.stringify(json.id)}`);
  const cells = list(json.cells, 'cells').map(readCell);
  const entrances = list(json.entrances, 'entrances').map(readEntrance);
  const models = list(json.models, 'models').map(readModel);
  const pictures = list(json.pictures, 'pictures').map(readPicture);
  need(cells.length <= PACK_ENTRANCES_FROM, `${cells.length} cells`);
  need(entrances.length <= PACK_ITEMS_MAX - PACK_ENTRANCES_FROM, `${entrances.length} entrances`);
  need(models.length <= PACK_ITEMS_MAX && pictures.length <= PACK_ITEMS_MAX, `${models.length} models and ${pictures.length} pictures`);
  const blocks = [...cells, ...entrances].map((b) => b.block);
  need(new Set(blocks).size === blocks.length, 'two of its blocks have one name');
  const percent = Number(json.draw?.share);
  return Object.freeze({
    id: json.id, title: text(json.title) || json.id, author: text(json.author), version: text(json.version),
    share: percent >= 0 && percent <= 100 ? percent / 100 : 0, // the file says it in percent
    provinces: Object.freeze(list(json.draw?.provinces, 'provinces').filter((p) => typeof p === 'string')),
    cells: Object.freeze(cells), entrances: Object.freeze(entrances), dungeons: Object.freeze(list(json.dungeons, 'dungeons').map(readDungeon)),
    models: Object.freeze(models), pictures: Object.freeze(pictures),
  });
}

/** "DDMM", the first word of a model. */
const MODEL_MAGIC = 0x4d4d4444;
const MODEL_VERSION = 1;
const HEADER_BYTES = 20;
const PART_BYTES = 12;

/**
 * A model out of its bundle, in the shape of a registered model (world/customModels.js): metres in Unity's frame, each
 * part wearing record 0 of the archive `archiveOf` gives its picture. Throws where the bytes are no such model.
 * @param {Uint8Array} bytes the bundle, inflated @param {{ offset: number, length: number, name?: string }} model
 * @param {(picture: number) => number} archiveOf
 */
export function decodePackModel(bytes, { offset, length, name = '' }, archiveOf) {
  need(offset + length <= bytes.byteLength, `model ${name} runs past its file`);
  // a copy, so that the arrays below start on their own numbers' bounds; node's Buffer would share its memory on a slice
  const { buffer } = new Uint8Array(bytes.subarray(offset, offset + length));
  const view = new DataView(buffer);
  need(view.getUint32(0, true) === MODEL_MAGIC && view.getUint32(4, true) === MODEL_VERSION, `model ${name} is not one this game reads`);
  const [vertexCount, indexCount, partCount] = [8, 12, 16].map((at) => view.getUint32(at, true));
  const at = { positions: HEADER_BYTES + partCount * PART_BYTES, uvs: 0, normals: 0, indices: 0 };
  at.uvs = at.positions + vertexCount * 12;
  at.normals = at.uvs + vertexCount * 8;
  at.indices = at.normals + vertexCount * 4;
  need(at.indices + indexCount * 4 === length, `model ${name} is not whole`);
  const indices = new Uint32Array(buffer, at.indices, indexCount);
  need(indices.every((i) => i < vertexCount), `model ${name} names a corner it has not`);
  const packed = new Int8Array(buffer, at.normals, vertexCount * 4);
  const normals = new Float32Array(vertexCount * 3);
  for (let v = 0; v < vertexCount; v++) {
    const [x, y, z] = [packed[v * 4], packed[v * 4 + 1], packed[v * 4 + 2]];
    const size = Math.hypot(x, y, z) || 1;
    normals.set([x / size, y / size, z / size], v * 3);
  }
  const subMeshes = Array.from({ length: partCount }, (_, i) => {
    const part = HEADER_BYTES + i * PART_BYTES;
    const [picture, startIndex, count] = [0, 4, 8].map((o) => view.getUint32(part + o, true));
    need(startIndex + count <= indexCount && count % 3 === 0, `model ${name} has a part that is not whole`);
    return { textureArchive: archiveOf(picture), textureRecord: 0, startIndex, primitiveCount: count / 3 };
  });
  return {
    positions: new Float32Array(buffer, at.positions, vertexCount * 3),
    normals,
    uvs: new Float32Array(buffer, at.uvs, vertexCount * 2),
    indices,
    subMeshes,
    doors: [],
  };
}
