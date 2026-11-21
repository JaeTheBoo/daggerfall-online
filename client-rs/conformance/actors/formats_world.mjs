// A mod's world data (src/formats/worldData/worldDataJson.js canonicalJson, patchJson and jsonAt; worldDataPack.js
// its rows, references and rebuild) over scripted and seeded documents and packs, good and broken. The classic
// blocks and locations a pack is laid over are small built ones; the case holds their DFU JSON as the JS makes it,
// which the Rust's ClassicSource answers. A JS error is `{ err: message }`. tests/formats_world.rs replays the cases.
import { part, rng } from './enc.mjs';
import { canonicalJson, patchJson, jsonAt, blockToDfuJson, locationToDfuJson } from '../../../src/formats/worldData/worldDataJson.js';
import { ROW_CODECS, runLength, openWorldDataPack, PACK_FORMAT } from '../../../src/formats/worldData/worldDataPack.js';

const P = part('formats_world');
const R = rng(0x3d3d);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
const tryOr = (f) => {
  try {
    return { ok: f() };
  } catch (e) {
    return { err: e.message };
  }
};

// ---- canonical JSON, jsonAt ----------------------------------------------------------------------------------------
const VALUES = [
  null, true, 0, -1.5, 1e21, 1e-7, 123456789.125, 'a"b\\c\n\u0001é😀', [], {}, [1, [2, [3]]], { b: 1, a: 2, A: 3, _: 4 },
  { '😀': 1, '￿': 2, z: { y: [null, { x: 'w' }] } }, { 10: 'ten', 2: 'two', a: 'a' },
];
for (const v of VALUES) P.put('canonical', { v }, canonicalJson(v));
const DOC = { a: [1, { b: [2, 3, { c: 'x' }] }], d: { e: null, 5: 'five' } };
for (const path of [[], ['a'], ['a', 1, 'b', 2, 'c'], ['a', '1', 'b'], ['d', 'e'], ['d', 'e', 'f'], ['d', 5], ['d', '5'], ['x'], ['a', 9], ['a', 0, 'z']])
  {
    const at = jsonAt(DOC, path);
    P.put('jsonAt', { v: DOC, path }, at === undefined ? { undefined: true } : at);
  }

// ---- patchJson -----------------------------------------------------------------------------------------------------
const patch = (base, ops, srcs = null) => {
  const resolve = srcs && ((ref) => jsonAt(srcs, ref.path ?? []));
  P.put('patch', { base, ops, srcs }, tryOr(() => patchJson(base, ops, resolve)));
};
const BASE = { Name: 'B', List: [1, 2, 3, 4], Obj: { k: 'v', n: [0, { deep: 1 }] }, Empty: [] };
const SCRIPTED = [
  [['s', ['Name'], 'C']], [['s', [], { whole: 1 }]], [['d', []]], [['s', ['New'], [1]]], [['d', ['Obj', 'k']]],
  [['d', ['Obj', 'zz']]], [['d', ['List', 0]]], [['i', ['List', 0], 9]], [['i', ['List', 4], 9]], [['i', ['List', 5], 9]],
  [['i', ['List', -1], 9]], [['i', ['Obj', 0], 9]], [['r', ['List', 3]]], [['r', ['List', 4]]], [['r', ['Obj', 'k']]],
  [['s', ['List', 4], 0]], [['s', ['List', 3], 0]], [['s', ['List', '2'], 'two']], [['s', ['List', 1.5], 'half']],
  [['s', ['Obj', 'n', 1, 'deep'], 2]], [['s', ['Name', 'x'], 1]], [['s', ['Nope', 'x'], 1]], [['q', ['Name'], 1]],
  [['i', ['List', '1'], 7], ['r', ['List', '0']]], [['i', ['Empty', 0], { a: [] }], ['s', ['Empty', 0, 'a'], 3]],
  [['cs', ['Name'], { path: ['x'] }]], [['ci', ['List', 0], { path: ['y', 1] }]], [['cs', ['Obj'], { path: ['nope'] }]],
  [['s', ['Obj', 'n', 0], 0]], [['s', ['List', 'length'], 0]],
];
for (const ops of SCRIPTED) patch(BASE, ops, ops.some((o) => o[0][0] === 'c') ? { x: 'copied', y: [0, { z: 1 }] } : null);
patch(BASE, [['cs', ['Name'], { path: ['x'] }]]);
const randomValue = (d = 0) => {
  const r = R();
  if (d > 2 || r < 0.4) return pick([0, 1, 2.5, 'a', 'b', null, true]);
  if (r < 0.7) return Array.from({ length: Math.floor(R() * 4) }, () => randomValue(d + 1));
  return Object.fromEntries(Array.from({ length: Math.floor(R() * 4) }, () => [pick(['a', 'b', 'c', 'd']), randomValue(d + 1)]));
};
const randomPath = (v, d = 0) => {
  if (d > 3 || v === null || typeof v !== 'object' || (d > 0 && R() < 0.3)) return [];
  const keys = Array.isArray(v) ? [...v.keys(), v.length] : [...Object.keys(v), 'z'];
  const k = pick(keys);
  return [k, ...randomPath(v[k], d + 1)];
};
for (let i = 0; i < 150; i++) {
  const base = { a: randomValue(), b: [randomValue(), randomValue()], c: randomValue() };
  const ops = Array.from({ length: 1 + Math.floor(R() * 3) }, () => {
    const kind = pick(['s', 's', 'd', 'i', 'r']);
    const path = randomPath(base);
    return kind === 's' || kind === 'i' ? [kind, path, randomValue()] : [kind, path];
  });
  patch(base, ops);
}

