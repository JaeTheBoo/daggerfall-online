// The road planner, the autopilot, the steering and Travel Options' rules (crates/dfo-travel route.rs, autopilot.rs,
// steer.rs, options.rs): the real JS run over made-up grids, walks and settings, each answer written down as
// [name, args, answer] for tests/route.rs to match bit for bit. No ARENA2 data: every grid is a pattern both sides build
// from the case's own spec (gridOf in tests/route.rs), so the fixture is safe to keep in git.
import { travelCases } from './travelCases.mjs';

import * as rt from '../../src/systems/travel/travelRoute.js';
import * as ap from '../../src/systems/travel/travelAutopilot.js';
import * as st from '../../src/systems/travel/travelSteer.js';
import * as to from '../../src/systems/travel/travelOptions.js';

const { add, write } = travelCases();
const clone = (o) => JSON.parse(JSON.stringify(o));
const SP = [NaN, Infinity, -Infinity, -0];

// ---- shared builders (mirrored in tests/route.rs) ----
const DIRS = [[128, 0, -1], [64, 1, -1], [32, 1, 0], [16, 1, 1], [8, 0, 1], [4, -1, 1], [2, -1, 0], [1, -1, -1]];
const OPP = { 128: 8, 64: 4, 32: 2, 16: 1, 8: 128, 4: 64, 2: 32, 1: 16 };
const bitOf = (dx, dy) => DIRS.find((d) => d[1] === dx && d[2] === dy)?.[0] ?? 0;
/** A grid from its spec: { w, h, roads, tracks (polylines of pixels), water (inclusive rects), off ('sea' | 'land' |
 *  'stripes': the ground past the table) }. */
function gridOf(spec) {
  const { w, h } = spec;
  const stamp = (lines) => {
    if (!lines) return null;
    const a = new Uint8Array(w * h);
    for (const line of lines)
      for (let i = 1; i < line.length; i++) {
        const [ax, ay] = line[i - 1],
          [bx, by] = line[i];
        const bit = bitOf(bx - ax, by - ay);
        if (!bit || ax < 0 || ay < 0 || bx < 0 || by < 0 || ax >= w || bx >= w || ay >= h || by >= h) continue;
        a[ay * w + ax] |= bit;
        a[by * w + bx] |= OPP[bit];
      }
    return a;
  };
  const isWater = (x, y) => {
    if (x < 0 || y < 0 || x >= w || y >= h) {
      if (spec.off === 'land') return false;
      if (spec.off === 'stripes') return (((x + 3 * y) % 11) + 11) % 11 === 0;
      return true;
    }
    return (spec.water ?? []).some(([x0, y0, x1, y1]) => x >= x0 && x <= x1 && y >= y0 && y <= y1);
  };
  return { roads: stamp(spec.roads), tracks: stamp(spec.tracks), isWater, width: w, height: h };
}
const keyOf = (x, y) => `${x},${y}`;
/** planRoute's options from a case's: the grid, then peaks, open-blocked pixels, a fixed `apart`, the sea. */
function optsOf(spec, o) {
  const g = gridOf(spec);
  const peaks = new Set((o.peaks ?? []).map(([x, y]) => keyOf(x, y)));
  const blocked = new Set((o.blocked ?? []).map(([x, y]) => keyOf(x, y)));
  const opts = { ...g };
  if (o.margins) opts.margins = o.margins;
  if (o.maxExpansions != null) opts.maxExpansions = o.maxExpansions;
  if (o.blocked || o.peaks) opts.openBlocked = (_ax, _ay, bx, by, leaving) => !leaving && (blocked.has(keyOf(bx, by)) || peaks.has(keyOf(bx, by)));
  if (o.peaks) opts.peakAt = (x, y) => peaks.has(keyOf(x, y));
  if (o.goalExempt != null) opts.goalExempt = o.goalExempt;
  if (o.apart != null) opts.apart = () => o.apart;
  if (o.sea) opts.sea = o.sea;
  if (o.endPad) opts.endPad = o.endPad;
  if (o.costLaw) opts.costLaw = true;
  opts.lanes = false; // the sea lanes are not ported
  return opts;
}

