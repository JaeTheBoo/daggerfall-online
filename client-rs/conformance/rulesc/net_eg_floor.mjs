// The elite-gate floor law (net/eliteGates/egFloor.js) against crates/dfo-rulesc/src/net/elite_gates/eg_floor.rs:
// fixtures/rulesc/net_eg_floor.json. A member's fight floor is a named shape (a disc or a box about the origin), so
// the Rust side can rebuild the same `onFloor`.
import * as F from '../../../src/net/eliteGates/egFloor.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], [F.EG_UNION_HOLD_TICKS, F.EG_UNION_CELL, F.EG_UNION_R, F.EG_PLACE_STEP_MS]);

/** The floor a case names: ['disc', r] or ['box', halfX, halfZ], with an optional void hole ['hole', x, z, r]. */
const floorOf = (f) => (x, z) => {
  const inside = f[0] === 'disc' ? Math.hypot(x, z) <= f[1] : Math.abs(x) <= f[1] && Math.abs(z) <= f[2];
  return inside && !(f[3] && Math.hypot(x - f[3][0], z - f[3][1]) <= f[3][2]);
};

for (let seed = 1; seed <= 140; seed++) {
  const rnd = mulberry32(seed);
  const r = (a, b) => Math.round((a + rnd() * (b - a)) * 10) / 10;
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const stamp = () => {
    switch (pick(['d', 'd', 'l', 'c', 'r', 'a', 'h', 'q'])) {
      case 'd': return ['d', r(-12, 12), r(-12, 12), r(1, 14)];
      case 'l': return ['l', r(-12, 12), r(-12, 12), r(-12, 12), r(-12, 12), r(1, 8)];
      case 'c': return ['c', r(-6, 6), r(-6, 6), r(-3.2, 3.2), r(4, 20), r(20, 200)];
      case 'r': return ['r', r(-4, 4), r(-4, 4), r(1, 6), r(7, 20)];
      case 'a': return ['a'];
      case 'h': return ['h', r(-10, 10), r(-10, 10), r(1, 4), ...(rnd() < 0.5 ? [r(-10, 10), r(-10, 10), r(1, 4)] : [])];
      default: return ['?', 1, 2];
    }
  };
  const now = 1000 * Math.floor(rnd() * 50);
  const blow = (ch) => ({ s: Array.from({ length: 1 + Math.floor(rnd() * 2) }, stamp), at: now + Math.floor(rnd() * 6000) - 500, ch, ...(rnd() < 0.1 ? { on: [1] } : {}) });
  const floor = [pick(['disc', 'box']), r(4, 25), r(4, 25), ...(rnd() < 0.3 ? [[r(-5, 5), r(-5, 5), r(1, 4)]] : [])];
  const pending = Array.from({ length: Math.floor(rnd() * 4) }, () => blow(rnd() < 0.15 ? 1 : 0));
  const next = seed % 23 === 0 ? null : blow(rnd() < 0.1 ? 1 : 0);
  const zone = () => ({ kind: pick(['burn', 'void', 'burn', 'other']), s: stamp(), from: now + Math.floor(rnd() * 8000) - 2000, until: now + Math.floor(rnd() * 12000), ...(rnd() < 0.4 ? { y: pick([0, 4, 8, 12.5]) } : {}) });
  const burns = Array.from({ length: Math.floor(rnd() * 3) }, zone).map((z) => ({ ...z, kind: 'burn' }));
  const nextBurns = rnd() < 0.3 ? [zone()].map((z) => ({ ...z, kind: 'burn' })) : [];
  const [px, pz] = [r(-3, 3), r(-3, 3)];
  add('egUnionHolds', [pending, next, px, pz, now, floor, burns, nextBurns], F.egUnionHolds(pending, next, px, pz, now, floorOf(floor), burns, nextBurns));
  const zones = seed % 19 === 0 ? undefined : Array.from({ length: Math.floor(rnd() * 5) }, zone);
  const until = now + Math.floor(rnd() * 9000);
  const y = pick([NaN, 0, 4, 9, 12]);
  add('egZoneLandings', [zones, now, until], F.egZoneLandings(zones, now, until));
  add('egBurnsIn', [zones, now, until, y], F.egBurnsIn(zones, now, until, y));
  const less = F.egFloorLess(floorOf(floor), zones, now, until, y);
  const probes = Array.from({ length: 30 }, () => [r(-26, 26), r(-26, 26)]);
  add('egFloorLess', [floor, zones, now, until, y, probes], probes.map(([x, z]) => less(x, z)));
  for (const b of [next, ...pending]) {
    add('egHavenCheck', [b], F.egHavenCheck(b));
    for (let k = 0; k < 3; k++) {
      const [x, z] = [r(-20, 20), r(-20, 20)];
      add('egBlowNear', [b, x, z], F.egBlowNear(b, x, z));
    }
  }
}
for (const s of [null, [], ['d', 0, 0, 2], ['l', 0, 0, 10, 0, 2], ['c', 0, 0, 0, 5, 90], ['r', 0, 0, 3, 6], ['a'], ['h', 1, 2, 3], ['z'], ['d']])
  for (const [x, z] of [[0, 0], [1, 1], [4.5, 0], [-7, 3], [12, -12]]) add('egStampDist', [s, x, z], F.egStampDist(s, x, z));
