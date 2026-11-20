// Where a dungeon's Delve encounters stand (world/dungeon/delveSites.js) against the Rust port:
// conformance/fixtures/wrules/delve.json. The collider is a pure function of the point that both sides compute the
// same way; the layouts are made up, block by block.
import * as D from '../../../src/world/dungeon/delveSites.js';
import { wrulesCases } from './cases.mjs';

const { add, write } = wrulesCases();
const SIDE = 2048 * 0.025;

// The collider both sides read.
const probe = {
  floor(p) {
    const kx = Math.floor(p[0] / 20),
      kz = Math.floor(p[2] / 20);
    if (Math.abs(kx * 3 + kz * 5) % 7 === 0) return null;
    return {
      y: Math.floor(p[1] / 6) * 6 + 0.1 * (Math.abs(Math.floor(p[0] / 10)) % 2),
      ny: Math.abs(kx + kz) % 13 === 5 ? 0.5 : 1,
    };
  },
  room(p) {
    if (Math.abs(Math.floor(p[0] / 3) + Math.floor(p[2] / 3)) % 6 === 0) return null;
    const walls = [0, 1, 2, 3, 4, 5, 6, 7].map((k) => {
      const v = 4 + (Math.abs(Math.floor(p[0] * 7 + p[2] * 3) + k * 5) % 17);
      return v > 18 ? Infinity : v;
    });
    return { walls };
  },
};

// A collider whose rooms are all small: no 4 m disc fits, so the plan's second pass stands the sites.
const tight = { floor: probe.floor, room: (p, r) => (r > 3.5 ? null : probe.room(p)) };

const mk = (x, y, z, record, archive) => ({ x, y, z, record, ...(archive != null ? { archive } : {}) });
/** A block at grid (gx, gz): its name, its markers (two storeys where `two`), a start where `start`. */
function block(gx, gz, name, { two = false, start = false, castle = false, water = 10000, origin = [0, 0] } = {}) {
  const markers = [mk(10, 0.4, 12, 15), mk(30, 0.2, 40, 10), mk(25, 0, 25, 0, 216), mk(5, 0, 5, 16)];
  if (two) markers.push(mk(20, 8, 20, 15), mk(40, 7.5, 9, 11));
  return {
    name,
    originX: origin[0] + gx * SIDE,
    originZ: origin[1] + gz * SIDE,
    isStartingBlock: start,
    layout: { castleBlock: castle, waterLevel: water, markers, startMarkers: start ? [{ x: 25.6, y: 0, z: 25.6 }] : [] },
  };
}
const LAYOUTS = {
  one: [block(0, 0, 'N0000004.RDB', { start: true })],
  border: [block(0, 0, 'B0000001.RDB'), block(1, 0, 'b0000002.RDB')],
  five: [
    block(0, 0, 'N0000004.RDB', { start: true }),
    block(1, 0, 'N0000010.RDB', { two: true }),
    block(2, 0, 'W0000005.RDB', { water: 40 }),
    block(0, 1, 'N0000020.RDB', { two: true }),
    block(-1, 0, 'B0000001.RDB'),
  ],
  palace: [block(0, 0, 'N0000004.RDB', { start: true }), block(1, 0, 'S0000999.RDB', { castle: true })],
  far: [
    block(0, 0, 'N0000004.RDB', { start: true, origin: [-5000, -8000] }),
    block(1, 0, 'N0000011.RDB', { two: true, origin: [-5000, -8000] }),
    block(0, 1, 'N0000012.RDB', { origin: [-5000, -8000] }),
    block(1, 1, 'N0000013.RDB', { two: true, origin: [-5000, -8000] }),
    block(2, 2, 'N0000014.RDB', { origin: [-5000, -8000] }),
    block(3, 3, 'N0000015.RDB', { origin: [-5000, -8000] }),
    block(4, 4, 'N0000016.RDB', { origin: [-5000, -8000] }),
  ],
  dry: [{ name: 'N0000001.RDB', originX: 0, originZ: 0, isStartingBlock: true, layout: null }, block(1, 0, 'N0000002.RDB')],
};
add('layouts', [], LAYOUTS);

const BOXES = [
  [[0, 0, 0], [1, 2, 1]],
  [[5, 0, 5], [6, 2, 6]],
  [[3.9, -1, 0], [5, 0, 1]],
  [[-10, 3, -10], [10, 4, 10]],
  [[-10, -5, -10], [10, -0.3, 10]],
  [[-1, 2.5, -1], [1, 3, 1]],
];
for (const [mn, mx] of BOXES) for (const p of [[0, 0, 0], [4, 0.1, 0], [-3, 0, 2]]) for (const r of [4, 3])
  add('boxMeetsDisc', [mn, mx, p, r], D.boxMeetsDisc({ min: mn, max: mx }, p, r));