// ---- the planner ----
const lake = { w: 40, h: 30, water: [[15, 5, 22, 20]], off: 'sea' };
const roadsGrid = {
  w: 40,
  h: 30,
  water: [[18, 0, 19, 12]],
  off: 'sea',
  roads: [
    [[2, 2], [3, 3], [4, 4], [5, 4], [6, 4], [7, 5], [8, 6], [9, 6], [10, 6], [11, 6], [12, 7], [13, 8], [14, 8], [15, 8], [16, 9], [17, 10], [17, 11], [17, 12], [18, 13], [19, 13], [20, 13], [21, 12], [22, 11], [23, 10], [24, 10], [25, 10], [26, 10], [27, 11], [28, 12], [29, 12], [30, 12]],
    [[30, 12], [30, 13], [30, 14], [30, 15], [31, 16], [32, 17], [33, 18], [34, 18], [35, 18]],
    [[33, 25], [34, 25], [35, 25], [36, 26]], // a stub no road joins
  ],
  tracks: [[[5, 4], [5, 5], [5, 6], [5, 7], [6, 8], [7, 9], [8, 10], [9, 10], [10, 10]]],
};
const coast = { w: 40, h: 30, water: [[0, 12, 39, 16], [10, 0, 12, 11]], off: 'sea' };
const strait = { w: 30, h: 20, water: [[0, 0, 29, 19]], off: 'sea' };
const pastLand = { w: 40, h: 30, water: [[30, 0, 32, 20]], off: 'land' };
const pastStripes = { w: 40, h: 30, water: [], off: 'stripes' };
const walled = { w: 40, h: 30, water: [], off: 'sea' };
const plans = [
  [lake, [3, 3], [35, 25], {}],
  [lake, [3, 3], [3, 3], {}],
  [lake, [3, 10], [30, 10], {}],
  [lake, [3, 10], [18, 10], {}], // onto the water: the goal is never refused
  [lake, [18, 10], [3, 10], {}], // from the water
  [lake, [3, 10], [30, 10], { maxExpansions: 20 }],
  [lake, [3, 10], [30, 10], { margins: [2, 4] }],
  [lake, [1, 1], [38, 28], { margins: [1000] }],
  [roadsGrid, [2, 2], [35, 18], {}],
  [roadsGrid, [1, 5], [36, 19], {}],
  [roadsGrid, [10, 10], [30, 14], {}],
  [roadsGrid, [3, 20], [34, 25], {}], // the stub's gap
  [roadsGrid, [2, 2], [35, 18], { costLaw: true }],
  [roadsGrid, [8, 25], [12, 27], {}], // no road near
  [{ ...roadsGrid, tracks: null }, [2, 2], [10, 6], {}],
  [{ ...roadsGrid, roads: null }, [5, 4], [10, 10], {}],
  [walled, [5, 5], [30, 5], { peaks: [[15, 0], [15, 1], [15, 2], [15, 3], [15, 4], [15, 5], [15, 6], [15, 7], [15, 8], [15, 9], [15, 10], [14, 10], [16, 10]] }],
  [walled, [15, 5], [30, 5], { peaks: [[15, 4], [15, 5], [15, 6], [16, 5]] }],
  [walled, [5, 5], [16, 5], { peaks: [[16, 5], [16, 4]], goalExempt: false }],
  [walled, [5, 5], [16, 5], { peaks: [[16, 5], [16, 4]], goalExempt: true }],
  [walled, [5, 5], [30, 5], { blocked: Array.from({ length: 30 }, (_, i) => [20, i]) }],
  [walled, [5, 5], [30, 5], { blocked: Array.from({ length: 30 }, (_, i) => [20, i]), apart: true, margins: [6, 20] }],
  [walled, [5, 5], [30, 5], { blocked: Array.from({ length: 30 }, (_, i) => [20, i]), apart: false, margins: [6, 20] }],
  [coast, [5, 5], [5, 25], {}],
  [coast, [5, 5], [5, 25], { sea: { start: 'land' } }],
  [coast, [5, 5], [5, 25], { sea: { start: 'land', again: true } }],
  [coast, [5, 5], [20, 14], { sea: { start: 'land', goal: 'sea' } }],
  [coast, [20, 14], [5, 25], { sea: { start: 'sea' } }],
  [coast, [20, 14], [30, 25], { sea: { start: 'sea', voyage: true } }],
  [coast, [20, 14], [20, 14], { sea: { start: 'sea', goal: 'land' } }],
  [coast, [5, 5], [5, 5], { sea: { start: 'land', goal: 'sea' } }],
  [strait, [2, 2], [27, 17], { sea: { start: 'sea' } }],
  [strait, [2, 2], [15, 10], { sea: { start: 'sea' } }], // an isle goal: water all round
  [pastLand, [35, 10], [-20, 12], {}],
  [pastLand, [5, 10], [60, 25], {}],
  [pastLand, [-10, -10], [-30, -5], {}],
  [pastLand, [35, 10], [-20, 12], { endPad: 3 }],
  [pastStripes, [5, 5], [-25, 40], {}],
  [{ ...roadsGrid, off: 'land' }, [2, 2], [-15, 10], {}],
  [{ w: 40, h: 30, water: [], off: 'stripes', roads: roadsGrid.roads }, [35, 18], [70, 20], {}],
  [{ w: 30, h: 20, water: [], off: 'land' }, [100, -3000], [130, -2990], {}], // both ends in the Eltheric Ocean's box
  [{ w: 30, h: 20, water: [], off: 'land' }, [5, 5], [130, -2990], {}], // one in it: none
  [{ w: 1000, h: 500, water: [[990, 240, 995, 250]], off: 'land', roads: [[[980, 250], [981, 250], [982, 251], [983, 252], [984, 252]]] }, [978, 249], [1040, 256], {}],
  [{ w: 1000, h: 500, water: [], off: 'land' }, [10, 490], [-40, 560], {}], // past the Bay's south-west corner
];
for (const [spec, f, t, o] of plans) {
  const from = { x: f[0], y: f[1] },
    toP = { x: t[0], y: t[1] };
  add('planRoute', [spec, f, t, o], rt.planRoute(from, toP, optsOf(spec, o)));
}
// a goal past the Bay walled in by the sea: the ladder spends its count, then the greedy search
{
  const spec = { w: 40, h: 30, water: [], off: 'stripes' };
  const g = gridOf(spec);
  const ring = new Set();
  for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) if (Math.max(Math.abs(dx), Math.abs(dy)) === 2) ring.add(keyOf(-60 + dx, 10 + dy));
  const o = { ring: true };
  const opts = { ...g, isWater: (x, y) => ring.has(keyOf(x, y)) || g.isWater(x, y), lanes: false };
  add('planRoute', [spec, [5, 10], [-60, 10], o], rt.planRoute({ x: 5, y: 10 }, { x: -60, y: 10 }, opts));
}
for (const [spec, f, t] of [[roadsGrid, [2, 2], [35, 18]], [roadsGrid, [3, 20], [34, 25]], [roadsGrid, [8, 25], [12, 27]], [roadsGrid, [10, 10], [30, 14]], [{ ...roadsGrid, water: [[0, 19, 39, 29]] }, [3, 20], [34, 25]]]) {
  const g = gridOf(spec);
  const r = rt.drainPlan(rt.roadEndsSteps({ x: f[0], y: f[1] }, { x: t[0], y: t[1] }, g));
  add('roadEnds', [spec, f, t], { f: r.f, t: r.t, strict: r.strict, bridges: [...r.bridges].sort((a, b) => a - b) });
}
for (const [a, b, bit] of [[0, 1, 32], [5, 6, 32], [0, 40, 8], [3, 4, 32], [100, 101, 32]]) {
  const g = gridOf(roadsGrid);
  add('edgeKind', [roadsGrid, a, b, bit], rt.edgeKind(a, b, bit, g.roads, g.tracks));
}
add('openStepBlocked', [], rt.openStepBlocked(null, null, 0, 0, 1, 1));

