// World of Daggerfall's placement as the JS runs it (src/world/worldOfDaggerfall/: wodLocationData.js,
// wodLocationPack.js, wodLocationObjects.js, wodLocationLoader.js, worldOfDaggerfall.js WodWorld) over the repo's
// vendored mod data (vendor/world-of-daggerfall): every prefab read, every region pack decoded, the readers' number
// grammar, every object classified and transformed, and a few hundred tiles picked, flattened and placed with stub
// map data, ground and callbacks (`tileOf`, `samplesOf`, `pathsOf`, `clearOf`, the Rust test's same).
import './_worldpins.mjs';
import { readFileSync, readdirSync } from 'node:fs';
import { fnv } from './_util.mjs';

const D = await import('../../../src/world/worldOfDaggerfall/wodLocationData.js');
const P = await import('../../../src/world/worldOfDaggerfall/wodLocationPack.js');
const O = await import('../../../src/world/worldOfDaggerfall/wodLocationObjects.js');
const L = await import('../../../src/world/worldOfDaggerfall/wodLocationLoader.js');
const W = await import('../../../src/world/worldOfDaggerfall/worldOfDaggerfall.js');

const VENDOR = new URL('../../../vendor/world-of-daggerfall/', import.meta.url);
const f32h = (v) => fnv(Float32Array.from(v));
const f64h = (v) => fnv(Float64Array.from(v));
const i32h = (v) => fnv(Int32Array.from(v));
const strh = (v) => fnv(new TextEncoder().encode(v.join('\n')));

export const NUMBERS = ['0', '-0', ' 42 ', '+7', '2147483647', '2147483648', '-2147483648', '-2147483649', '007', '1.5', '625450-103', '', ' ', '1,234.5', '.5', '5.', '1e3', '-1.25E-2', '3.4e39', '1e', 'abc', '\t9\n', '0x10', '00000000000000000000001'];
export const NAMES = ['41130', '-5', '210.3', '216.0', '479.1', '357.6', '199.2', '1.2.3', '1.', 'x', '201.4', ' 12 '];
/** The stub map data of a tile. */
export const tileOf = (x, y) => ({ mapPixelX: x, mapPixelY: y, hasLocation: (x + y) % 7 === 0, worldHeight: (x * 3 + y) % 5, regionIndex: [31, 3, 17, 29, 5][(x + 2 * y) % 5] });
export const pathsOf = (x, y) => ((x * 31 + y * 17) % 11 === 0 ? 257 : 0);
export const clearOf = (name, prefab, rect) => rect.x % 3 !== 0;
/** The stub ground of a tile: 129 x 129 floats. */
export function samplesOf(px, py) {
  const s = new Float32Array(129 * 129);
  for (let k = 0; k < s.length; k++) s[k] = Math.fround(0.005 + ((Math.imul(k + px * 7 + py * 13, 2654435761) >>> 0) % 1000) / 40000);
  return s;
}