for (const b of [null, {}, { ch: 1 }, { ch: 1, s: [] }, { ch: 1, s: [['h', 0, 0, 1]] }, { ch: 1, s: [['h'], ['d', 0, 0, 1]] }, { ch: 1, on: [2], s: [['h']] }, { ch: 0, s: [['h']] }, { ch: 1, s: [null] }])
  add('egHavenCheck', [b], F.egHavenCheck(b));

// The place's landings: Rampart vents and fragment hazards, plain and judged by height (law 9 and up), past and
// before the wake.
const hazards = [
  { kind: 'fall', i: 1, sh: [0, 0, 10, 0], w: 3, y: 0 }, { kind: 'surge', i: 3, sh: [0, 0, 0, 10], w: 4, period: 4 }, { kind: 'basalt', i: 4 },
  { kind: 'cascade', i: 5, lanes: [[0, 0, 5, 0], [0, 2, 5, 2], [0, 4, 5, 4]], w: 2 }, { kind: 'wisp', i: 6, path: [0, 0, 5, 3], period: 12, phase: 1 },
  { kind: 'mist', i: 8, phase: 2 }, { kind: 'hammer', i: 9, spots: [[0, 0], [4, 4]], r: 3, y: 8 }, { kind: 'slag', i: 10, sh: [0, 0, 8, 0], w: 2, y: 0 },
  { kind: 'tide', i: 11, x: 3, z: 4, r: 9 }, { kind: 'eclipse', i: 12, x: 0, z: 0 }, { kind: 'eclipse', i: 13, x: 5, z: 5, ring: 6, phase: 3 },
  { kind: 'hammerline', i: 14, sh: [0, 0, 0, 6], w: 2 }, { kind: 'nope', i: 15 },
];
const vents = [{ x: 0, z: 0, d: 2, halfW: 6, cycle: 5000, phase: 0 }, { x: 4, z: -3, d: 1.5, halfW: 3, cycle: 3700, phase: 1200 }, { x: 0, z: 0, d: 1, halfW: 1, cycle: 0, phase: 0 }];
for (const spec of [null, {}, { vents }, { hazards }, { law: 9, hazards }, { v: 10, vents, hazards: hazards.slice(6) }])
  for (const [woke, now, until] of [[0, 0, 20000], [1000, 1000, 9000], [5000, 3000, 30000], [7000, 40000, 47000], [1000, 9000, 9000], [2000, 12345, 22345]])
    add('egPlaceLandings', [spec, woke, now, until], F.egPlaceLandings(spec, woke, now, until));
console.log(`net_eg_floor: ${write('net_eg_floor.json')} cases`);