// ---- record rows ----------------------------------------------------------------------------------------------------
const ROWS = {
  $m: [[101, 0, 1, 2, 3, 0, 90, 0], [102, 1, 1, 2, 3, 4, 5, 6, 5, 2, 3], [103, 1, 1, 2, 3, 4, 5, 6, 7, 1, 2, 3], [104, 1, 1, 2, 3, 4, 5, 6, 2], [105]],
  $f: [[1, 2, 3, 4, 210, 5], [1, 2, 3, 4, 210, 5, 7, 8], [], [0, null, 3]],
  $d: [[1, 2, 3, 4, 512, 0, 1], [9]],
  $3: [[1, 2, 3], [4]],
  $b: [[1, 2, 3, 4, 'House2', 5], [1, 2, 3, 4, 18, 5], [1]],
  $t: [[3, 4, 1, 0], [3, 4, 0, 1], [3, 4, true, '1'], [1]],
  $g: [7, 0],
};
for (const [k, rows] of Object.entries(ROWS)) for (const row of rows) P.put('row', { k, row }, clone(ROW_CODECS[k](row))); // as JSON: an undefined field is never written
for (const a of [[], [1], [1, 1, 1, 2, 2, 1], [0, 0, 0, 0, 5]]) P.put('runLength', { a }, runLength(a));

// ---- a pack laid over built classic blocks and locations ------------------------------------------------------------
const NAMES = ['BLOCK00.RMB', 'BLOCK01.RMB', 'DUNG02.RDB', 'BLOCK03.RMB', 'GONE04.RMB'];
const blockOf = (i) => (i < 4 ? { type: 99, position: i * 10, index: i, name: NAMES[i], rdiBlock: { data: [i, i + 1] } } : null);
const classic = [0, 1, 2, 3, 4].map((i) => ({ index: i, name: NAMES[i], json: blockOf(i) && blockToDfuJson(blockOf(i)) }));
const locOf = (region, index) =>
  region === 9
    ? null
    : {
        loaded: true, name: `Town ${region}-${index}`, regionName: 'Region', hasDungeon: false,
        mapTableData: { mapId: region * 1000 + index, latitude: 1, longitude: 2, locationType: 0, dungeonType: 0, discovered: false, key: 0 },
        exterior: { buildingCount: 0, buildings: [], exteriorData: { anotherName: 'X', mapId: 1, locationId: 2, width: 1, height: 1, portTownAndUnknown: 0, blockNames: ['BLOCK00.RMB'] } },
        climate: { worldClimate: 1, climateType: 0, natureArchive: 504, groundArchive: 2, skyBase: 3, people: 0 },
        politic: 7, regionIndex: region, locationIndex: index,
      };