// ---- the legs ----
/** The host's ring, made up: a pixel answers points when (3x + y) % 4 is 0, two when x + y is also even. */
function ringAt(x, y, from, to) {
  if ((((3 * x + y) % 4) + 4) % 4 !== 0) return null;
  const a = Array.isArray(from) ? from[0] * 10 + from[1] : from.x * 0.5,
    b = Array.isArray(to) ? to[0] * 10 + to[1] : to.z * 0.25;
  const pts = [{ x: x * 1000 + a, z: y * 1000 + b }];
  if ((x + y) % 2 === 0) pts.push({ x: x * 1000 - b, z: y * 1000 + a });
  return pts;
}
/** The roads past the Bay, made up: each listed pixel's byte. */
const bytesOf = (list) => {
  const m = new Map(list.map(([x, y, k, v]) => [`${k}|${x},${y}`, v]));
  return (kind, x, y) => m.get(`${kind}|${x},${y}`) ?? 0;
};
const pastPath = [[1000, 10], [1001, 10], [1002, 11], [1002, 12], [1003, 12], [1004, 12], [1005, 11], [1006, 10], [1007, 10]];
const pastBytes = [];
for (let i = 0; i < pastPath.length; i++) {
  let v = 0;
  for (const j of [i - 1, i + 1]) if (pastPath[j]) v |= bitOf(pastPath[j][0] - pastPath[i][0], pastPath[j][1] - pastPath[i][1]);
  pastBytes.push([pastPath[i][0], pastPath[i][1], 'roads', v]);
  if (i === 4) pastBytes.push([pastPath[i][0], pastPath[i][1], 'tracks', v | 128]);
}
const legCases = [];
for (const [spec, f, t, o] of plans.slice(0, 33)) {
  const p = rt.planRoute({ x: f[0], y: f[1] }, { x: t[0], y: t[1] }, optsOf(spec, o));
  if (p) legCases.push([p.pixels.map((q) => [q.x, q.y]), p.kinds]);
}
legCases.push([pastPath, pastPath.slice(1).map(() => 'road'), pastBytes]);
legCases.push([pastPath, ['road', 'road', 'track', 'track', 'road', 'open', 'road', 'road'], pastBytes]);
legCases.push([pastPath.map(([x, y]) => [x - 1000, y]), pastPath.slice(1).map(() => 'road'), pastBytes]);
legCases.push([[[4, 4]], []]);
legCases.push([[], []]);
legCases.push([[[4, 4], [5, 4], [6, 4], [7, 4]], ['embark', 'sea', 'landfall']]);
legCases.push([[[4, 4], [5, 4], [6, 4], [7, 4]], ['sea', 'sea', 'sea']]);
legCases.push([[[4, 4], [5, 4], [6, 4], [7, 4]], ['road']]);
const mid = (l) => [(l.x + 0.5) * 32768, (499 - l.y + 0.5) * 32768];
/** The routes the forecast reads, per legs: [i, seg, street points, join]. Mirrored in tests/route.rs. */
const WAYS = (legs) => [[0, 0, null, null], [1, 2, [{ x: 1, z: 2 }, { x: 3, z: 4 }, { x: 5, z: 6 }], { x: 9, z: 9 }], [legs.length - 1, -3, [{ x: 7, z: 7 }], null], [99, 1.7, null, { x: 0, z: 0 }]];
for (const [k, [px, kinds, bytes]] of legCases.entries()) {
  const pixels = px.map(([x, y]) => ({ x, y }));
  for (const mode of [0, 1, 2]) {
    const start = mode >= 1 && pixels.length ? { x: mid(pixels[0])[0] + 1234.5, z: mid(pixels[0])[1] - 777 } : null;
    const end = mode === 2 && pixels.length ? { x: mid(pixels[pixels.length - 1])[0] - 300, z: mid(pixels[pixels.length - 1])[1] + 50 } : null;
    const opts = { ringAt: mode === 0 && k % 2 ? null : ringAt, start, end, roadBytes: bytesOf(bytes ?? []) };
    const legs = rt.routeLegs(pixels, kinds, opts);
    const answer = { legs, draws: [] };
    if (legs.length) {
      const me = start ?? { x: 1000.25, z: -5 };
      const fin = end ?? { x: mid(legs[legs.length - 1])[0] + 10, z: mid(legs[legs.length - 1])[1] - 10 };
      for (const place of [false, true]) {
        const via = rt.finalRoadVia(legs, fin, (l) => mid(l), { place });
        const natives = rt.routeDrawPoints(me, legs, fin, mid, via);
        const ways = [];
        for (const [i, seg, street, join] of WAYS(legs))
          ways.push(rt.wayStillToWalk(me, { legs, i, street: street ? { pts: street } : undefined, join: join ?? undefined }, seg, natives));
        answer.draws.push({ via, natives: natives.map((p) => ({ p: [p[0], p[1]], via: p.via ?? null })), ways });
      }
    }
    add('routeLegs', [px, kinds, mode, k % 2, bytes ?? []], answer);
  }
}
add('wayStillToWalk', [{ x: 0, z: 0 }, null, 0, []], rt.wayStillToWalk({ x: 0, z: 0 }, null, 0, []));
add('finalRoadVia', [[{ x: 1, y: 1, kind: 'road' }], { x: 0, z: 0 }, false], rt.finalRoadVia([{ x: 1, y: 1, kind: 'road' }], { x: 0, z: 0 }, mid));
for (const me of [{ x: 0, z: 0 }, { x: 50, z: 120 }, { x: -1e9, z: 3 }, { x: NaN, z: 1 }, { x: Infinity, z: 0 }, { x: -0, z: -0 }]) {
  for (const [a, b] of [[{ x: 0, z: 0 }, { x: 100, z: 0 }], [{ x: 10, z: 10 }, { x: 10, z: 10 }], [{ x: -5, z: 7 }, { x: 33.3, z: -91.25 }], [{ x: 0, z: NaN }, { x: 1, z: 1 }]])
    add('joinPoint', [me, a, b], rt.joinPoint(me, a, b));
}
for (const kinds of [[], ['road'], ['road', 'open', 'track'], ['sea', 'embark', 'landfall', 'open'], ['open', 'open', 'road']]) {
  add('roadShare', [kinds], rt.roadShare(kinds));
  add('crossesWater', [kinds], rt.crossesWater(kinds));
}
for (const [a, b] of [[[3, 3], [35, 25]], [[3, 10], [30, 10]], [[3, 3], [3, 3]], [[1, 1], [14, 29]], [[25, 2], [26, 28]], [[-5, -5], [2, 2]]]) {
  const g = gridOf(lake);
  add('dryLine', [lake, a, b], rt.dryLine({ x: a[0], y: a[1] }, { x: b[0], y: b[1] }, g.isWater));
}
{
  const spec = { w: 40, h: 30, water: [[0, 0, 39, 29]], off: 'sea' };
  const isle = { w: 40, h: 30, water: [[0, 0, 39, 29]], off: 'sea' };
  const gi = gridOf(isle);
  const land = new Set(['20,10', '20,11', '21,11', '8,20']);
  const wetIsle = (x, y) => !land.has(keyOf(x, y)) && gi.isWater(x, y);
  for (const [s, path] of [
    [spec, [[2, 2], [3, 3], [4, 4], [5, 5], [6, 5], [7, 5], [8, 6], [9, 7], [10, 8]]],
    [spec, [[2, 2], [3, 2]]],
    [isle, Array.from({ length: 30 }, (_, i) => [3 + i, 5 + Math.floor(i / 3)])],
    [isle, Array.from({ length: 25 }, (_, i) => [2 + i, 25 - Math.floor(i * 0.8)])],
  ]) {
    const w = s === isle ? wetIsle : gridOf(s).isWater;
    add('seaTaut', [s, path, s === isle], rt.seaTaut(path.map(([x, y]) => ({ x, y })), w).map((p) => [p.x, p.y]));
  }
}

