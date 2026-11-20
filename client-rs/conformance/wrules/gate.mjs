// The gate's rules against the JS: world/gate/gateClearance.js and world/gate/gateSpew.js.
// Writes conformance/fixtures/wrules/gate.json.
import { wrulesCases } from './cases.mjs';
import {
  gateClearFor,
  gateClearSet,
  boxNearGate,
  pointNearGate,
  wodSiteOffGate,
  gateSiteTest,
  reachNearGate,
  createGateClearSweep,
} from '../../../src/world/gate/gateClearance.js';
import { riteLocalOf } from '../../../src/net/gate/gateRite.js';
import {
  spewLaunches,
  spewPiece,
  stepSpew,
  flySpew,
  floorRayAt,
  restOf,
  keepLaunch,
} from '../../../src/world/gate/gateSpew.js';

const { add, write } = wrulesCases();

function mulberry(seed) {
  let a = seed >>> 0;
  const draws = [];
  const next = () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    const v = ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    draws.push(v);
    return v;
  };
  return { next, draws };
}
const R = mulberry(0x9a7e);
const rnd = (lo, hi) => lo + R.next() * (hi - lo);

// THE CLEARINGS. A spec is { gate: site|null, arches, stars, fissures }: the Rust builds the same set from it.
const clearOf = (spec) =>
  gateClearSet(gateClearFor(spec.gate), spec.arches ?? [], spec.stars ?? [], spec.fissures ?? []);
const site = (day, px, py, spot) => ({ day, px, py, spot });

for (const s of [
  site(1200, 100, 200, [400, 410]),
  site(1201.5, 100, 200, [400, 410]),
  site(7, -5, 600, [10, 800]),
  site(9, 1200, 3, [819, 0]),
  site(3, 1.5, 2, [1, 1]),
  site(3, 1, 2, [NaN, 1]),
  site(3, 1, 2, [1]),
  site(3, 1, 2, null),
  site(NaN, 4, 4, [1, 1]),
  null,
]) {
  add('gateClearFor', [s], gateClearFor(s));
}
for (const day of [0, 1, 17, 1200, 99999, -3]) add('riteLocalOf', [day], riteLocalOf(day));

const specs = [
  { gate: null },
  { gate: site(1200, 100, 200, [400, 410]) },
  { gate: site(1200.5, 100, 200, [400, 410]) },
  { gate: site(31, -4, 520, [20, 800]) },
  { gate: null, arches: [{ b: 'z1', px: 100, py: 200, x: 50, z: 60 }] },
  {
    gate: site(44, 300, 100, [5, 5]),
    arches: [
      { b: 'b2', px: 300, py: 100, x: 700, z: 700 },
      { b: 'a1', px: 299, py: 100, x: 810, z: 10 },
      { b: 'a1', px: 1, py: 1, x: 1, z: 1 },
      { b: 'bad', px: 1.5, py: 1, x: 1, z: 1 },
      { b: 'nan', px: 1, py: 1, x: NaN, z: 1 },
    ],
    stars: [{ s: '3.1', px: 301, py: 99, x: 3, z: 815 }],
    fissures: [{ f: 'f9', px: 1100, py: 700, x: 400, z: 400 }],
  },
];
// A season's set: the gate and a fissure on many pixels, past the Bay too.
const many = { gate: site(500, 40, 40, [100, 100]), fissures: [] };
for (let i = 0; i < 130; i++)
  many.fissures.push({ f: `f${String(i).padStart(3, '0')}`, px: 30 + (i % 13), py: 30 + Math.floor(i / 13), x: rnd(0, 819), z: rnd(0, 819) });
many.fissures.push({ f: 'far', px: -20, py: 900, x: 400, z: 400 });
specs.push(many);

add('specs', [], specs);
for (const [si, spec] of specs.entries()) {
  const c = clearOf(spec);
  add('gateClearSet', [si], c ? { key: c.key, keys: (c.list ?? [c]).map((m) => m.key) } : null);
}

