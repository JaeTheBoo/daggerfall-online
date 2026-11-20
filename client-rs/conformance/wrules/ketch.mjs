// The Sky Ketch's kept record and its PVS against the JS: world/ketch/ketchStates.js.
// Writes conformance/fixtures/wrules/ketch.json.
import { wrulesCases } from './cases.mjs';
import {
  ketchStatesOf,
  ketchStatesRecord,
  pvsViewOf,
  pvsGroupsAt,
  KT_PVS_DOORS,
} from '../../../src/world/ketch/ketchStates.js';
import { deckZoneAt, liftYAt, hammerPhase } from '../../../src/net/ketch/ketchDeck.js';
import { hazardState } from '../../../src/world/ketch/ketchPose.js';

const { add, write } = wrulesCases();

let seed = 0x7e7c4;
const rnd = (lo, hi) => {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return lo + (((t ^ (t >>> 14)) >>> 0) / 4294967296) * (hi - lo);
};

/** The record as plain JSON (the typed arrays as lists; an undefined field NaN, as the Rust reads it). */
const plain = (o) => {
  const out = {};
  for (const [k, v] of Object.entries(o)) {
    if (k === 'voyage') continue;
    out[k] = v === undefined ? NaN : ArrayBuffer.isView(v) ? Array.from(v) : v && typeof v === 'object' ? plain(v) : v;
  }
  return out;
};

for (const t of [-5, 0, 3.5, 7, 7.01, 11.5, 16, 20, 23, 25, 31.99, 1e6 + 0.3, NaN, Infinity])
  add('liftYAt', [t], [liftYAt(t, true), liftYAt(t, false)]);
for (const [ri, li] of [[0, 0], [5, 2], [3, 1], [2.5, 0]]) add('hammerPhase', [ri, li], hammerPhase(ri, li));
for (const t of [0, 0.5, 1.1, 1.5, 2.9, 3.2, 3.9, 4.6, 99.99, -2.3])
  for (const j of [0, 1, 2]) {
    add('hazardState', [true, j, t], { ...hazardState('steam', j, t) });
    add('hazardState', [false, j, t], { ...hazardState('arc', j, t) });
  }