// ---- the autopilot ----
for (const [a, b, c, d] of [[0, 0, 10, 10], [5, -3, -7, 2], [0, 0, 0, 0], [1, 2, 1, 2.0000001], [-0, 0, 0, -0], [NaN, 0, 1, 1], [Infinity, 0, 1, 1], [1e9, -1e9, 3, 4], [16384, 16384, 16384, 50000]])
  add('calculateYaw', [a, b, c, d], ap.calculateYaw(a, b, c, d));
const rects = [{ xMin: 0, zMin: 0, xMax: 100, zMax: 50 }, { xMin: -10, zMin: -10, xMax: -10, zMax: 5 }, { xMin: 1.5, zMin: 2.5, xMax: 3.5, zMax: 4.5 }];
for (const r of rects)
  for (const [x, z] of [[0, 0], [100, 50], [50, 25], [-20, 70], [150, -5], [NaN, 0], [3.5, 4.4], [-0, -0]]) {
    add('rectContains', [r, x, z], ap.rectContains(r, x, z));
    add('rectDistance', [r, x, z], ap.rectDistance(r, x, z));
  }
for (const r of [...rects, { xMin: -3, zMin: -3, xMax: 0, zMax: 0 }, { xMin: 1, zMin: 1, xMax: 2, zMax: 2 }]) add('rectCentre', [r], ap.rectCentre(r));
for (const [a, b, c] of [[[0, 0], [0, 10], [10, 10]], [[0, 0], [0, 10], [0, 20]], [[0, 0], [0, 0], [1, 1]], [[0, 0], [5, 5], [0, 0]], [[1, 2], [3, 1], [3.5, -7]], [[0, 0], [NaN, 1], [2, 2]]])
  add('turnAt', [a, b, c], ap.turnAt(a, b, c));
const lanes = [{ ax: 0, az: 0, bx: 1000, bz: 0 }, { ax: 0, az: 0, bx: 0, bz: 0 }, { ax: -500, az: 300, bx: 700, bz: -900 }];
for (const l of lanes)
  for (const [x, z, look] of [[0, 0, 0], [500, 40, 512], [999, 0, 4096], [1500, 3, 10], [-300, -300, 100], [NaN, 0, 10], [10, 10, -50]])
    add('lanePursuit', [x, z, l, look], ap.lanePursuit(x, z, l, look));
const paths = [
  [[[0, 0], [1000, 0], [1000, 1000], [0, 1000]], null],
  [[[0, 0], [1000, 0]], [[1000, 1000], [2000, 1000]]],
  [[[0, 0], [600, 0], [0, 50], [600, 100]], null],
  [[[5, 5], [5, 5], [10, 5]], null],
];
for (const [p, ahead] of paths)
  for (const [x, z, seg, look] of [[0, 0, 0, 100], [990, 10, 0, 512], [1005, 500, 0, 300], [500, 990, 1, 2000], [-50, -50, 5, 10], [300, 30, 0, 5000], [NaN, NaN, 0, 10], [1000, 1, 2, 0]])
    add('pathPursuit', [x, z, p, seg, look, ahead], ap.pathPursuit(x, z, p, seg, look, ahead));
for (const a of [{ speed: 10, dt: 0.016, scale: 100 }, { speed: 10, dt: 1, scale: 100 }, { speed: 0 }, { speed: 5, dt: 0.1, scale: 0.5, floor: 1, margin: 2, maxFrameDt: 0.05 }, { speed: NaN, dt: 1, scale: 1 }])
  add('travelLookaheadFor', [{ speed: 0, dt: 0, scale: 1, maxFrameDt: 0.25, floor: 64, margin: 1.5, ...a }], ap.travelLookaheadFor(a));
const heightAt = (x, z) => (x > 1000 ? NaN : z > 5000 ? -Infinity : x * 0.1 + z);
for (const [feet, yaw, look, streaming] of [[[0, 0, 0], 0, 100, true], [[990, 0, 0], Math.PI / 2, 64, true], [[990, 0, 0], Math.PI / 2, 64, false], [[0, 0, 4990], 0, 64, true], [[2000, 0, 0], 1, 1, true], [[0, 0, 0], NaN, 64, true]])
  add('travelDriveForward', [feet, yaw, look, streaming], ap.travelDriveForward({ feet, yaw, lookahead: look, heightAt, streaming, forward: 0.8 }));