for (const [k, blocks] of Object.entries(LAYOUTS)) {
  add('delveSiteCount', [k], D.delveSiteCount(blocks));
  const c = D.siteCandidates(blocks);
  add('siteCandidates', [k, 4], k === 'one' ? c : { n: c.length, first: c[0] ?? null, last: c.at(-1) ?? null });
  const c2 = D.siteCandidates(blocks, 2);
  add('siteCandidates', [k, 2], { n: c2.length, first: c2[0] ?? null, last: c2.at(-1) ?? null });
}
add('delveSiteCount', ['empty'], D.delveSiteCount([]));

const MARKS = {
  none: {},
  some: { doors: [[20, 0, 20], [80, 0, 30]], fires: [[60, 0, 60]], enemies: [[40, 0, 40], [42, 8, 42]], items: [[12, 0, 12]], start: [25.6, 0, 25.6] },
};
for (const k of ['one', 'five', 'far']) for (const [mk_, m] of Object.entries(MARKS)) for (const tier of ['regular', 'elite']) for (const law of ['big', 'small']) {
  const cands = D.siteCandidates(LAYOUTS[k], law === 'big' ? 4 : 2);
  const got = D.landDelveSites(cands, { probe, ...m, law: law === 'big' ? D.DSITE : D.DSITE_SMALL, tier });
  const rows = got.map((c) => [c.pos, c.block, c.walls]);
  // the small rooms' lists run long: their count and every seventh
  add('landDelveSites', [k, mk_, tier, law], law === 'big' ? rows : { n: rows.length, some: rows.filter((_, i) => i % 7 === 0) });
}

const valid = D.landDelveSites(D.siteCandidates(LAYOUTS.five), { probe });
const validFar = D.landDelveSites(D.siteCandidates(LAYOUTS.far), { probe });
for (const [name, list] of [['five', valid], ['far', validFar], ['empty', []]])
  for (const seed of [0, 1, 123456, -7, 4294967295])
    for (const start of [null, [25.6, 0, 25.6], [-4974.4, 0, -7974.4]])
      for (const count of [0, 1, 3, 5, NaN])
        for (const taken of [[], [[30, 0, 30]], [[-4950, 0, -7950], [100, 8, 100]]])
          add('chooseSites', [name, seed, start, count, taken], D.chooseSites(list, { seed, start, count, taken }).map((c) => c.pos));

const NAMES = ['hold', 'litany', 'wellsprings', 'vigil', 'brazier', 'weighing', 'seals'];
for (const kinds of [NAMES, ['hold'], ['litany', 'seals'], ['vigil', 'brazier'], [], ['nope']])
  for (const first of [[], ['hold'], ['litany', 'hold'], ['seals', 'seals', 'seals', 'seals']])
    for (const count of [0, 1, 2, 3, 5]) for (const seed of [0, 9, 777777, -3])
      add('siteKinds', [count, seed, kinds, first], D.siteKinds(count, seed, kinds, first));

for (const pos of [[0, 0, 0], [59, 0, 0], [55, 3, 20], [0, 60, 0], [-5000, 0, -8000]])
  for (const taken of [[], [[0, 0, 0]], [[-4950, 0, -8000], [100, 0, 100]]])
    add('tooNearTaken', [pos, taken], D.tooNearTaken(pos, taken));

const ANCHORS = [
  [],
  [{ kind: 'vigil', at: [30.123, 0, 30.456], r: 4, vault: [33.111, 0, 30.456] }],
  [{ kind: 'litany', at: [70, 0, 30], r: 3, vault: [70, 0, 30] }, { kind: 'hold', at: [25, 0, 26], r: 4, vault: [25, 0, 29] }],
  [{ kind: 'nope', at: [70, 0, 30], r: 3, vault: [70, 0, 30] }],
];
for (const k of Object.keys(LAYOUTS)) for (const tier of ['regular', 'elite']) for (let ai = 0; ai < ANCHORS.length; ai++)
  for (const [kn, kinds] of [['all', NAMES], ['wave', ['hold', 'vigil']], ['seals', ['seals']]])
    for (const none of [false, true]) for (const fires of [[], [[70, 0, 30]]]) {
      if (none && (ai > 1 || kn !== 'all' || fires.length)) continue;
      for (const pk of ['probe', 'tight']) {
      const plan = D.delveSitePlan({ blocks: LAYOUTS[k], probe: pk === 'tight' ? tight : probe, doors: [[40, 0, 10]], fires, seed: 4242, tier, kinds, none, anchors: ANCHORS[ai] });
      add('delveSitePlan', [k, tier, ai, kinds, none, fires, pk], plan);
      }
    }

console.log('delve.json', write('delve.json'));