for (const [si, spec] of specs.entries()) {
  const c = clearOf(spec);
  const heart = c ? (c.list ?? [c])[Math.floor(R.next() * (c.list ?? [c]).length)] : { px: 100, py: 200, x: 400, z: 400 };
  for (let k = 0; k < 40; k++) {
    const px = heart.px + Math.floor(rnd(-1.5, 1.5)),
      py = heart.py + Math.floor(rnd(-1.5, 1.5));
    const cx = heart.x - (px - heart.px) * 819.2 + rnd(-60, 60),
      cz = heart.z - (heart.py - py) * 819.2 + rnd(-60, 60);
    const w = R.next() < 0.3 ? 0 : rnd(0, 30),
      d = R.next() < 0.3 ? 0 : rnd(0, 30);
    const margin = [0, 2, 8, -3][k % 4];
    const args = [si, px, py, cx, cz, cx + w, cz + d, margin];
    add('boxNearGate', args, boxNearGate(c, px, py, cx, cz, cx + w, cz + d, margin));
  }
  add('boxNearGate', [si, 100, 200, NaN, 0, 1, 1, 0], boxNearGate(c, 100, 200, NaN, 0, 1, 1, 0));
  add('boxNearGate', [si, 100, 200, -1e4, -1e4, 1e4, 1e4, 0], boxNearGate(c, 100, 200, -1e4, -1e4, 1e4, 1e4, 0));
  add('boxNearGate', [si, 100, 200, 0, 0, 5, 5, NaN], boxNearGate(c, 100, 200, 0, 0, 5, 5, NaN));
  add('pointNearGate', [si, heart.px, heart.py, heart.x + 25, heart.z, 2], pointNearGate(c, heart.px, heart.py, heart.x + 25, heart.z, 2));
}

// THE PICK'S TEST
const prefabObjs = (n) => Array.from({ length: n }, () => ({ pos: { x: rnd(-20, 20), z: rnd(-20, 20) } }));
const names = ['WOD_Camp_01', 'WOD_Rocks_Field_02', 'WOD_Rocks_Cave_01', 'WOD_Mountain_Big', 'WOD_Ruin', null];
for (const si of [1, 2, 3]) {
  const c = clearOf(specs[si]);
  for (let k = 0; k < 18; k++) {
    const name = names[k % names.length];
    const objs = prefabObjs(k % 4);
    const g = c ?? { px: 100, py: 200, x: 400, z: 400 };
    const rect = { x: Math.floor((g.x + rnd(-80, 80)) / 6.4), y: Math.floor((g.z + rnd(-80, 80)) / 6.4) };
    const tile = k % 5 === 0 ? 3.2 : 6.4;
    const args = [si, g.px, g.py, name, objs.map((o) => [o.pos.x, o.pos.z]), [rect.x, rect.y], tile];
    const off = wodSiteOffGate(c, g.px, g.py, name, { obj: objs }, rect, tile);
    const ledger = { refused: false, reach: [] };
    const ok = gateSiteTest(c, g.px, g.py, ledger, tile)(name, { obj: objs }, rect);
    add('siteTest', args, { off, ok, ledger });
  }
}
// THE REACH
for (const [si, spec] of specs.entries()) {
  const c = clearOf(spec);
  const g = c ? (c.list ?? [c])[0] : { px: 100, py: 200, x: 400, z: 400 };
  for (let k = 0; k < 6; k++) {
    const reach = [];
    for (let j = 0; j < 1 + k; j++) {
      const x = g.x + rnd(-100, 100),
        z = g.z + rnd(-100, 100);
      reach.push(x, z, x + rnd(0, 10), z + rnd(0, 10), [0, 2, 8][j % 3]);
    }
    if (k === 5) reach.push(1, 2, 3); // a ragged tail is left alone
    add('reachNearGate', [reach, si, g.px, g.py], reachNearGate(reach, c, g.px, g.py));
  }
}
add('reachNearGate', [[], 1, 100, 200], reachNearGate([], clearOf(specs[1]), 100, 200));