/** A walk: an autopilot made, then each frame's position (and a re-aim mid-way), its answers and state written. */
const apState = (a) => ({ yaw: a.yaw, pitch: a.pitch, seg: a.seg, walk: { at: a.walk.at ? [a.walk.at.x, a.walk.at.z] : null, reach: a.walk.reach, share: a.walk.share }, inPixel: a.inDestinationMapPixel, edge: a.edgeArrival, runYaw: a.runYaw, steerTarget: [a.steerTarget.x, a.steerTarget.z], corners: a.corners, ahead: a.ahead, rect: a.destinationWorldRect, centre: [a.destinationCentre.x, a.destinationCentre.z] });
const P = 32768;
const walks = [
  { pixel: [10, 10], rect: [10 * P, 10 * P, P, P], speed: 1, opts: { grow: true, isLocation: true }, steps: 30, from: [5 * P, 7 * P], v: [0.3, 0.2] },
  { pixel: [10, 10], rect: [10 * P, 10 * P, P, P], speed: 0.8, opts: { grow: true, isLocation: true, edgeArrival: true }, steps: 30, from: [5 * P, 7 * P], v: [0.3, 0.2] },
  { pixel: [3, 3], rect: [3 * P + 1000, 3 * P + 1000, 2000, 2000], speed: 1, opts: {}, steps: 25, from: [P, P], v: [0.1, 0.1], wobble: 3000 },
  { pixel: [3, 3], rect: [3 * P, 3 * P, 2000, 2000], speed: 1, opts: { lane: { ax: 0, az: 0, bx: 3 * P + 1000, bz: 3 * P + 1000 } }, steps: 25, from: [-500, 300], v: [0.15, 0.15], wobble: 800 },
  { pixel: [3, 3], rect: [3 * P, 3 * P, 2000, 2000], speed: 1, opts: { isLocation: true, path: [[0, 0], [P, 0], [P, P], [2 * P, 2 * P], [3 * P + 1000, 3 * P + 1000]], cornerTurn: 22.5, lookMin: 100, lookMax: 200 }, steps: 40, from: [0, 0], v: [0.12, 0.1] },
  { pixel: [3, 3], rect: [3 * P, 3 * P, 2000, 2000], speed: 1, opts: { path: [{ x: 0, z: 0 }, { x: P, z: 100 }], ahead: [[2 * P, 200], [2 * P, P]], cornerTurn: 22.5 }, steps: 20, from: [0, 0], v: [0.08, 0.001] },
  { pixel: [3, 3], rect: [3 * P, 3 * P, 2000, 2000], speed: 1, opts: { path: [[0, 0], [P, 0]], ahead: [[P, P]], cornerTurn: 22.5 }, steps: 20, from: [0, 0], v: [0.08, 0.002], reaim: 10 },
  { pixel: [2, 2], rect: [2 * P, 2 * P, 3000, 3000], speed: 1, opts: { path: [[0, 0], [20000, 0], [20000, 20000], [40000, 41000], [2 * P + 1500, 2 * P + 1500]], cornerTurn: 22.5 }, steps: 60, from: [0, 0], v: [0, 0], follow: 3700 },
  { pixel: [2, 2], rect: [2 * P, 2 * P, 3000, 3000], speed: 0.8, opts: { isLocation: true, path: [[0, 0], [9000, 300], [9000, 9000], [2 * P + 1500, 2 * P + 1500]], lookMin: 64, lookMax: 300 }, steps: 80, from: [100, -50], v: [0, 0], follow: 2100 },
  { pixel: [2, 2], rect: [2 * P, 2 * P, 3000, 3000], speed: 1, opts: { grow: true, isLocation: true }, steps: 40, from: [0, 0], v: [0, 0], follow: 6000 },
];
for (const [wi, w] of walks.entries()) {
  const a = new ap.TravelAutopilot({ x: w.pixel[0], y: w.pixel[1] }, ap.rectOf(...w.rect), w.speed, w.opts);
  let arrivals = 0;
  a.onArrival = () => arrivals++;
  const frames = [];
  let [x, z] = w.from;
  for (let i = 0; i < w.steps; i++) {
    if (w.reaim === i)
      a.initTargetRect({ x: 4, y: 4 }, ap.rectOf(4 * P, 4 * P, P, P), 0.8, { lane: { ax: P, az: 0, bx: 4 * P, bz: 4 * P }, edgeArrival: true });
    const wob = w.wobble ? ((i * 7919) % 13) * w.wobble / 13 - w.wobble / 2 : 0;
    const px = Math.floor(x / P),
      py = Math.floor(z / P);
    const out = a.update({ worldX: x, worldZ: z + wob, mapPixelX: px, mapPixelY: py });
    frames.push({ at: [x, z + wob, px, py], reaim: w.reaim === i, out, state: apState(a) });
    if (out.arrived) break;
    if (w.follow) {
      x += Math.sin((out.yaw * Math.PI) / 180) * w.follow * out.forward * (1 + (i % 4) * 0.25);
      z += Math.cos((out.yaw * Math.PI) / 180) * w.follow * out.forward * (1 + (i % 4) * 0.25);
    } else {
      x += w.v[0] * P * (1 + (i % 3) * 0.1);
      z += w.v[1] * P;
    }
  }
  add('autopilotWalk', [w.pixel, w.rect, w.speed, w.opts, wi], { frames, arrivals, look: a.mouseLookAtDestination() });
}

// ---- the steering ----
/** The world of a steering case: boxes [x0, z0, x1, z1] in metres. The probe's feeler starts `lateral` to the right of
 *  the body and meets the first box it enters (0 from inside one). Mirrored in tests/route.rs. */
