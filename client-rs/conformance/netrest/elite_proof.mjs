// THE ROUTE'S PROOFS (the links' law) held to the JS: client-rs/crates/dfo-netrest/tests/elite_proof.rs reads
// fixtures/netrest/elite_proof.json. Run: node client-rs/conformance/netrest/elite_proof.mjs
import { netCases } from './cases.mjs';
import * as P from '../../../src/net/eliteGates/egRouteProof.js';
import { egHallOf } from '../../../src/net/eliteGates/egLaw.js';
import { EG_SPAN_RUN_MPS, EG_FAST_RUN_MPS, EG_JUMP_G } from '../../../src/net/eliteGates/egSpanLaw.js';

const { add, write } = netCases();
let s0 = 0x9f00d;
const rnd = () => (s0 = (Math.imul(s0, 1103515245) + 12345) >>> 0) / 4294967296;
const rr = (lo, hi) => lo + (hi - lo) * rnd();
const plain = (v) => JSON.parse(JSON.stringify(v ?? null));

// egSpanLaw.js's two builds on the route (its own consts, restated: the module keeps them to itself)
const SPAN = { run: EG_SPAN_RUN_MPS, climb: P.EG_CLIMB_MPS, start: P.EG_CLIMB_START_S, rest: true, down: 1, g: EG_JUMP_G, mantle: (H) => P.egMantleS(Math.min(H, P.EG_CLIMB_HANG_M), 0) };
const FAST = { run: EG_FAST_RUN_MPS, climb: EG_FAST_RUN_MPS * P.EG_FAST_CLIMB_X, start: 0, rest: false, down: P.EG_STAIR_DOWN_X, g: EG_JUMP_G, mantle: () => P.egMantleS(0, 100) };
add('consts', [], [P.EG_ROUTE_PROOF_LAW, P.EG_CLIMB_MPS, P.EG_CLIMB_HANG_M, P.EG_CLIMB_START_S, P.EG_GRIP_S, P.EG_GRIP_REGEN_S, P.EG_GRIP_SLACK_S, P.EG_CLIMB_LEDGE_MIN_M, P.EG_FAST_CLIMB_X, P.EG_ROUTE_FALL_MAX_M, P.EG_ROUTE_STAIR_MAX, P.EG_STAIR_DOWN_X, P.EG_ROUTE_COURSE_SIDE_M, P.EG_ROUTE_COURSE_RISE_M, P.EG_ROUTE_CLIMB_NEAR_M, P.EG_ROUTE_CLIMB_Y_M, EG_FAST_RUN_MPS, EG_JUMP_G, EG_SPAN_RUN_MPS]);
for (const r of [-1, 0, 0.5, 1, 1.84, 2.5, 4, NaN]) for (const k of [-10, 0, 50, 100, 200]) add('mantle', [r, k], P.egMantleS(r, k));

// climbs: odd ones and the halls' own
const climbs = [null, { y0: 0, y1: 0 }, { y0: 2, y1: 1 }, { y0: 0, y1: 3 }, { y0: 0, y1: 3.4 }, { y0: 0, y1: 9, ledges: [3, 6, 6, 4.5, -0, 20, 'x'] }, { y0: 0, y1: 9, d: 0.6, ledges: [3, 6] }, { y0: 0, y1: 9, d: 1, ledges: [7, 2.5] }, { y1: 5 }];
const legOut = (g) => plain({ ...g, climb: g.climb ?? null });
const specs = [];
for (const [seed, h] of [[12345, 3], [7, 1], [99, 11], [0xdeadbeef, 19], [42, 7], [5, 9]]) {
  const s = egHallOf(seed, h, 0, 9);
  specs.push(plain({ law: s.law, v: s.v, route: s.route, climbs: s.climbs, steps: s.steps }));
  for (const c of s.climbs ?? []) climbs.push(plain(c));
}
specs.push(plain({ v: 8, len: 40 }));
specs.push({ law: 9, route: { nodes: [[0, 0, 0], [0, 0, 10], [0, 3, 10], [0, 3, 20], [8, 3, 20], [8, -4, 25], [8, 10, 25], [8, 10, 26]],
  links: [{ a: 0, b: 1, kind: 'stair', len: 10.2 }, { a: 1, b: 2, kind: 'climb', climb: 0 }, { a: 2, b: 3, kind: 'span' }, { a: 3, b: 4, kind: 'bridge', len: 'x' }, { a: 4, b: 5, kind: 'drop' }, { a: 5, b: 6, kind: 'climb' }, { a: 6, b: 7, kind: 'rope' }],
  main: [0, 1, 2, 3, 4, 5, 6, 7] },
  climbs: [{ x0: 0, z0: 10, x1: 1, z1: 10, y0: 0, y1: 3, ledges: [1.5] }, { x0: 8, z0: 25, x1: 9, z1: 25, y0: -4, y1: 10 }],
  steps: [{ z: 15, x: 1, y: 3, hd: 0 }, { z: 15, x: 5, y: 3, hd: 0 }, { z: 15, x: 0, y: 3, hd: 1 }, { z: 15, x: 0, y: 3, road: 1 }, { z: 21, x: 4, y: 3, hd: 1 }] });
for (const c of climbs) {
  add('pitches', [c], c ? P.egClimbPitches(c) : null);
  add('grip', [c], P.egClimbGrip(c));
}
for (const H of [-1, 0, 1.84, 3, 3.32, 3.4, 10]) add('wall', [H, P.EG_CLIMB_MPS], P.egPitchWallS(H)), add('wall', [H, 2], P.egPitchWallS(H, 2));

specs.forEach((spec, si) => {
  add('spec', [si, spec], si);
  add('routed', [si], P.egRouted(spec));
  add('roads', [si], P.egRouteRoads(spec));
  for (const road of [0, 1]) {
    const legs = P.egRouteLegs(spec, road);
    add('legs', [si, road], legs.map(legOut));
    legs.forEach((g, k) => {
      add('refusal', [si, road, k], P.egLegRefusal(g));
      add('secs', [si, road, k, 'span'], P.egLegSeconds(g, SPAN));
      add('secs', [si, road, k, 'fast'], P.egLegSeconds(g, FAST));
      add('owed', [si, road, k], P.egLegGripOwed(g));
    });
  }
  for (let i = 0; i < 20; i++) {
    const A = [rr(-20, 20), rr(-5, 10), rr(0, 150)], B = i % 4 === 0 ? [A[0] + rr(-30, 30), A[1], A[2]] : [rr(-20, 20), rr(-5, 10), rr(0, 150)];
    add('steps', [si, A, B, i % 3 === 0 ? 1 : 0], plain(P.egRouteSpanSteps(spec, A, B, i % 3 === 0 ? 1 : 0)));
  }
  for (const c of spec.climbs ?? []) {
    const lo = [c.x0 + rr(-2, 2), c.y0 + rr(-0.5, 0.5), c.z0 + rr(-2, 2)], hi = [c.x1, c.y1 + rr(-0.7, 0.7), c.z1];
    const link = { climb: rnd() < 0.3 ? Math.floor(rnd() * 4) - 1 : rnd() < 0.5 ? 1.5 : null };
    add('climbof', [si, link, lo, hi], plain(P.egRouteClimbOf(spec, link, lo, hi)));
  }
});
console.log(`netrest elite_proof: ${write('elite_proof.json')} cases`);