// THE SWEEP: a script of publishes, sweeps and tear-downs over one set of built pixels.
{
  const g0 = site(1200, 100, 200, [400, 410]),
    g1 = site(1300, 100, 201, [100, 100]);
  const arch = { b: 'x', px: 101, py: 200, x: 20, z: 400 };
  const builtInit = [
    { key: '100,200', px: 100, py: 200, gateClearKey: null, gateRefused: false, wodReach: [380, 400, 390, 420, 0] },
    { key: '101,200', px: 101, py: 200, gateClearKey: null, gateRefused: true, wodReach: [] },
    { key: '100,201', px: 100, py: 201, gateClearKey: null, gateRefused: false, wodReach: [90, 90, 95, 95, 2] },
    { key: '5,5', px: 5, py: 5, gateClearKey: null, gateRefused: false, wodReach: [1, 1, 2, 2, 0] },
    { key: '-3,700', px: -3, py: 700, gateClearKey: null, gateRefused: true, wodReach: [] },
  ];
  const script = [
    ['step', { gate: g0 }],
    ['step', { gate: g0 }],
    ['pub', '5,5', 'old'],
    ['step', { gate: g0 }],
    ['step', { gate: g0, arches: [arch] }],
    ['step', { gate: g1 }],
    ['drop', '100,201'],
    ['step', { gate: g1, arches: [arch] }],
    ['step', { gate: null }],
    ['pub', '100,200', null],
    ['step', { gate: null }],
  ];
  const sweep = createGateClearSweep();
  const built = new Map(builtInit.map((p) => [p.key, { ...p, wodReach: [...p.wodReach] }]));
  const out = [];
  for (const op of script) {
    if (op[0] === 'pub') sweep.published(op[1], op[2]);
    else if (op[0] === 'drop') built.delete(op[1]);
    else {
      const again = sweep.step(clearOf(op[1]), built).map((p) => p.key);
      out.push({ again, keys: [...built.values()].map((p) => p.gateClearKey ?? null), state: sweep.state() });
    }
  }
  add('sweep', [builtInit, script], out);
}

// THE SPEW
for (const [seed, n, bearing] of [
  [1, 0, 0],
  [2, 1, 0.5],
  [3, 2, -2],
  [4, 5, 3.1],
  [5, 8, 0],
  [6, 3, NaN],
]) {
  const r = mulberry(seed);
  const launches = spewLaunches(r.next, n, bearing);
  add('spewLaunches', [r.draws, n, bearing], launches);
}
// A ray spec: a floor at `floor` and, past it, a wall at x = `wall` facing -x.
const rayOf = (spec) => {
  const fl = floorRayAt(spec.floor);
  return (from, dir, len) => {
    const a = fl(from, dir, len);
    let b = null;
    if (spec.wall != null && dir[0] > 0) {
      const d = (spec.wall - from[0]) / dir[0];
      if (d >= 0 && d <= len) b = { dist: d, normal: spec.bare ? undefined : [-1, 0, 0] };
    }
    if (a && b) return a.dist <= b.dist ? a : b;
    return a ?? b;
  };
};
for (const [seed, spec, dts] of [
  [11, { floor: 0, wall: null }, [0.016, 0.05, 0.1, 0.3, 0.5, 1, 2, 3]],
  [12, { floor: -1, wall: 6 }, [0.1, 0.2, 0.4, 0.8, 1.6, 3.2]],
  [13, { floor: 0, wall: 3, bare: true }, [0.03, -1, NaN, 0.5, 1, 2, 4]],
  [14, { floor: -100, wall: null }, [2, 2, 2, 2]],
]) {
  const r = mulberry(seed);
  const [launch] = spewLaunches(r.next, 1, r.next() * 6);
  const from = [0, 1.5, 0];
  const p = spewPiece(from, launch);
  const ray = rayOf(spec);
  const trail = dts.map((dt) => {
    const what = flySpew(p, dt, ray);
    return { what, pos: [...p.pos], bounces: p.bounces, speed: p.speedCurrent, t: p.t, rest: p.rest };
  });
  add('flySpew', [from, launch, spec, dts], trail);
  const q = spewPiece(from, launch);
  const steps = [];
  for (let k = 0; k < 40; k++) steps.push(stepSpew(q, ray));
  add('stepSpew', [from, launch, spec], { steps, pos: q.pos, dir: q.dirStart, gravity: q.gravity });
}
for (let k = 0; k < 12; k++) {
  const r = mulberry(100 + k);
  const launches = spewLaunches(r.next, 3, r.next() * 6);
  const from = [rnd(-5, 5), 1.4, rnd(-5, 5)];
  const keep = [
    { centre: [0, 0, 0], r: 8, floorY: 0 },
    { centre: [0, 0, 0], r: 0.5, floorY: 0 },
    { centre: [from[0], 0, from[2]], r: 0.1, floorY: 0 },
    { centre: [0, 0, 0], r: 0, floorY: 0 },
    { centre: [0, 0, 0], r: 8, floorY: NaN },
    null,
  ][k % 6];
  for (const l of launches) {
    add('restOf', [from, l, 0], restOf(from, l, 0));
    add('keepLaunch', [from, l, keep], keepLaunch(from, l, keep));
  }
}

console.log('gate.json', write('gate.json'));