const locations = [[1, 2], [3, 4]].map(([r, i]) => ({ region: r, index: i, name: locOf(r, i).name, json: locationToDfuJson(locOf(r, i)) }));
const env = { blocks: { getBlockName: (i) => NAMES[i] ?? null, readClassicBlock: blockOf } };
const maps = { readClassicLocation: locOf };
const PACK = {
  format: PACK_FORMAT,
  vendor: 'tester',
  mod: { title: 'T', version: '1', author: 'A' },
  classicNames: { 1: 'BLOCK01.RMB', 3: 'WRONG.RMB' },
  nodes: [
    { Kind: 'shared', Models: { $m: [[101, 0, 1, 2, 3, 0, 90, 0], { ModelId: 'x', Whole: true }] } },
    JSON.stringify({ Tiles: { $t: [[1, 2, 1, 0]] }, Auto: { $r: [0, 3, 7, 2] } }),
    { $n: 0, $o: [['s', ['Kind'], 'edited']] },
    { $c: [1, ['RdiBlock', 'Data']] },
    { $c: [3, ['Name']] },
    { $q: 1 },
  ],
  files: {
    'b0.json': ['sha0', ['b', 'BLOCK00.RMB', 0], [['s', ['Extra'], { $n: 0 }], ['s', ['More'], { $n: 1 }]]],
    'b1.json': JSON.stringify(['sha1', ['b', 'BLOCK01.RMB', 1], [['sr', ['RdiBlock', 'Data'], [0, [5, 6]]], ['i', ['RdiBlock', 'Data', 0], { $n: 2 }]]]),
    'from-b1.json': ['sha2', ['f', 'b1.json'], [['s', ['Name'], 'Derived'], ['s', ['Copy'], { $n: 3 }]]],
    'from-from.json': ['sha3', ['f', 'from-b1.json'], [['d', ['Copy']]]],
    'wrong-name.json': ['sha4', ['b', 'NOT00.RMB', 0], []],
    'gone.json': ['sha5', ['b', 'GONE04.RMB', 4], []],
    'bad-classic.json': ['sha6', ['b', 'BLOCK00.RMB', 0], [['s', ['X'], { $n: 4 }]]],
    'unknown-ref.json': ['sha7', ['b', 'BLOCK00.RMB', 0], [['s', ['X'], { $n: 5 }]]],
    'no-node.json': ['sha8', ['b', 'BLOCK00.RMB', 0], [['s', ['X'], { $n: 99 }]]],
    'town.json': ['sha9', ['l', 1, 2, 'Town 1-2'], [['s', ['Name'], 'New Town'], ['s', ['Exterior', 'Buildings'], { $b: [[1, 2, 3, 4, 'Tavern', 9]] }]]],
    'town-wrong.json': ['sha10', ['l', 3, 4, 'Elsewhere'], []],
    'town-gone.json': ['sha11', ['l', 9, 1], []],
    'no-base.json': ['sha12', null, []],
    'odd-base.json': ['sha13', ['z', 1], []],
    'bad-op.json': ['sha14', ['b', 'BLOCK00.RMB', 0], [['r', ['Name', 0]]]],
    'to-missing.json': ['sha15', ['f', 'nowhere.json'], []],
    'rdb.json': ['sha16', ['b', 'DUNG02.RDB', 2], [['s', ['Rows'], { $f: [[1, 2, 3], { Position: 1 }], $o: [['r', [0]]] }]]],
  },
};
const opened = openWorldDataPack(clone(PACK), env);
const order = ['b1.json', 'from-from.json', ...Object.keys(PACK.files), 'missing.json', 'b1.json'];
const rebuilt = order.map((name) => ({ name, r: tryOr(() => opened.rebuild(name, maps)), kept: opened.isKept(name) }));
P.put('pack', { pack: PACK, classic, locations, order }, {
  names: opened.names(), vendor: opened.vendor, mod: opened.mod, rebuilt,
  sha: ['b0.json', 'b1.json', 'nope'].map((n) => opened.sha256Of(n)), base: ['b1.json', 'nope'].map((n) => opened.baseOf(n)),
});
const noBases = { ...clone(PACK), bases: ['b0.json'] };
const opened2 = openWorldDataPack(noBases, env);
P.put('pack', { pack: noBases, classic, locations, order: ['from-b1.json', 'b1.json', 'b0.json'] }, {
  names: opened2.names(), vendor: opened2.vendor, mod: opened2.mod,
  rebuilt: ['from-b1.json', 'b1.json', 'b0.json'].map((name) => ({ name, r: tryOr(() => opened2.rebuild(name, maps)), kept: opened2.isKept(name) })),
  sha: [], base: [],
});
for (const p of [{ format: 'other', vendor: 'v' }, { vendor: 7 }, null])
  P.put('packOpen', { pack: p }, tryOr(() => (openWorldDataPack(p, env), 'opened')));

function clone(v) {
  return JSON.parse(JSON.stringify(v));
}
console.log(`actors/formats_world: ${P.done()} cases`);