function boxProbe(boxes, body) {
  return (dx, dz, lateral, max) => {
    const sx = body.x + dz * lateral,
      sz = body.z - dx * lateral;
    let best = Infinity;
    for (const [x0, z0, x1, z1] of boxes) {
      let t0 = 0,
        t1 = Infinity,
        ok = true;
      for (const [s, d, lo, hi] of [[sx, dx, x0, x1], [sz, dz, z0, z1]]) {
        if (d === 0) {
          if (s < lo || s > hi) ok = false;
          continue;
        }
        let a = (lo - s) / d,
          b = (hi - s) / d;
        if (a > b) [a, b] = [b, a];
        if (a > t0) t0 = a;
        if (b < t1) t1 = b;
      }
      if (ok && t0 <= t1 && t0 < best) best = t0;
    }
    return best > max ? Infinity : best;
  };
}
const steerWorlds = [
  { name: 'open', boxes: [], target: [0, 200], frames: 40 },
  { name: 'wall', boxes: [[-6, 20, 6, 22]], target: [0, 80], frames: 140 },
  { name: 'wall-off', boxes: [[-30, 20, 2, 22]], target: [3, 80], frames: 140, from: [4, 0] },
  { name: 'pocket', boxes: [[-8, 20, 8, 21], [-8, 0, -7, 21], [7, 0, 8, 21], [-8, -40, 8, -39]], target: [0, 100], frames: 200 },
  { name: 'gap', boxes: [[-40, 30, -0.5, 31], [0.6, 30, 40, 31]], target: [0, 90], frames: 120 },
  { name: 'trees', boxes: [[-3, 15, -1, 17], [1, 25, 3, 27], [-2, 35, 0, 37], [2, 45, 4, 47], [-4, 55, -1, 57]], target: [0, 120], frames: 160 },
  { name: 'stuck', boxes: [], target: [0, 200], frames: 30, still: true },
  { name: 'jump', boxes: [[-6, 20, 6, 22]], target: [0, 80], frames: 60, jumpAt: 10 },
  { name: 'strafe', boxes: [[-6, 20, 6, 22]], target: [0, 80], frames: 60, manual: [5, 25] },
  { name: 'pathed', boxes: [[-1, 10, 1, 11]], target: [0, 60], frames: 60, pathed: true },
  { name: 'nan', boxes: [], target: [NaN, 10], frames: 5 },
  { name: 'cage', boxes: [[-3, 3, 3, 4], [-4, -3, -3, 4], [3, -3, 4, 4], [-3, -4, 3, -3]], target: [0, 50], frames: 60 },
  { name: 'budget', boxes: [[-8, 20, 8, 21], [-8, 0, -7, 21], [7, 0, 8, 21]], target: [0, 100], frames: 200, params: { detourBudget: 15 } },
  { name: 'longwall', boxes: [[-200, 20, 200, 22]], target: [0, 80], frames: 250 },
  { name: 'feelers', boxes: [[-6, 20, 6, 22], [-20, 30, 20, 31]], target: [0, 80], frames: 150, params: { maxFeelers: 7 } },
  { name: 'newkey', boxes: [[-6, 20, 6, 22]], target: [0, 80], frames: 60, keyAt: 20, retarget: [30, [20, 100]] },
];
for (const w of steerWorlds) {
  const steer = st.createTravelSteer(w.params ? { ...st.TRAVEL_STEER, ...w.params } : st.TRAVEL_STEER);
  const body = { x: w.from?.[0] ?? 0, z: w.from?.[1] ?? 0 };
  let target = w.target,
    key = 1;
  const frames = [];
  for (let i = 0; i < w.frames; i++) {
    if (w.keyAt === i) key = 2;
    if (w.retarget?.[0] === i) target = w.retarget[1];
    if (w.jumpAt === i) body.z += 300;
    const yaw = Math.atan2(target[0] - body.x, target[1] - body.z);
    const reach = 0.5 + (i % 4) * 0.25;
    const inp = { key, x: body.x, z: body.z, tx: target[0], tz: target[1], yaw, goal: Math.hypot(target[0] - body.x, target[1] - body.z), reach, quantum: 0.2, asked: w.still ? reach : i ? reach * 0.9 : 0, manual: !!w.manual && i >= w.manual[0] && i < w.manual[1], pathed: !!w.pathed };
    const out = { ...steer.step(inp, boxProbe(w.boxes, body)) };
    const s = steer.state;
    frames.push({ inp: { ...inp }, out, state: { side: s.side, k: s.k, episode: s.episode, probes: s.probes, holds: s.holds, flips: s.flips, episodes: s.episodes, grind: s.grind, walked: s.walked, noGain: s.noGain, sBlock: s.sBlock, commitLeft: s.commitLeft } });
    if (out.stop) break;
    if (!w.still) {
      const stepLen = out.forward * reach;
      body.x += Math.sin(out.yaw) * stepLen;
      body.z += Math.cos(out.yaw) * stepLen;
    }
  }
  add('steerWalk', [w], frames.map(({ out, state }) => ({ out, state })));
}
for (const a of [[10, 0.016, 100], [10, 1, 100], [-1, 1, 1], [5, -1, 2], [NaN, 1, 1], [7, 0.1, Infinity]]) add('travelFrameReach', a, st.travelFrameReach(...a));
add('steerConsts', [], { FEELER_HEIGHT: st.FEELER_HEIGHT, FEELER_LEG: st.FEELER_LEG, WALKABLE_NY: st.WALKABLE_NY, FEELER_RIDES: st.FEELER_RIDES });

