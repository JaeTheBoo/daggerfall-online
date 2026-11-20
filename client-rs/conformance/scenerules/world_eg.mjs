// The Spire's flagged-back world rules (crates/dfo-scenerules world/): egLaneOpenEnds over real halls' lanes and a
// made hall, egFloorUnder, and egSpireLights over breach states built on real halls.
import { egLaneOpenEnds } from '../../../src/world/eliteGates/egHall.js';
import { egFloorUnder, egSpireLights } from '../../../src/world/eliteGates/egLights.js';
import { egHallOf } from '../../../src/net/eliteGates/egLaw.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
let lanes = 0;
const trim = (s) => Object.fromEntries(['discs', 'lanes', 'bands', 'ramps', 'steps', 'heroes', 'arrive'].filter((k) => s[k] !== undefined).map((k) => [k, s[k]]));
const halls = [];
for (const seed of [1, 7, 4242]) for (const h of [1, 3, 6, 11, 26, 40]) {
  const spec = egHallOf(seed, h, 0);
  halls.push([seed, h, spec]);
  const t = trim(spec);
  if ((spec.lanes ?? []).length && lanes++ < 12) c.add('laneOpenAll', [t], spec.lanes.map((l) => egLaneOpenEnds(spec, l)));
}
const made = {
  discs: [{ x: 0, z: 0, r: 5, y: 0 }],
  lanes: [{ ax: 5, az: 0, bx: 20, bz: 0, hw: 1 }, { ax: 20, az: -5, bx: 20, bz: 30, hw: 1.5, y: 0.3 }, { ax: 30, az: 30, bx: 30, bz: 30, hw: 1 }],
  bands: [{ x: 40, halfW: 2, z0: -10, z1: 10, y: 0 }],
  ramps: [{ ax: 40, az: 10, bx: 40, bz: 20, hw: 1, y0: 0, y1: 4 }],
  steps: [{ x: 60, z: 0, w: 4, d: 4, y: 0 }],
  heroes: [{ floors: [{ y: 0, poly: [[70, -5], [80, -5], [80, 5], [70, 5]] }], box: [0, 0, 0, 0, 0, 0], room: true }, { box: [85, -1, -5, 95, 3, 5] }],
};
const extra = [{ ax: 41, az: -20, bx: 41, bz: -10.1, hw: 0.5 }, { ax: 56, az: 0, bx: 61, bz: 0, hw: 0.5 }, { ax: 66, az: 0, bx: 69.9, bz: 0, hw: 0.5 }, { ax: 82, az: 0, bx: 86, bz: 0, hw: 0.5 }, { ax: 82, az: 0, bx: 86, bz: 0, hw: 0.5, y: 9 }, { ax: 100, az: 0, bx: 110, bz: 0, hw: 0.5 }];
for (const l of extra) { const s = { ...made, lanes: [...made.lanes, l] }; c.add('laneOpen', [s, s.lanes.length - 1], egLaneOpenEnds(s, l)); }
made.lanes.forEach((l, i) => c.add('laneOpen', [made, i], egLaneOpenEnds(made, l)));
for (const [, , spec] of halls.slice(0, 4)) {
  const pts = [[0, 0], [spec.arrive?.x ?? 0, spec.arrive?.z ?? 0], [spec.end?.x ?? 3, spec.end?.z ?? 3], ...(spec.lanes ?? []).slice(0, 2).map((l) => [(l.ax + l.bx) / 2, (l.az + l.bz) / 2]), [500, 500]];
  for (const [x, z] of pts) for (const near of [null, -50, 0, 3, 20]) c.add('floorUnder', [trim(spec), x, z, near], egFloorUnder(spec, x, z, near));
}
const now = 1_000_000;
const lightsOf = (E, o = {}) => egSpireLights(E, now, o).map((l) => ({ ...l }));
for (const [seed, h, spec] of halls.filter((_, i) => i % 3 === 0)) {
  const base = { b: 1, h, seed, geo: 0 };
  const P = spec.arrive ?? { x: 0, z: 0 };
  const co = [[0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1], [0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 0], [0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1]];
  const states = [
    [{ ...base, sg: 'trial' }, {}],
    [{ ...base, sg: 'closing', sa: now - 300, su: now + 9000 }, {}],
    [{ ...base, sg: 'closing', sa: now - 300, su: now + 9000 }, { still: true, palette: { safety: [1, 0.95, 0.7] } }],
    [{ ...base, sg: 'closing' }, {}],
    [{ ...base, sg: 'arrive', wk: 0, co }, {}],
    [{ ...base, sg: 'arrive', wk: 1, co: co.slice(0, 1) }, {}],
    [{ ...base, sg: 'rest', redoubt: { h, at: now - 2000 }, rises: [{ h, at: now - 500, x: P.x, z: P.z }, { h: h + 1, at: now - 100, x: 1, z: 2 }, { h, at: now - 5000, x: 0, z: 0 }] }, {}],
    [{ ...base, sg: 'rest', redoubt: { h, at: now - 1000 } }, {}],
    [{ ...base, sg: 'trial', pings: [{ at: now - 100, x: P.x, z: P.z, w: 0, s: 'a' }, { at: now - 3000, x: P.x + 1, z: P.z, w: 1, s: 'b' }, { at: now - 6000, x: 0, z: 0, w: 2, s: 'a' }, { at: now - 10, x: P.x, z: P.z, w: 2, s: 'zz' }] }, {}],
    [{ ...base, sg: 'trial', fight: { h, bodies: [{ role: 1, k: 6, fl: 4, hp: 10, x: P.x, z: P.z }, { role: 1, k: 6, fl: 0, hp: 10, x: 1, z: 1 }, { role: 1, k: 6, fl: 5, hp: 0, x: 1, z: 1 }] } }, { witness: true }],
    [{ ...base, sg: 'rest', end: 1 }, {}],
    [{ ...base, h: 0, sg: 'rest' }, {}],
  ];
  for (const [E, o] of states) {
    const ys = new Map([['a', 0], ['b', 50]]);
    c.add('spireLights', [E, o, Object.fromEntries(ys)], lightsOf(E, { ...o, ys }));
  }
}
console.log(`scenerules world_eg: ${c.write('world_eg.json')} cases`);