export default async function () {
  const prefabNames = readdirSync(new URL('LocationPrefab/', VENDOR)).filter((n) => n.endsWith('.txt')).sort(D.ntfsCompare);
  const texts = new Map(prefabNames.map((n) => [n.replace(/\.txt$/, ''), readFileSync(new URL(`LocationPrefab/${n}`, VENDOR), 'utf8')]));
  const prefabs = [...texts].map(([name, t]) => {
    const p = D.loadLocationPrefab(t);
    const o = p.obj;
    const classes = o.map((x) => O.classifyObject(x));
    return {
      name,
      size: [p.height, p.width, o.length],
      ints: i32h(o.flatMap((x) => [x.type, x.objectID])),
      names: strh(o.map((x) => x.name)),
      floats: f32h(o.flatMap((x) => [x.pos.x, x.pos.y, x.pos.z, x.scale.x, x.scale.y, x.scale.z, x.rot.x, x.rot.y, x.rot.z, x.rot.w])),
      valid: o.map((x) => (D.validateValue(x.type, x.name) ? 1 : 0)).join(''),
      classes: f64h(classes.flatMap((c) => (c.kind === 'model' ? [0, c.modelId ?? -1] : [1, c.archive, c.record, +c.visible, +c.light, +c.animal, +c.treasure, ...c.spawners.flatMap((s) => [s.spawnType, s.enemyID, s.questID])]))),
      matrices: f32h(o.flatMap((x) => [...O.objectMatrix([x.pos.x, x.pos.y, x.pos.z], x.rot, x.scale)])),
      normals: f32h(o.flatMap((x) => [...(O.objectNormalMatrix(x.rot, x.scale) ?? [-1])])),
    };
  });
  const regionFiles = readdirSync(new URL('Locations/', VENDOR)).filter((n) => n.endsWith('.bin'));
  const regions = regionFiles.map((n) => Number(n.replace(/\.bin$/, ''))).sort((a, b) => a - b);
  const bytesOf = (r) => new Uint8Array(readFileSync(new URL(`Locations/${r}.bin`, VENDOR)));
  const packs = regions.map((r) => {
    const b = bytesOf(r);
    const d = P.decodeRegionPack(b);
    const files = d.files.map((f) => ({ file: f.file, instances: Array.from({ length: f.count }) }));
    let k = 0;
    for (const f of files) for (let i = 0; i < f.instances.length; i++, k++) f.instances[i] = { name: d.name[k], prefab: d.prefab[k], type: d.type[k], worldX: d.worldX[k], worldY: d.worldY[k], terrainX: d.terrainX[k], terrainY: d.terrainY[k], locationID: d.locationID[k] };
    return {
      region: r,
      count: d.count,
      files: strh(d.files.map((f) => `${f.file}:${f.count}`)),
      strings: strh([...d.name, ...d.prefab]),
      ints: i32h([...d.type, ...d.worldX, ...d.worldY, ...d.terrainX, ...d.terrainY, ...d.locationID]),
      roundTrip: fnv(P.encodeRegionPack(d.region, files)) === fnv(b),
    };
  });
  const numbers = NUMBERS.map((s) => [D.tryParseInt32(s), D.tryParseSingle(s)]);
  const lights = [];
  for (let r = -2; r <= 35; r++) {
    const p = O.wodLightProperties(r);
    lights.push(p.range, p.intensity, ...p.color, ...O.wodLightPosition([1.5, 2, -3], r, { w: 1, h: 2.6 }, 1.5));
  }
  const sources = { regions: () => regions, pack: async (r) => (regions.includes(r) ? bytesOf(r) : null), prefabs: async () => texts };
  const tiles = {};
  for (const mountains of [false, true]) {
    const w = new W.WodWorld(sources, { online: true, mountains, warn: () => {} });
    await w.open();
    const s = w.session;
    const pix = [];
    for (let i = 0; i < s.count && pix.length < 600; i += 173) pix.push([s.worldX[i], s.worldY[i]]);
    pix.push([-1, 5], [1000, 3], [0, 0]);
    const rows = pix.map(([x, y]) => {
      const tile = tileOf(x, y);
      const picks = w.picksFor(tile, pathsOf, clearOf);
      const plain = w.picksFor(tile, null, null);
      const samples = samplesOf(x, y);
      const { averages, locationRect } = L.applyPicks(samples, picks, 0);
      const pl = w.placements(picks, averages);
      return [
        x,
        y,
        i32h(picks.flatMap((p) => [p.index, +p.flatten, p.rect.x, p.rect.y, p.rect.width, p.rect.height, p.locationID])),
        i32h(plain.map((p) => p.index)),
        f32h([...averages, ...(locationRect ? [locationRect.xMin, locationRect.xMax, locationRect.yMin, locationRect.yMax] : [])]),
        fnv(samples),
        f32h([
          ...pl.models.flatMap((m) => [m.modelId, m.objectID, m.pick, ...m.matrix, ...(m.normalMatrix ?? [])]),
          ...[pl.flats, pl.lights, pl.animals].flatMap((l) => [-1, ...l.flatMap((f) => [f.archive, f.record, ...f.base, f.scale.x, f.scale.y, f.scale.z])]),
          ...pl.spawners.flatMap((p) => [p.spawnType, p.enemyID, p.questID, p.archive, p.record, ...p.base, p.scaleY, +p.treasure, p.locationID, p.objectID]),
          +pl.stopped,
        ]),
      ];
    });
    tiles[mountains ? 'mountains' : 'plain'] = { count: s.count, regions: s.regions, mountainPixels: fnv(w.mountainPixels()), rows };
  }
  const flat = Float32Array.from([1, 2, 3, 4, 5, 6]);
  return {
    prefabs,
    packs,
    numbers: f64h(numbers.flat()),
    validate: NAMES.flatMap((n) => [0, 1, 2].map((t) => (D.validateValue(t, n) ? 1 : 0))).join(''),
    ntfs: strh(['b', 'A', 'Bandits_1', 'rocks', 'ROCKS_2', 'a_b', 'a-b', 'Z'].sort(D.ntfsCompare)),
    lights: f64h(lights),
    seat: f64h([O.rockSeatDrop(10, 9), O.rockSeatDrop(10, 12), O.rockSeatDrop(NaN, 1), O.rockSeatDrop(3, 2.6)]),
    lightColors: f32h(W.wodLightColors(4, 1, flat, [9, 8, 7])),
    distances: f32h([[1, 1], [0, 0], [20, 3], [5, 30], [127, 127], [7, 9]].map(([x, y]) => L.distanceFromRect({ x: 5, y: 6, width: 4, height: 3 }, x, y))),
    tiles,
  };
}