// steerDrive: an autopilot's drive through the steering, each frame
for (const [wi, spec] of [
  { rect: [100 * 39.5, 3000 * 39.5, 2000, 2000], opts: {}, boxes: [[-6, 20, 6, 22]], frames: 80 },
  { rect: [0, 3000 * 39.5, 2000, 2000], opts: { path: [[0, 0], [0, 40 * 39.5], [30 * 39.5, 40 * 39.5], [30 * 39.5, 3000 * 39.5]], cornerTurn: 22.5 }, boxes: [[-3, 41, 3, 45]], frames: 80, strafe: [20, 30] },
].entries()) {
  const R = 39.5;
  const a = new ap.TravelAutopilot({ x: 5, y: 5 }, ap.rectOf(...spec.rect), 1, spec.opts);
  const steer = st.createTravelSteer();
  const body = { x: 0, z: 0 };
  const frames = [];
  for (let i = 0; i < spec.frames; i++) {
    const wx = body.x * R,
      wz = body.z * R,
      px = Math.floor(wx / 32768),
      py = Math.floor(wz / 32768);
    const drive = a.update({ worldX: wx, worldZ: wz, mapPixelX: px, mapPixelY: py });
    const frame = { speed: 6, dt: 0.05 + (i % 3) * 0.02, scale: 2, asked: i ? 0.6 : 0, ratio: R, strafe: !!spec.strafe && i >= spec.strafe[0] && i < spec.strafe[1] };
    const before = { ...drive };
    const stop = drive.arrived ? null : st.steerDrive(steer, drive, wx, wz, a, frame, boxProbe(spec.boxes, body));
    frames.push({ at: [wx, wz, px, py], frame, before, drive: { ...drive }, stop, seg: a.seg });
    if (drive.arrived || stop) break;
    const len = drive.forward * 0.8;
    body.x += Math.sin((drive.yaw * Math.PI) / 180) * len;
    body.z += Math.cos((drive.yaw * Math.PI) / 180) * len;
  }
  add('steerDrive', [spec, wi], frames.map(({ before, drive, stop, seg }) => ({ before, drive, stop, seg })));
}

// the collider probe over a made-up collider: a slope, a hole, boxes with their faces' normals
const colBoxes = [
  [4, 0, -2, 6, 3, 2], // a wall
  [10, 0, -3, 14, 0.4, 3], // a low deck: its top is walked on
  [20, -5, -1, 21, 5, 1],
  [-6, 1.2, -1, -3, 1.4, 1], // an overhang: met from beneath
];
function colliderOf(boxes) {
  return {
    heightAt: (x, z) => (x > 30 ? NaN : x < -20 ? -Infinity : 0.05 * x + 0.01 * z),
    raycastHit(o, d, max, _skip, hit) {
      hit.dist = Infinity;
      for (const b of boxes) {
        let t0 = -Infinity,
          t1 = Infinity,
          axis = -1,
          sgn = 0,
          ok = true;
        for (let k = 0; k < 3; k++) {
          const lo = b[k],
            hi = b[k + 3];
          if (d[k] === 0) {
            if (o[k] < lo || o[k] > hi) ok = false;
            continue;
          }
          let a = (lo - o[k]) / d[k],
            c = (hi - o[k]) / d[k],
            s = -1;
          if (a > c) {
            [a, c] = [c, a];
            s = 1;
          }
          if (a > t0) {
            t0 = a;
            axis = k;
            sgn = s;
          }
          if (c < t1) t1 = c;
        }
        if (!ok || t0 > t1 || t0 < 0 || t0 > max || axis < 0 || !(t0 < hit.dist)) continue;
        hit.dist = t0;
        hit.normal = [0, 0, 0];
        hit.normal[axis] = sgn;
      }
      return hit;
    },
  };
}
{
  const col = colliderOf(colBoxes);
  for (const feet of [[0, 0, 0], [0, 1, 0], [8, 0.4, 0], [-10, 0, 0], [25, 0, 0], [12, 0.45, 0]])
    for (const [dx, dz] of [[1, 0], [-1, 0], [0.6, 0.8], [0, 1], [0.8, -0.6]])
      for (const lat of [0, 0.45, -0.45])
        for (const max of [3, 9, 30]) {
          const probe = st.createColliderProbe({ collider: col, feet: () => feet });
          add('colliderProbe', [colBoxes, feet, dx, dz, lat, max], probe(dx, dz, lat, max));
        }
}

// ---- Travel Options' rules ----
const legsOf = (kinds) => kinds.map((k, i) => ({ x: 10 + i, y: 10 + (i > 2 ? 2 : 0), kind: k }));
for (const kinds of [['road', 'open', 'road'], ['road', 'open', 'track'], ['open', 'open', 'road'], ['road', 'open', 'open'], ['road', 'track', 'open', 'road'], ['road']])
  for (let i = 0; i < kinds.length + 1; i++) add('bridgedRoadLeg', [legsOf(kinds), i], to.bridgedRoadLeg(legsOf(kinds), i));
const settingMaps = [
  {},
  { 'roads-hazelnut|Enabled': true, 'roads-hazelnut|RiversAndStreams': 1, 'travel-options|RoadsIntegration.Enable': true, 'travel-options|RoadsIntegration.VariableSizeDots': 'yes', 'travel-options|RoadsJunctionMap.Enable': true, 'travel-options|RoadsIntegration.EnableWaterways': true, 'travel-options|RoadsJunctionMap.Circular': false, 'travel-options|RoadsJunctionMap.FilterMode': 2.9, 'travel-options|CautiousTravel.SpeedPenalty': 20, 'travel-options|CautiousTravel.FatigueMinimumValue': '6', 'travel-options|RoadsIntegration.MarkLocationColor': '#abc', 'travel-options|RoadsJunctionMap.PlayerColor': [300, -4, 12.7, 255], 'travel-options|LocationColours.City': 'FF00FF80', 'travel-options|LocationColours.Farm': '#12345', 'travel-options|LocationColours.Coven': 'zz0000' },
  { 'travel-options|CautiousTravel.SpeedPenalty': 'abc', 'travel-options|GeneralOptions.LocationPause': 1e10, 'travel-options|RoadsJunctionMap.ScreenSize': -3.7, 'travel-options|GeneralOptions.AllowWeather': 0, 'travel-options|GeneralOptions.AvoidObstacles': ' ', 'travel-options|LocationColours.Hamlet': [1, 2, 3], 'travel-options|LocationColours.Village': ' #1234 ' },
];
for (const [i, m] of settingMaps.entries()) {
  const read = (v, k) => m[`${v}|${k}`];
  add('readTravelOptionsSettings', [m, null], to.readTravelOptionsSettings(read));
  const boot = clone(to.readTravelOptionsSettings((v, k) => settingMaps[(i + 1) % settingMaps.length][`${v}|${k}`]));
  add('readTravelOptionsSettings', [m, boot], to.readTravelOptionsSettings(read, boot));
}
for (const c of [true, false]) add('travelSpeedMultiplier', [c, { cautiousTravelMultiplier: 0.8, recklessTravelMultiplier: 1 }], to.travelSpeedMultiplier(c, { cautiousTravelMultiplier: 0.8, recklessTravelMultiplier: 1 }));
for (const t of [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 99, -1])
  for (const m of ['', 'hamlet of Foo']) {
    add('locationTypeName', [t], to.locationTypeName(t));
    add('locationTypeString', [t, m], to.locationTypeString(t, m));
  }