// THE RECORD: each scenario's frames into one kept record (the stun's and the wave's moments are the record's own).
const base = 1_700_000_000_000;
const scenarios = [
  { frames: [[null, 1, base]] },
  { frames: [[{ n: -1, sg: 4, sga: 9 }, 2, base]] },
  {
    me: { owed: 140 },
    frames: [
      [{ n: 3, sg: 0, sga: 0, wv: 0, crew: ['a', 'b'] }, 10, base],
      [{ n: 3, sg: 0, sga: 0, wv: 1, crew: ['a', 'b'] }, 11, base + 1000],
      [{ n: 3, sg: 0, sga: 0, wv: 1, crew: ['a', 'b'] }, 12.5, base + 2500],
      [{ n: 3, sg: 1, sga: 0, wv: 2, crew: ['a'] }, 14, base + 5000],
    ],
  },
  {
    frames: [
      [
        {
          n: 4,
          sg: 2,
          sga: base - 10_000,
          crew: ['a', 'b', 'c'],
          cl: {
            cr: [1, base + 14_000, base - 5, base + 28_000, 1, null],
            br: [1, base + 6000],
            sk: [1, 0, 1, true, 0, 0, 1],
            lo: Array.from({ length: 18 }, (_, i) => [0, 0, 0, 0, base + i * 1000]),
            ca: [1, 2],
            bk: 4,
            nd: 7,
          },
          bodies: [
            { k: 2, h: 5 },
            { k: 2, h: 0 },
            { k: 1, h: 9 },
            { k: '2', h: 3 },
          ],
        },
        40.25,
        base,
      ],
      [{ n: 4, sg: 2, sga: base - 2000, crew: [], bodies: [], cl: { cr: [], bk: 0, nd: 0 } }, 41, base + 100],
      [{ n: 4, sg: 2, sga: base + 9000, bodies: [] }, 42, base + 200],
      [
        { n: 4, sg: 2, sga: base - 2000, crew: ['x'], bodies: Array.from({ length: 7 }, () => ({ k: 2, h: 1 })) },
        43,
        base + 300,
      ],
    ],
  },
  {
    me: { owed: 0 },
    frames: [
      [
        {
          n: 9,
          sg: 4,
          sga: base - 60_000,
          crew: ['a'],
          ws: {
            op: base - 1,
            sec: [
              [0, base + 1000, base + 9000],
              [3, base - 1000, base + 4000],
              [7, base - 9000, base - 1],
              [9, base, base + 5],
              [2.5, base + 10, base + 50],
              [5, base + 5000, base + 6000],
            ],
            rs: [1, 0, 0, 1],
            da: base - 50,
            fk: { at: base - 70, m: 4, c: Array.from({ length: 10 }, (_, i) => [0, 0, i]) },
            su: base + 3000,
            ou: base + 99,
            ends: 2,
          },
        },
        100,
        base,
      ],
      [{ n: 9, sg: 4, sga: base - 60_000, ws: { op: base - 1, su: base + 3000 } }, 101, base + 500],
      [{ n: 9, sg: 4, sga: base - 60_000, ws: { op: base - 1, su: base + 4000 } }, 102, base + 900],
      [{ n: 9, sg: 4, sga: base - 60_000, ws: { op: base - 1, su: base + 100, fell: { at: base + 950 } } }, 103, base + 1000],
      [{ n: 9, sg: 5, sga: base - 60_000, ws: { op: base + 10, lost: base + 2 } }, 104, base + 1100],
      [{ n: 9, sg: 5, sga: base - 60_000, fell: { at: 77 } }, 104, base + 1200],
      [{ n: 9, sga: 5 }, 104, base + 1300],
    ],
  },
];
for (const s of scenarios) {
  const rec = ketchStatesRecord();
  const out = s.frames.map(([V, t, now]) => plain(ketchStatesOf(V, t, now, s.me ?? null, rec)));
  add('ketchStatesOf', [s.frames, s.me?.owed ?? null], out);
}

// THE PVS
add('doors', [], KT_PVS_DOORS.map((d) => ({ at: [...d.at], join: [...d.join], r: d.r ?? 6 })));
for (const z of ['anchor', 'waist', 'lift', 'top', 'sailwalk', 'gangway', 'gallery', 'landing', 'hold', 'bridge', 'cabin', 'sea', null])
  add('pvsViewOf', [z], pvsViewOf(z));
const keeps = [null, 'decks', 'aloft', 'below', 'bridge', 'cabin'];
const zonesAt = (p) =>
  [[0, 0], [4, 0], [-4, 0], [0, 4], [0, -4]].map(([dx, dz]) => [p[0] + dx, p[1], p[2] + dz, deckZoneAt(p[0] + dx, p[1], p[2] + dz) ?? null]);
const points = [
  [0, 0, 6],
  [0, 0, 56],
  [0, -6, 56],
  [0, -6, 112],
  [0, -12, 120],
  [9, -10.4, 58],
  [9, 16, 58],
  [0, 0, 200],
  [0, 0, 226],
  [16.5, 1.6, 184.2],
  [0, 0, 300],
  [0, -5, 300],
  [24, 16, 120],
];
for (let i = 0; i < 160; i++) points.push([rnd(-20, 30), [0, -6, -12, 16, 1.6, -3][i % 6], rnd(-10, 250)]);
for (const [i, p] of points.entries()) {
  const keep = keeps[i % keeps.length];
  const out = new Set();
  const view = pvsGroupsAt(p, keep, out);
  add('pvsGroupsAt', [p, keep, zonesAt(p)], { view, groups: [...out] });
}

console.log('ketch.json', write('ketch.json'));