for (const [l, s, m] of [[50, 50, 75], [10, 20, 75], [100, 100, 50], [NaN, 1, 2], [1, 1, NaN], [-0, 50, 0]]) add('avoidEncounterChance', [l, s, m], to.avoidEncounterChance(l, s, m));
const townRects = [];
for (const [ox, oz, tr, city, custom] of [[10 * P, 20 * P, { x: 0, y: 0, width: 128, height: 128 }, true, false], [3 * P, 4 * P, { x: 40, y: 32, width: 48, height: 64 }, false, true], [0, 0, { x: 10.5, y: 3, width: 20, height: 7 }, false, false], [-P, 400 * P, { x: 56, y: 56, width: 16, height: 16 }, true, false]]) {
  const r = to.locationRectsOf(ox, oz, tr, city, custom);
  add('locationRectsOf', [ox, oz, tr, city, custom], r);
  add('locBorderCornerRects', [r.locationRect, r.locationBorderRect], to.locBorderCornerRects(r.locationRect, r.locationBorderRect));
  townRects.push(r);
}
for (let dx = -2; dx <= 2; dx++) for (let dy = -2; dy <= 2; dy++) add('ringSideOf', [dx, dy], to.ringSideOf(dx, dy));
add('ringSideOf', [NaN, 1], to.ringSideOf(NaN, 1));
for (const [ri, r] of townRects.entries()) {
  const L = r.locationRect,
    B = r.locationBorderRect,
    cx = (L.xMin + L.xMax) / 2,
    cz = (L.zMin + L.zMax) / 2,
    hw = (L.xMax - L.xMin) / 2,
    hz = (L.zMax - L.zMin) / 2;
  const pts = [[cx, cz], [L.xMin - 10, cz], [L.xMax + 10, L.zMax + 10], [cx + hw * 0.9, cz - hz * 0.95], [cx - hw * 0.5, cz + hz * 0.8], [L.xMin, L.zMin], [cx + 1, cz], [cx + hw * 0.3, cz + hz * 0.2], [B.xMin - 100, B.zMin - 100], [NaN, cz]];
  const mid = { x: cx + ((ri % 2) * 500 - 250), z: cz + 300 };
  for (const [x, z] of pts) {
    const p = { x, z };
    add('ringSideAt', [L, p], to.ringSideAt(L, p));
    add('spotOffTown', [L, B, p], to.spotOffTown(L, B, p));
    add('spotOffTownFor', [p, ri % 3 === 2 ? null : r, null], to.spotOffTownFor(p, ri % 3 === 2 ? null : r, null));
    add('spotOffTownFor', [p, r, { x: cx, z: cz }], to.spotOffTownFor(p, r, { x: cx, z: cz }));
    for (const [q, pad] of [[{ x: cx, z: cz }, 0], [{ x: B.xMax + 50, z: B.zMax + 50 }, 0], [{ x: L.xMin - 1, z: L.zMax + 1000 }, 100], [{ x: x + 1, z: z }, 0]])
      add('segmentCrossesRect', [p, q, L, pad], to.segmentCrossesRect(p, q, L, pad));
    for (const yaw of [0, 30, 100, 170, 200, 250, 300, 359])
      add('circumnavigateTarget', [x, z, yaw, L, B], to.circumnavigateTarget(x, z, yaw, L, B, to.locBorderCornerRects(L, B)));
  }
  const steps = [];
  for (let dx = -1; dx <= 1; dx++) for (let dy = -1; dy <= 1; dy++) steps.push([dx, dy]);
  steps.push([3, -2], [-5, 0]);
  for (const a of steps) for (const b of steps) add('ringPassPoints', [L, B, a, b, mid], to.ringPassPoints(L, B, a, b, mid));
  for (const [x, z] of ri < 2 ? pts : []) {
    const p = { x, z };
    for (const s of steps) {
      add('ringPassPoints', [L, B, p, s, mid], to.ringPassPoints(L, B, p, s, mid));
      add('ringPassPoints', [L, B, s, p, mid], to.ringPassPoints(L, B, s, p, mid));
    }
    for (const [x2, z2] of pts.slice(0, 5)) add('ringPassPoints', [L, B, p, { x: x2, z: z2 }, mid], to.ringPassPoints(L, B, p, { x: x2, z: z2 }, mid));
  }
  // a band's corner walked round (circumnavigateTarget on the corner squares)
  for (const c of Object.values(to.locBorderCornerRects(L, B))) {
    const x = (c.xMin + c.xMax) / 2,
      z = (c.zMin + c.zMax) / 2;
    for (const yaw of [10, 60, 150, 260, 320]) add('circumnavigateTarget', [x, z, yaw, L, B], to.circumnavigateTarget(x, z, yaw, L, B, to.locBorderCornerRects(L, B)));
  }
}
add('optionsConsts', [], { SEA_LEG_LO: to.SEA_LEG_LO, SEA_SPOT_SIZE: to.SEA_SPOT_SIZE, LEG_CHAIN_MAX: to.LEG_CHAIN_MAX, IGNORE_ENCOUNTERS_SECONDS: to.IGNORE_ENCOUNTERS_SECONDS, CLIMATE_OCEAN: to.CLIMATE_OCEAN, RESTART: to.TRAVEL_OPTIONS_RESTART_KEYS });

const n = write('route.json');
console.log(`travel route: ${n} cases`);
