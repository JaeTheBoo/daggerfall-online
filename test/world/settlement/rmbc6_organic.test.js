// A GROWN TOWN'S OUTSKIRTS HUG IT AND FOLLOW ITS ROADS. Each
// sector starts at its town's square's own edge along its span, a street out and a setback; it reaches out as squarely as
// it faces a road leaving the town, a road's sector its whole depth; a road bars a building, never its cell, so houses line
// it; an end is left ragged. A Bay village and a Hammerfell town beside it (TAMRIEL-WIDE). Pins mutation-checked
// (tools/mutants/rmbc6.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { coreEdge, rectEdge, roadReach, layoutSettlement, yardTrees, TAU } from '../../../src/world/settlement/settlementLayout.js';
import { onRoad, dressSettlement } from '../../../src/world/settlement/settlementGen.js';
import { townGrowthJob, standTownGrowth, roadsOut, growthInput, growthBlocked } from '../../../src/world/settlement/townGrowth.js';
import { validateSettlement } from '../../../src/world/settlement/settlementContract.js';
import { distanceToSegment as distance, inOrOn } from '../../../src/world/settlement/settlementGeometry.js';
import { STEP_MAX } from '../../../src/world/settlement/settlementLimits.js';
import { PAD_CLEAR } from '../../../src/world/settlement/settlementGround.js';
import { RIBBON, traceRoad } from '../../../src/world/settlement/settlementRibbon.js';
import { SETTLEMENT_STYLES } from '../../../src/world/settlement/settlementStyles.js';
import { BUILDING_TYPES } from '../../../src/world/buildingNames.js';
import { SAMPLE_M, sampleEnv } from '../../../src/world/settlement/settlementStand.js';
import { MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE } from '../../../src/world/terrain/terrainSampler.js';

const M = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE, D = 129, T = 128;
/** The test's land: a gentle grade east and a swell north and south, its town's rect level. */
function groundOf(blocks = 2) {
  const s = new Float32Array(D * D);
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) s[x * D + y] = (60 + 0.01 * x * SAMPLE_M + 3 * Math.sin(y / 11)) / M;
  const half = blocks * 8;
  for (let x = 64 - half; x <= 64 + half; x++) for (let y = 64 - half; y <= 64 + half; y++) s[x * D + y] = s[64 * D + 64];
  return s;
}
function town(roadsFn, style = 'IliacBay', mapId = 7001, blocks = 3) {
  const s = groundOf(blocks);
  const half = blocks * 8, rect = { xMin: 64 - half, xMax: 64 + half, yMin: 64 - half, yMax: 64 + half };
  const paths = new Uint8Array(T * T);
  roadsFn(paths);
  const job = townGrowthJob({ mapTableData: { mapId, locationType: 2 }, name: 'Oakmere' }, style, style === 'IliacBay' ? 17 : 63);
  return standTownGrowth(200, 200, s, job, rect, { paths });
}
const bearing = (e, n, c) => { const u = Math.atan2(e - c[0], n - c[1]); return u < 0 ? u + TAU : u; };
const apart = (a, b) => Math.abs(Math.atan2(Math.sin(a - b), Math.cos(a - b)));

test('ORGANIC a core\'s edge along a span: at a corner the span holds, else at its end nearer one; never under the shorter half; a town wider than deep a rectangle (mutants: the corner, the ends, the rectangle)', () => {
  const square = [100, 100], long = [150, 50];
  assert.ok(Math.abs(coreEdge(square, 0.6, 1.0) - 100 * Math.SQRT2) < 1e-9, 'a span over the north-east corner');
  assert.ok(Math.abs(coreEdge(square, -0.1, 0.1) - 100 / Math.cos(0.1)) < 1e-9, 'a span over the north side\'s middle');
  assert.ok(Math.abs(coreEdge(square, 0.2, 0.5) - 100 / Math.cos(0.5)) < 1e-9, 'the end nearer the corner');
  assert.ok(Math.abs(coreEdge(square, TAU + 0.6, TAU + 1.0) - 100 * Math.SQRT2) < 1e-9, 'past a turn');
  for (let u = 0; u < TAU; u += 0.05) assert.ok(coreEdge(square, u, u + 0.05) >= 100 - 1e-9 && coreEdge(long, u, u + 0.05) >= 50 - 1e-9);
  assert.ok(Math.abs(coreEdge(long, -0.1, 0.1) - 50 / Math.cos(0.1)) < 1e-9, 'its long north side, half its depth away');
  assert.ok(Math.abs(coreEdge(long, TAU / 4 - 0.1, TAU / 4 + 0.1) - 150 / Math.cos(0.1)) < 1e-9, 'its short east side, half its width');
  const corner = Math.atan2(150, 50);
  assert.ok(Math.abs(coreEdge(long, corner - 0.01, corner + 0.01) - Math.hypot(150, 50)) < 1e-9, 'its own corner, not a square\'s');
  assert.ok(Math.abs(coreEdge(long, TAU / 2 - corner - 0.01, TAU / 2 - corner + 0.01) - Math.hypot(150, 50)) < 1e-9, 'the south-east one');
  assert.ok(Math.abs(rectEdge(long, TAU / 8) - 50 / Math.cos(TAU / 8)) < 1e-9 && rectEdge(long, TAU / 4) === 150, 'its edge at a bearing');
});

test('ORGANIC the outskirts hug the town: no cell on its square, and a side\'s cells nearer it than the circle round its corners (mutant: the hug)', () => {
  const g = town((P) => { for (let x = 0; x < T; x++) P[64 * T + x] = 1; });
  const { half, centre } = g.layout.core, band1 = g.layout.cells.filter((c) => c.k === 1);
  assert.ok(band1.length > 0);
  for (const c of band1) for (const [e, n] of c.poly) assert.ok(Math.abs(e - centre[0]) >= half[0] - 1e-6 || Math.abs(n - centre[1]) >= half[1] - 1e-6, `${c.id} off the square`);
  assert.ok(band1.some((c) => c.a < half[0] * 1.2 + 12), 'a side\'s cell within a street and a setback of the square');
  assert.ok(Math.min(...band1.map((c) => c.a)) < Math.hypot(half[0], half[1]), 'nearer than the corners\' circle');
});

test('ORGANIC a sector reaches out as squarely as it faces a road: a road\'s the whole depth, one a sixth of a turn off none; no road, about a band (mutants: the lean, the floor on a road)', () => {
  const edges = Array.from({ length: 12 }, (_, j) => [(j * TAU) / 12, ((j + 1) * TAU) / 12]), rng = () => 0.45;
  const reach = new Array(12).fill(0);
  roadReach(reach, edges, [15], 3, rng);   // a road at 15 degrees: sector 0's middle
  assert.equal(reach[0], 3, 'its road\'s sector');
  assert.equal(reach[6], 0, 'the far side');
  assert.ok(reach[1] < reach[0] && reach[1] >= reach[3]);
  const none = new Array(12).fill(0);
  roadReach(none, edges, [], 3, rng);
  assert.ok(none.every((r) => r === Math.round(3 * 0.4)), 'no road: about a band all round');
  const thin = new Array(12).fill(0);
  roadReach(thin, edges, [15], 1, () => 0);
  assert.equal(thin[0], 1, 'a road\'s sector is never left unbuilt, however thin the draw');
});

test('ORGANIC the roads out: a run of path tiles on the circle past the square one road at its middle; none, or every way, no road (mutant: the run\'s middle)', () => {
  const cross = new Uint8Array(T * T);
  for (let i = 0; i < T; i++) { cross[64 * T + i] = 1; cross[i * T + 64] = 1; }
  const ways = roadsOut(cross, [64 * SAMPLE_M, 64 * SAMPLE_M], [100, 100]).sort((a, b) => a - b);
  assert.equal(ways.length, 4);
  for (const [w, want] of ways.map((w, i) => [w, i * 90])) assert.ok(Math.abs(w - want) < 3 || Math.abs(w - want - 360) < 3, `${w} for ${want}`);
  const wide = new Uint8Array(T * T);   // a road five tiles wide leaving due east: its run's middle, not its first tile
  for (let x = 64; x < T; x++) for (let y = 62; y <= 66; y++) wide[y * T + x] = 1;
  const [east] = roadsOut(wide, [64.5 * SAMPLE_M, 64.5 * SAMPLE_M], [100, 100]);
  assert.ok(Math.abs(east - 90) < 2, `${east} for 90`);
  assert.deepEqual(roadsOut(new Uint8Array(T * T), [400, 400], [100, 100]), []);
  assert.deepEqual(roadsOut(new Uint8Array(T * T).fill(1), [400, 400], [100, 100]), []);
  assert.deepEqual(roadsOut(null, [400, 400], [100, 100]), []);
});

test('ORGANIC a road bars a plot, never a cell: a plot its bearing falls in, widened by a margin, wraps the turn (mutant: the wrap)', () => {
  assert.equal(onRoad([1.0], 0.9, 1.1, 0), true);
  assert.equal(onRoad([1.0], 1.2, 1.4, 0.05), false);
  assert.equal(onRoad([1.0], 1.2, 1.4, 0.25), true, 'the margin');
  assert.equal(onRoad([0.05], TAU - 0.1, TAU + 0.1, 0), true, 'across a turn');
  assert.equal(onRoad([TAU - 0.05], -0.1, 0.1, 0), true, 'and back');
});

test('ORGANIC a town grows along its roads: its outskirts line the road north and south out of it on both sides, every house fronting the road over its yard with its door toward it, none on the road or the town\'s own ground; a plot a barrier drops renames none after it (a Hammerfell town; mutants: the side, the facing, the slots, the road kept off)', () => {
  const g = town((P) => { for (let y = 0; y < T; y++) P[y * T + 56] = 1; }, 'Hammerfell', 7002, 2);
  assert.equal(g.layout.layout, 'ribbon', 'a grown town with roads lines them');
  assert.equal(g.input.roads.length, 2, 'the road leaves north and south');
  const { plan } = dressSettlement(g.input, g.layout), roadE = 56.5 * SAMPLE_M, c = g.layout.core.centre, half = g.layout.core.half;
  assert.ok(plan.buildings.length >= 8, `${plan.buildings.length} houses`);
  assert.ok(plan.buildings.some((b) => b.at[0] < roadE - 5) && plan.buildings.some((b) => b.at[0] > roadE + 5), 'on both sides of it');
  assert.ok(plan.buildings.some((b) => b.at[1] > c[1] + half[1]) && plan.buildings.some((b) => b.at[1] < c[1] - half[1]), 'out along it both ways');
  for (const b of plan.buildings) {
    const door = b.entrances[0], toward = Math.sign(roadE - door.at[0]), r = (door.facing * Math.PI) / 180;
    assert.ok(Math.abs(door.at[0] - roadE) < 14 && Math.sin(r) * toward > 0.95, `${b.anchor}: its door ${(door.at[0] - roadE).toFixed(1)} m off the road, facing it`);
    assert.ok(Math.abs(b.at[1] - c[1]) > half[1] || Math.abs(b.at[0] - c[0]) > half[0], `${b.anchor} off the town's own ground`);
  }
  for (const pad of g.layout.pads.filter((d) => !d.legacy)) assert.ok(pad.poly.every(([e]) => Math.abs(e - roadE) > 3.2 + 1), `${pad.id} a verge clear of the road's tile`);
  // a plot a barrier drops renames none after it: each left keeps its number, ground and building
  const lay = (blocked) => {
    const s = groundOf(), paths = new Uint8Array(T * T);
    for (let y = 0; y < T; y++) paths[y * T + 56] = 1;
    const env = { ...sampleEnv(s), blockedAt: blocked, roadAt: growthBlocked({ paths }) };
    return dressSettlement(g.input, layoutSettlement(g.input, env)).plan;
  };
  const victim = g.layout.cells.find((x) => x.id === 'r0e1') ?? g.layout.cells.find((x) => !x.core);
  const [ve, vn] = victim.poly.reduce(([e, n], [pe, pn]) => [e + pe / victim.poly.length, n + pn / victim.poly.length], [0, 0]);
  const whole = lay(() => false), less = lay((e, n) => Math.hypot(e - ve, n - vn) < 4.5);
  assert.ok(whole.plots.some((x) => x.pad === victim.id) && !less.plots.some((x) => x.pad === victim.id), `${victim.id} dropped`);
  const was = new Map(whole.plots.map((x) => [x.id, x])), at = new Map(whole.buildings.map((x) => [x.anchor, x]));
  const kept = less.plots.filter((x) => was.has(x.id));
  assert.ok(kept.length >= whole.plots.length - 1 && less.plots.length - kept.length <= 1, 'the rest kept, one at most laid on past them');
  for (const x of kept) assert.deepEqual(x.poly, was.get(x.id)?.poly, `${x.id} where it was`);
  for (const b of less.buildings.filter((x) => at.has(x.anchor))) assert.deepEqual([b.key, b.footprint], [at.get(b.anchor)?.key, at.get(b.anchor)?.footprint], `${b.anchor} as it was`);
  const inner = lay((e, n) => Math.hypot(e - ve, n - vn) < 2.2);
  assert.ok(!inner.plots.some((x) => x.pad === victim.id), 'a bar inside it alone, off its rim, drops it too (mutant: the inside unread)');
  const nick = victim.poly[2], nicked = lay((e, n) => Math.hypot(e - nick[0], n - nick[1]) < 0.6);
  assert.ok(!nicked.plots.some((x) => x.pad === victim.id), 'a bar under its rim alone drops it too (mutant: the rim unread)');
});

test('ORGANIC a grown town keeps its road\'s own grade: on a hillside across its road the carve moves no road sample off every pad, and each plot meets its road, its gate a step off it; a pad lifted off its road is no way in (mutants: the road kept, the pad at its road, the gate\'s ground unread)', () => {
  const s = new Float32Array(D * D), rect = { xMin: 56, xMax: 72, yMin: 56, yMax: 72 }, paths = new Uint8Array(T * T);
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) s[x * D + y] = (60 + 0.12 * x * SAMPLE_M) / M;
  for (let x = rect.xMin; x <= rect.xMax; x++) for (let y = rect.yMin; y <= rect.yMax; y++) s[x * D + y] = s[64 * D + 64];
  for (let y = 0; y < T; y++) paths[y * T + 60] = 1;
  const before = Float32Array.from(s), job = townGrowthJob({ mapTableData: { mapId: 7412, locationType: 2 }, name: 'Hillside' }, 'IliacBay', 17);
  const g = standTownGrowth(200, 200, s, job, rect, { paths }), { plan, report } = dressSettlement(g.input, g.layout);
  assert.deepEqual(report.problems, [], 'the contract kept');
  const pads = g.layout.pads.filter((pad) => !pad.legacy), { centre, half } = g.layout.core;
  assert.ok(pads.length >= 8 && plan.buildings.length >= 3, `${pads.length} plots, ${plan.buildings.length} houses`);
  let roadSamples = 0;
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) {
    const at = [x * SAMPLE_M, y * SAMPLE_M], road = [[0, 0], [-1, 0], [0, -1], [-1, -1]].some(([dx, dy]) => x + dx >= 0 && y + dy >= 0 && x + dx < T && y + dy < T && paths[(y + dy) * T + x + dx]);
    if (!road || (Math.abs(at[0] - centre[0]) <= half[0] && Math.abs(at[1] - centre[1]) <= half[1]) || pads.some((pad) => inOrOn(at, pad.poly))) continue;
    roadSamples++;
    assert.equal(s[x * D + y], before[x * D + y], `the road's sample ${x}, ${y} as it was`);
  }
  assert.ok(roadSamples > 20, `${roadSamples} road samples beside the plots`);
  // the ground as it is drawn: each quad's two triangles, its diagonal (x, y)-(x + 1, y + 1)
  const sample = (x, y) => s[x * D + y] * M;
  const surface = ([e, n]) => {
    const cx = e / SAMPLE_M, cy = n / SAMPLE_M, x0 = Math.floor(cx), y0 = Math.floor(cy), fx = cx - x0, fy = cy - y0;
    return fy >= fx ? sample(x0, y0) + fy * (sample(x0, y0 + 1) - sample(x0, y0)) + fx * (sample(x0 + 1, y0 + 1) - sample(x0, y0 + 1)) : sample(x0, y0) + fx * (sample(x0 + 1, y0) - sample(x0, y0)) + fy * (sample(x0 + 1, y0 + 1) - sample(x0 + 1, y0));
  };
  const padOf = new Map(plan.pads.map((pad) => [pad.id, pad]));
  for (const cell of g.layout.cells.filter((c) => c.frame)) {
    const { at, out, edge } = cell.frame, top = g.layout.datum + /** @type {any} */ (padOf.get(cell.id)).y, step = surface([at[0] + out[0] * (edge - 0.6), at[1] + out[1] * (edge - 0.6)]) - top;
    assert.ok(Math.abs(step) <= STEP_MAX + PAD_CLEAR, `${cell.id}: the ground before its gate ${step.toFixed(2)} m off its pad`);
  }
  const lifted = structuredClone(plan), house = lifted.buildings[0];
  /** @type {any} */ (lifted.pads.find((pad) => pad.id === house.pad)).y += 1;
  const codes = validateSettlement(lifted).map((problem) => problem.code);
  assert.ok(codes.includes('gate') && codes.includes('unreachable'), `a pad a metre over its road: ${codes}`);
  // a lane climbing east off the road north of the town: no plot beside it stands under it, a cell out (mutant: the roads beside)
  const hill = new Float32Array(D * D), lane = Uint8Array.from(paths);
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) hill[x * D + y] = (60 + 0.12 * x * SAMPLE_M) / M;
  for (let x = rect.xMin; x <= rect.xMax; x++) for (let y = rect.yMin; y <= rect.yMax; y++) hill[x * D + y] = hill[64 * D + 64];
  for (let x = 61; x < T; x++) lane[84 * T + x] = 1;
  const natural = sampleEnv(Float32Array.from(hill)), road = growthBlocked({ paths: lane }), branched = standTownGrowth(200, 200, hill, job, rect, { paths: lane });
  let beside = 0;
  for (const pad of branched.layout.pads.filter((one) => !one.legacy)) {
    const top = branched.layout.datum + pad.y;
    for (const [i, from] of pad.poly.entries()) {
      const to = pad.poly[(i + 1) % pad.poly.length];
      for (let t = 0; t <= 1; t += 0.1) for (let dx = -5; dx <= 5; dx += 1) for (let dy = -5; dy <= 5; dy += 1) {
        const e = from[0] + (to[0] - from[0]) * t + dx, n = from[1] + (to[1] - from[1]) * t + dy;
        if (!road(e, n) || inOrOn([e, n], pad.poly) || Math.hypot(dx, dy) > 5) continue;
        beside++;
        assert.ok(natural.heightAt(e, n) <= top + 0.05, `${pad.id}: a road ${(natural.heightAt(e, n) - top).toFixed(2)} m over its yard`);
      }
    }
  }
  assert.ok(beside > 100 && branched.layout.pads.length > 8, `${beside} road points beside ${branched.layout.pads.length} pads`);
});

test('ORGANIC a road read at its own width: one running along the town\'s edge before it leaves is read square to its line, so its first plots front it across the verge, not back by the run along the edge; no half past a tile and a half, and each plot laid by the half at its gate, so no gate stands back from its road (mutants: the half read along the walk, the cap, the chord\'s wider end)', () => {
  const s = new Float32Array(D * D).fill(80 / M), rect = { xMin: 56, xMax: 72, yMin: 56, yMax: 72 }, paths = new Uint8Array(T * T);
  for (let y = 73; y < T; y++) paths[y * T + 66] = 1;   // north out of the town's north-east
  for (let x = 62; x <= 66; x++) paths[73 * T + x] = 1;   // and along its north edge a tile past its rect, first
  const g = standTownGrowth(300, 200, s, townGrowthJob({ mapTableData: { mapId: 4111, locationType: 2 }, name: 'Edgeway' }, 'IliacBay', 17), rect, { paths });
  const frames = g.layout.cells.filter((c) => c.frame), roadEast = 66.5 * SAMPLE_M;
  assert.ok(frames.length >= 4, `${frames.length} plots`);
  for (const c of frames) {
    const front = Math.min(...c.poly.map(([e]) => Math.abs(e - roadEast))) - SAMPLE_M / 2;
    assert.ok(front <= 2 && c.frame.edge <= RIBBON.halfMost + RIBBON.verge + 1e-9, `${c.id}: its front ${front.toFixed(2)} m off its road's tiles, ${c.frame.edge} m from its line`);
  }
  // a run as wide as the scan, the road's halves never past a tile
  const wide = new Uint8Array(T * T);
  for (let y = 73; y < T; y++) for (let x = 60; x <= 68; x++) wide[y * T + x] = 1;
  const line = traceRoad({ roadAt: growthBlocked({ paths: wide }) }, [64 * SAMPLE_M, 64 * SAMPLE_M], [8 * SAMPLE_M + 6, 8 * SAMPLE_M + 6], 0);
  assert.ok(line.halves.length > 10 && line.halves.every((half) => half <= RIBBON.halfMost), `halves ${Math.max(...line.halves)}`);
  // a road that widens for a few tiles: each plot beside it fronts it at its gate, a wider stretch at one end in its yard
  const widens = new Uint8Array(T * T);
  for (let y = 0; y < T; y++) widens[y * T + 60] = 1;
  for (const y of [84, 85, 98, 99, 112, 113]) widens[y * T + 59] = widens[y * T + 61] = 1;
  const grown = standTownGrowth(300, 200, new Float32Array(D * D).fill(80 / M), townGrowthJob({ mapTableData: { mapId: 4112, locationType: 0 }, name: 'Widening' }, 'IliacBay', 17), rect, { paths: widens });
  const onRoad = growthBlocked({ paths: widens });
  let read = 0;
  for (const c of grown.layout.cells.filter((cell) => cell.frame && cell.frame.side > 0 && cell.poly.some(([, n]) => n > 73 * SAMPLE_M))) {
    const { at, out, edge } = c.frame;
    let gap = 0;
    while (gap < 8 && !onRoad(at[0] + out[0] * (edge - gap), at[1] + out[1] * (edge - gap))) gap += 0.1;
    read++;
    assert.ok(gap <= RIBBON.verge + 2, `${c.id}: its gate ${gap.toFixed(1)} m off its road`);
  }
  assert.ok(read >= 4, `${read} plots read`);
});

test('ORGANIC a house is its own plot\'s: a plot a camp drops changes no other house\'s type, storeys or quality; the first plot by the core and one on a corner where another road meets stand a larger house, a storey taller (mutants: the town\'s slots, the core\'s plot, the corner)', () => {
  const rect = { xMin: 56, xMax: 72, yMin: 56, yMax: 72 }, paths = new Uint8Array(T * T);
  for (let i = 0; i < T; i++) { paths[64 * T + i] = 1; paths[i * T + 64] = 1; paths[80 * T + i] = 1; }
  for (let x = rect.xMin; x < rect.xMax; x++) for (let y = rect.yMin; y < rect.yMax; y++) paths[y * T + x] = 0;
  const grow = (id, camps = []) => {
    const job = townGrowthJob({ mapTableData: { mapId: 9000 + id * 7919, locationType: 1 }, name: 'Ownplot' }, 'IliacBay', 17), g = standTownGrowth(300, 200, new Float32Array(D * D).fill(80 / M), job, rect, { paths, camps });
    return { g, plan: dressSettlement(g.input, g.layout).plan };
  };
  let dropped = 0, firsts = 0, corners = 0;
  for (let id = 1; id <= 12; id++) {
    const whole = grow(id), cells = whole.g.layout.cells.filter((c) => c.frame), deepest = Math.max(...cells.map((c) => c.k)), far = cells.filter((c) => c.k === deepest);
    for (const b of whole.plan.buildings) {
      const cell = cells.find((c) => c.id === b.pad), style = SETTLEMENT_STYLES.IliacBay;
      if (b.type !== BUILDING_TYPES.House1 && b.type !== BUILDING_TYPES.House2) continue;   // a service's plot
      if (cell.k === 1 || cell.frame.corner) {
        if (cell.k === 1) firsts++; else corners++;
        assert.equal(b.type, BUILDING_TYPES.House2, `${b.anchor} by the core or on a corner`);
        assert.ok(b.storeys >= style.storeys[0] + 1, `${b.anchor} a storey taller`);
      }
    }
    if (far.length !== 1) continue;   // a plot alone the farthest, so dropping it moves the town's deepest
    const xs = far[0].poly.map((p) => p[0] / SAMPLE_M), ys = far[0].poly.map((p) => p[1] / SAMPLE_M);
    const less = grow(id, [{ xMin: Math.floor(Math.min(...xs)), xMax: Math.ceil(Math.max(...xs)), yMin: Math.floor(Math.min(...ys)), yMax: Math.ceil(Math.max(...ys)) }]);
    if (less.g.layout.cells.some((c) => c.id === far[0].id)) continue;
    dropped++;
    const before = new Map(whole.plan.buildings.map((b) => [b.anchor, b]));
    for (const b of less.plan.buildings.filter((x) => before.has(x.anchor))) {
      const was = /** @type {any} */ (before.get(b.anchor));
      assert.deepEqual([b.type, b.storeys, b.quality], [was.type, was.storeys, was.quality], `${b.anchor} as it was`);
    }
  }
  assert.ok(dropped >= 2 && firsts >= 10 && corners >= 1, `${dropped} towns with a plot dropped, ${firsts} first plots, ${corners} corners`);
});

test('ORGANIC a yard is one terrace: on ground falling a fifth across its road, no corner of a plot stands further off its pad than its style\'s terrace step, and the gentler plots still stand (mutant: the cut\'s limit)', () => {
  const s = new Float32Array(D * D), rect = { xMin: 56, xMax: 72, yMin: 56, yMax: 72 }, paths = new Uint8Array(T * T);
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) s[x * D + y] = (60 + 0.2 * x * SAMPLE_M) / M;
  for (let x = rect.xMin; x <= rect.xMax; x++) for (let y = rect.yMin; y <= rect.yMax; y++) s[x * D + y] = s[64 * D + 64];
  for (let y = 0; y < T; y++) paths[y * T + 60] = 1;
  const natural = sampleEnv(Float32Array.from(s)), job = townGrowthJob({ mapTableData: { mapId: 7413, locationType: 2 }, name: 'Steepside' }, 'IliacBay', 17);
  const g = standTownGrowth(200, 200, s, job, rect, { paths }), terrace = 3;
  const plots = g.layout.pads.filter((pad) => !pad.legacy);
  assert.ok(plots.length >= 4, `${plots.length} plots stand`);
  for (const pad of plots) for (const [e, n] of pad.poly) assert.ok(Math.abs(natural.heightAt(e, n) - (g.layout.datum + pad.y)) <= terrace + 1e-6, `${pad.id}: a corner ${(natural.heightAt(e, n) - g.layout.datum - pad.y).toFixed(2)} m off its pad`);
});

test('ORGANIC a plot is sized from its house: in every theatre\'s style a grown town stands houses on most plots it does not leave open, Valenwood\'s and Black Marsh\'s narrow ones and Skyrim\'s shallow ones too, and a yard tree behind about half of them (mutants: the frontage, the depth, the tree\'s room, a tree on a garden)', () => {
  const rect = { xMin: 56, xMax: 72, yMin: 56, yMax: 72 }, paths = new Uint8Array(T * T);
  for (let i = 0; i < T; i++) { paths[64 * T + i] = 1; paths[i * T + 64] = 1; }
  for (let x = rect.xMin; x < rect.xMax; x++) for (let y = rect.yMin; y < rect.yMax; y++) paths[y * T + x] = 0;
  for (const style of ['IliacBay', 'HighRock', 'Hammerfell', 'Skyrim', 'Morrowind', 'Sumurset', 'Valenwood', 'Elsweyr', 'BlackMarsh', 'Imperial']) {
    let plots = 0, houses = 0, trees = 0;
    for (let id = 1; id <= 6; id++) {
      const job = townGrowthJob({ mapTableData: { mapId: 9000 + id * 7919, locationType: id % 3 }, name: 'Sized' }, style, 1);
      const g = standTownGrowth(1500, 600, new Float32Array(D * D).fill(80 / M), job, rect, { paths }), { plan } = dressSettlement(g.input, g.layout);
      const housed = new Set(plan.buildings.map((b) => b.pad)), treed = plan.features.filter((f) => f.kind === 'tree');
      assert.ok(treed.every((f) => housed.has(f.pad)), `${style}: a yard tree stands behind a house`);
      plots += plan.plots.length;
      houses += plan.buildings.length;
      trees += treed.length;
    }
    assert.ok(houses / plots > 0.5, `${style}: ${houses} houses on ${plots} plots`);
    assert.ok(trees / houses > 0.4 && trees / houses < 0.7, `${style}: ${trees} trees behind ${houses} houses`);
  }
});

test('ORGANIC a house never stands across a second road: a track leaving the town by its road, at a bearing merged with the road\'s, crosses no house, while its own road\'s tile steps in a front yard bar no plot and its house stands back past them, no wall on a road tile (mutants: the pad\'s face unread, the front yard unspared, the house set back past its road, a road under the house)', () => {
  const s = new Float32Array(D * D).fill(60 / M), rect = { xMin: 48, xMax: 80, yMin: 48, yMax: 80 }, paths = new Uint8Array(T * T);
  for (let y = 0; y < T; y++) paths[y * T + 56] = 1;
  for (let t = 0; t < 200; t += 0.25) { const x = Math.floor(56 + Math.sin(0.61) * t), y = Math.floor(81 + Math.cos(0.61) * t); if (x < T && y < T) paths[y * T + x] = 1; }
  const g = standTownGrowth(200, 200, s, townGrowthJob({ mapTableData: { mapId: 7351, locationType: 2 }, name: 'Oakmere' }, 'IliacBay', 17), rect, { paths });
  const { plan } = dressSettlement(g.input, g.layout);
  assert.ok(plan.buildings.length >= 15, `${plan.buildings.length} houses`);
  for (const b of plan.buildings) {   // its area over a road's tiles: none, its own road's tile steps in its front yard too
    const [p0, p1, p2, p3] = b.footprint, n = 40, area = Math.hypot(p1[0] - p0[0], p1[1] - p0[1]) * Math.hypot(p3[0] - p0[0], p3[1] - p0[1]);
    let over = 0;
    for (let u = 0; u < n; u++) for (let v = 0; v < n; v++) {
      const a = (u + 0.5) / n, w = (v + 0.5) / n, e = p0[0] + (p1[0] - p0[0]) * a + (p3[0] + (p2[0] - p3[0]) * a - p0[0] - (p1[0] - p0[0]) * a) * w;
      const north = p0[1] + (p1[1] - p0[1]) * a + (p3[1] + (p2[1] - p3[1]) * a - p0[1] - (p1[1] - p0[1]) * a) * w;
      if (paths[Math.floor(north / SAMPLE_M) * T + Math.floor(e / SAMPLE_M)]) over += area / n / n;
    }
    assert.equal(over, 0, `${b.anchor}: ${over.toFixed(2)} m2 over a road`);
  }
  assert.ok(g.layout.cells.some((c) => c.id === 'r1e8'), 'a plot its own road\'s tile step reaches into the front yard of stands');
  const onTile = ([e, n]) => !!paths[Math.floor(n / SAMPLE_M) * T + Math.floor(e / SAMPLE_M)];
  assert.ok(g.layout.cells.filter((c) => c.frame && (onTile(c.poly[0]) || onTile(c.poly[1]))).length >= 2, 'and one whose tile step reaches a front corner');
});

test('ORGANIC a plot stands over no second road past its front yard: a track off its road north of the town, straight or slanting, through plots between their middles and back corners, bars them (mutant: the face unread)', () => {
  const rect = { xMin: 48, xMax: 80, yMin: 48, yMax: 80 };
  let read = 0;
  for (const [track, slant] of [[59, 0], [58, 0.35], [59, 0.1]]) {
    const paths = new Uint8Array(T * T);
    for (let y = 0; y < T; y++) { paths[y * T + 56] = 1; const x = Math.floor(track + (y - 81) * slant); if (y > 81 && x < T) paths[y * T + x] = 1; }
    const g = standTownGrowth(200, 200, new Float32Array(D * D).fill(60 / M), townGrowthJob({ mapTableData: { mapId: 7352 + track, locationType: 2 }, name: 'Twinlane' }, 'IliacBay', 17), rect, { paths });
    for (const c of (g?.layout.cells ?? []).filter((cell) => cell.frame)) {
      const { at, way, out, edge, front, depth } = c.frame;
      for (let into = RIBBON.frontYard + 0.25; into <= depth; into += 0.5) for (let along = -front / 2 + 0.5; along <= front / 2 - 0.5; along += 0.5) {
        read++;
        const e = at[0] + way[0] * along + out[0] * (edge + into), n = at[1] + way[1] * along + out[1] * (edge + into);
        assert.ok(!paths[Math.floor(n / SAMPLE_M) * T + Math.floor(e / SAMPLE_M)], `track ${track}/${slant}: ${c.id} over a road ${into.toFixed(1)} m in`);
      }
    }
  }
  assert.ok(read > 2000, `${read} points read`);
});

test('ORGANIC a house stands on no tile of a slanting road: its tile steps past the front yard, between the face\'s rows, bar the plot (mutants: the front yard read short, the road past it unbarred)', () => {
  const rect = { xMin: 56, xMax: 72, yMin: 56, yMax: 72 }, paths = new Uint8Array(T * T), slant = (40 * Math.PI) / 180;
  for (let y = 0; y < T; y++) for (let x = 0; x < T; x++) if (Math.abs((x + 0.5 - 64) * Math.cos(slant) - (y + 0.5 - 64) * Math.sin(slant)) <= 0.75) paths[y * T + x] = 1;
  const g = standTownGrowth(300, 200, new Float32Array(D * D).fill(80 / M), townGrowthJob({ mapTableData: { mapId: 4630, locationType: 0 }, name: 'Slantway' }, 'IliacBay', 17), rect, { paths });
  const { plan } = dressSettlement(g.input, g.layout);
  assert.ok(plan.buildings.length >= 10, `${plan.buildings.length} houses`);
  for (const b of plan.buildings) {
    const [p0, p1, p2, p3] = b.footprint, n = 40;
    for (let u = 0; u < n; u++) for (let v = 0; v < n; v++) {
      const s = (u + 0.5) / n, w = (v + 0.5) / n, e = p0[0] + (p1[0] - p0[0]) * s + (p3[0] + (p2[0] - p3[0]) * s - p0[0] - (p1[0] - p0[0]) * s) * w;
      const north = p0[1] + (p1[1] - p0[1]) * s + (p3[1] + (p2[1] - p3[1]) * s - p0[1] - (p1[1] - p0[1]) * s) * w;
      assert.ok(!paths[Math.floor(north / SAMPLE_M) * T + Math.floor(e / SAMPLE_M)], `${b.anchor} over a road tile`);
    }
  }
  // and no road past a plot's front yard across its house's width: such a plot is not laid
  for (const c of g.layout.cells.filter((cell) => cell.frame)) {
    const { at, way, out, edge, front } = c.frame, span = front / 2 - 1.5;
    for (let into = RIBBON.frontYard + 0.1; into <= RIBBON.frontYard + 1.5; into += 0.1) for (let along = -span; along <= span; along += 0.25) {
      const e = at[0] + way[0] * along + out[0] * (edge + into), n = at[1] + way[1] * along + out[1] * (edge + into);
      assert.ok(!paths[Math.floor(n / SAMPLE_M) * T + Math.floor(e / SAMPLE_M)], `${c.id}: a road ${into.toFixed(1)} m into it`);
    }
  }
});

test('ORGANIC a way laid on into the town is no road out: the roads read off the roads as painted, the houses lining them and keeping off the way (mutants: the roads out off the ways, the line off the ways)', () => {
  const s = new Float32Array(D * D).fill(60 / M), rect = { xMin: 48, xMax: 80, yMin: 48, yMax: 80 }, led = new Uint8Array(T * T);
  for (let y = 0; y < T; y++) led[y * T + 56] = led[y * T + 57] = 1;
  const paths = Uint8Array.from(led);   // and a way from the north arm round the town's corner, over the circle the roads are read on
  for (let x = 58; x <= 82; x++) paths[81 * T + x] = paths[82 * T + x] = 1;
  for (let y = 64; y <= 82; y++) paths[y * T + 81] = paths[y * T + 82] = 1;
  const job = townGrowthJob({ mapTableData: { mapId: 7400, locationType: 2 }, name: 'Oakmere' }, 'IliacBay', 17);
  const g = standTownGrowth(200, 200, s, job, rect, { paths, led }), painted = standTownGrowth(200, 200, new Float32Array(D * D).fill(60 / M), job, rect, { paths: led });
  assert.deepEqual(g.input.roads, painted.input.roads, 'the roads out as painted');
  const tile = ([e, n]) => Math.floor(n / SAMPLE_M) * T + Math.floor(e / SAMPLE_M), frames = g.layout.cells.filter((c) => c.frame);
  assert.ok(frames.length >= 10 && frames.every((c) => [-1, 0, 1].some((d) => led[tile(c.frame.at) + d])), 'every house lines the road, not the way');
  for (const pad of g.layout.pads.filter((d) => !d.legacy)) assert.ok(pad.poly.every((p) => !paths[tile(p)]), `${pad.id} off the way`);
});

test('ORGANIC a town no road leaves keeps a thin belt: its sectors reach one band or two of three, never all; a road crossing the belt past the circle the roads are read on bars the plots across it (mutants: the reach unset, the plot on the road)', () => {
  const bare = town(() => {});
  assert.equal(bare.layout.layout, 'ring', 'no road out: the ring belt');
  const reach = bare.layout.reachOf;
  assert.ok(Math.max(...reach) <= 2 && reach.reduce((a, b) => a + b, 0) / reach.length < 1.6, `thin: ${reach.join(',')}`);
  const half = 3 * 8, x = 64 + half + 4, road = (P) => { for (let y = 64 - half - 2; y <= 64 + half + 2; y++) P[y * T + x] = 1; };
  const crossed = town(road), paths = new Uint8Array(T * T);
  road(paths);
  assert.equal(crossed.layout.layout, 'ring', 'a road past the circle is no road out');
  const { plan } = dressSettlement(crossed.input, crossed.layout);
  for (const plot of plan.plots) {
    const [e, n] = plot.poly.reduce(([a, b], [pe, pn]) => [a + pe / plot.poly.length, b + pn / plot.poly.length], [0, 0]);
    assert.ok(!paths[Math.floor(n / SAMPLE_M) * T + Math.floor(e / SAMPLE_M)], `${plot.id} off the road crossing the belt`);
  }
});

test('ORGANIC the details: with no road to line, ends ragged but never bare where roads lead; a core\'s sectors at most 24, a ring\'s 16; a road\'s bearings within a turn; a ribbon a district a road, the contract kept and no street of its own (mutants: the ragged end, the cap, the wrap, the district per road)', () => {
  const flat = new Float32Array(D * D).fill(60 / M), rect = { xMin: 48, xMax: 80, yMin: 48, yMax: 80 };
  let full = 0, all = 0;
  for (let id = 6000; id < 6010; id++) {
    const job = townGrowthJob({ mapTableData: { mapId: id, locationType: 2 }, name: 'R' }, 'IliacBay', 17);
    const L = layoutSettlement(growthInput(job, 200, 200, rect, 60, Array.from({ length: 24 }, (_, i) => i * 15)), sampleEnv(flat));
    for (const r of L.reachOf) { all++; if (r === L.bands) full++; assert.ok(r >= 1, 'a road\'s sector keeps a band'); }
  }
  assert.ok(full / all > 0.3 && full / all < 0.8, `${full} of ${all} road sectors their whole depth: ragged, not stubby`);
  const job = townGrowthJob({ mapTableData: { mapId: 6001, locationType: 2 }, name: 'R' }, 'IliacBay', 17);
  assert.equal(layoutSettlement({ ...growthInput(job, 200, 200, rect, 60), params: { sectors: 40, bands: 3 } }, sampleEnv(flat)).sectors, 24);
  assert.equal(layoutSettlement({ place: 9, origin: { px: 200, py: 200, east: 0, north: 0 }, seed: 1, archetype: 'fort', style: 'HighRock', site: { east: 400, north: 400, radius: 90 }, params: { sectors: 40 } }, sampleEnv(flat)).sectors, 16);
  const g = town((P) => { for (let y = 0; y < T; y++) P[y * T + 56] = 1; }, 'Hammerfell', 7002, 2);
  for (const c of g.layout.cells) for (const u of c.road ?? []) assert.ok(u >= 0 && u < TAU, `${c.id}'s road at ${u}`);
  const dressed = dressSettlement(g.input, g.layout), { plan } = dressed;
  assert.deepEqual(dressed.report.problems, [], 'the contract kept');
  assert.deepEqual(plan.districts.map((d) => d.id).sort(), ['d0', 'd1'], 'a district for each road');
  assert.equal(plan.streets.length, 0, 'no street of its own: the road is its street');
});

test('ORGANIC the road circle and the bare town: a spur ending inside a street past the corners is no road out; a town whose land is all barred grows none (mutants: the circle\'s radius, the empty town)', () => {
  const half = 60, c = [64 * SAMPLE_M, 64 * SAMPLE_M];
  const spur = (to, [east, north] = [Math.SQRT1_2, Math.SQRT1_2]) => { const P = new Uint8Array(T * T); for (let r = 0; r <= to; r += 1) P[Math.floor((c[1] + r * north) / SAMPLE_M) * T + Math.floor((c[0] + r * east) / SAMPLE_M)] = 1; return P; };
  assert.deepEqual(roadsOut(spur(half * Math.SQRT2 + 4), c, [half, half]), [], 'a spur short of the circle');
  assert.equal(roadsOut(spur(half * Math.SQRT2 + 30), c, [half, half]).length, 1, 'one past it');
  // a town wider than deep: a street past its long side, not a circle round its far corners
  assert.deepEqual(roadsOut(spur(40 + 4, [0, 1]), c, [150, 40]), [], 'a spur short of its north side\'s street');
  assert.equal(roadsOut(spur(40 + 30, [0, 1]), c, [150, 40]).length, 1, 'one past it, though inside the circle round its corners');
  const s = new Float32Array(D * D).fill(60 / M), rect = { xMin: 56, xMax: 72, yMin: 56, yMax: 72 };
  const job = townGrowthJob({ mapTableData: { mapId: 7003, locationType: 2 }, name: 'Sunk' }, 'IliacBay', 17);
  assert.equal(standTownGrowth(200, 200, s, job, rect, { tilemap: new Uint8Array(T * T) }), null, 'all water: no outskirts');
});

test('ORGANIC a house stands a margin off its road: no wall within a metre and a half of a road tile, at a crossroads of a High Rock town (mutant: the margin)', () => {
  const g = town((P) => { for (let i = 0; i < T; i++) { P[i * T + 70] = 1; P[52 * T + i] = 1; } }, 'HighRock', 7006, 3);
  const tiles = [];
  for (let i = 0; i < T; i++) tiles.push([70, i], [i, 52]);
  const gap = ([e, n]) => Math.min(...tiles.map(([x, y]) => Math.hypot(Math.max(x * SAMPLE_M - e, 0, e - (x + 1) * SAMPLE_M), Math.max(y * SAMPLE_M - n, 0, n - (y + 1) * SAMPLE_M))));
  const { plan } = dressSettlement(g.input, g.layout);
  assert.ok(plan.buildings.length > 10);
  const clear = Math.min(...plan.buildings.flatMap((b) => b.footprint.map(gap)));
  assert.ok(clear > 1.5, `every wall a margin off the road: ${clear} m`);
});

test('ORGANIC a town wider than deep grows round its own rectangle: its core its rect and a street, every link from it a metre inside its town\'s level ground, the carve keeping that rectangle and no more (mutants: the core\'s sides, the link\'s start, the keep)', () => {
  const s = new Float32Array(D * D), rect = { xMin: 40, xMax: 88, yMin: 56, yMax: 72 };
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) s[x * D + y] = (60 + 0.1 * y * SAMPLE_M) / M;
  const mid = s[64 * D + 64];
  for (let x = rect.xMin; x <= rect.xMax; x++) for (let y = rect.yMin; y <= rect.yMax; y++) s[x * D + y] = mid;
  const job = townGrowthJob({ mapTableData: { mapId: 5011, locationType: 1 }, name: 'Longton' }, 'IliacBay', 17), before = Float32Array.from(s);
  const g = standTownGrowth(200, 200, s, job, rect, {});
  const { half, centre } = g.layout.core, street = g.input.core.clear;
  assert.deepEqual(half, [24 * SAMPLE_M + street, 8 * SAMPLE_M + street], 'its own sides, not a square on the longer');
  const [w, so, e, n] = [rect.xMin * SAMPLE_M, rect.yMin * SAMPLE_M, rect.xMax * SAMPLE_M, rect.yMax * SAMPLE_M];
  const out = dressSettlement(g.input, g.layout).plan.links.filter((l) => l.from === 'plaza');
  assert.ok(out.length > 8);
  for (const l of out) {
    const inside = Math.min(l.a[0] - w, e - l.a[0], l.a[1] - so, n - l.a[1]);
    assert.ok(Math.abs(inside - 1) < 0.02, `${l.id} from a metre inside the town: ${inside}`);
  }
  // north of the town past its street the land is carved for the outskirts; within the rectangle never
  const sample = (x, y) => [s[x * D + y], before[x * D + y]];
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) {
    const [ex, ny] = [x * SAMPLE_M, y * SAMPLE_M];
    if (Math.abs(ex - centre[0]) <= half[0] && Math.abs(ny - centre[1]) <= half[1]) assert.equal(...sample(x, y), `kept at ${x}, ${y}`);
  }
  assert.ok(g.layout.cells.some((c) => c.k === 1 && c.poly.some(([, cn]) => cn > centre[1] + half[1] && cn < centre[1] + half[1] + 20)), 'a first band hard by its long side');
  let carved = 0;
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) if (Math.abs(x * SAMPLE_M - centre[0]) < half[0] && Math.abs(y * SAMPLE_M - centre[1]) > half[1] && s[x * D + y] !== before[x * D + y]) carved++;
  assert.ok(carved > 20, 'the carve reaches in past its long side, where a square would keep it');
});

test('ORGANIC grown towns keep the contract: square, long and deep towns, no road, one, a crossroads, on level and sloping ground, in four styles (mutant: any break the host would stand unchecked)', () => {
  const rects = [[64, 64, 8, 8], [64, 64, 24, 8], [60, 66, 8, 20], [64, 60, 16, 16]];
  const roads = [() => {}, (P) => { for (let y = 0; y < T; y++) P[y * T + 58] = 1; }, (P) => { for (let i = 0; i < T; i++) { P[64 * T + i] = 1; P[i * T + 64] = 1; } }];
  let stood = 0;
  for (const [ri, [cx, cy, hx, hy]] of rects.entries()) for (const [ki, road] of roads.entries()) {
    const style = ['IliacBay', 'Hammerfell', 'Skyrim', 'BlackMarsh'][(ri + ki) % 4], slope = (ri + ki) % 2 ? 0.08 : 0;
    const s = new Float32Array(D * D), rect = { xMin: cx - hx, xMax: cx + hx, yMin: cy - hy, yMax: cy + hy };
    for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) s[x * D + y] = (60 + slope * x * SAMPLE_M + 2 * Math.sin(y / 9)) / M;
    for (let x = rect.xMin; x <= rect.xMax; x++) for (let y = rect.yMin; y <= rect.yMax; y++) s[x * D + y] = s[cx * D + cy];
    const paths = new Uint8Array(T * T);
    road(paths);
    const job = townGrowthJob({ mapTableData: { mapId: 7100 + ri * 3 + ki, locationType: ri % 3 }, name: 'Corpus' }, style, style === 'IliacBay' ? 17 : 63);
    const g = standTownGrowth(200, 200, s, job, rect, { paths });
    if (!g) continue;
    stood++;
    const { plan } = dressSettlement(g.input, g.layout);
    assert.deepEqual(validateSettlement(plan), [], `${style} ${hx}x${hy} road ${ki}`);
  }
  assert.ok(stood >= 10, `${stood} stood`);
});

test('ORGANIC a yard tree keeps off a road through its cell, its lane and every way between pads, at any sectors the editor allows (mutants: the road, the lane, the ways)', () => {
  // a straight road through a two-block village at every bearing a twelfth of a turn apart
  const rect = { xMin: 48, xMax: 80, yMin: 48, yMax: 80 }, flat = new Float32Array(D * D);
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) flat[x * D + y] = (60 + 6 * Math.sin(y / 9)) / M;
  for (let x = rect.xMin; x <= rect.xMax; x++) for (let y = rect.yMin; y <= rect.yMax; y++) flat[x * D + y] = flat[64 * D + 64];
  const job = townGrowthJob({ mapTableData: { mapId: 5003, locationType: 2 }, name: 'Testford' }, 'IliacBay', 17);
  let crossed = 0;
  for (let deg = 0; deg < 180; deg += 30) {
    const paths = new Uint8Array(T * T), a = (deg * Math.PI) / 180;
    for (let t = -200; t <= 200; t += 0.25) { const x = Math.floor(64 + t * Math.sin(a)), y = Math.floor(64 + t * Math.cos(a)); if (x >= 0 && y >= 0 && x < T && y < T) paths[y * T + x] = 1; }
    const g = standTownGrowth(200, 200, Float32Array.from(flat), job, rect, { paths }), road = growthBlocked({ paths });
    crossed += g.layout.cells.filter((c) => c.road?.length).length;
    for (const t of dressSettlement(g.input, g.layout).plan.features.filter((f) => f.kind === 'tree')) assert.ok(!road(t.at[0], t.at[1]), `${deg}: ${t.id} off the road`);
  }
  assert.ok(crossed > 10, 'roads through its cells');
  for (const sectors of [12, 16]) {
    const input = { place: 9, origin: { px: 1000, py: 200, east: 0, north: 0 }, seed: 1, archetype: 'oasis', style: 'IliacBay', site: { east: 400, north: 400, radius: 90 }, params: { sectors }, env: { heightAt: () => 50 } };
    const L = layoutSettlement(input, input.env), at = dressSettlement(input, L).plan;
    for (const t of at.features.filter((f) => f.kind === 'tree')) {
      for (const l of at.links) assert.ok(distance(t.at, l.a, l.b) >= l.width / 2 + 1, `${sectors}: ${t.id} off ${l.id}`);
      const cell = L.cells.find((c) => c.id === t.pad), v = Math.hypot(t.at[0] - L.c[0], t.at[1] - L.c[1]);
      let u = Math.atan2(t.at[0] - L.c[0], t.at[1] - L.c[1]);
      while (u < cell.u0 - 1e-6) u += TAU;
      assert.ok((u - cell.u0) * v >= L.gap / 2 + L.wl + 1 - 0.02, `${sectors}: ${t.id} off its lane`);
      assert.ok((cell.u1 - u) * v >= L.gap / 2 + 1 - 0.02, `${sectors}: ${t.id} off the next sector`);
    }
  }
});

test('ORGANIC a grown town\'s first band is paved in to its core\'s edge, the street round the town at each sector\'s level, its ground carved so; a core\'s flight short enough for its own street (mutants: the apron, its corner, the core\'s flight)', () => {
  const g = town(() => {}), { half, centre } = g.layout.core, onEdge = (p) => Math.abs(Math.max(Math.abs(p[0] - centre[0]) / half[0], Math.abs(p[1] - centre[1]) / half[1]) - 1) < 1e-3;
  const firsts = g.layout.pads.filter((p) => g.layout.cells.find((c) => c.id === p.id)?.k === 1);
  assert.ok(firsts.length > 4);
  for (const pad of firsts) assert.ok(pad.poly.filter(onEdge).length >= 2, `${pad.id} reaches the core's edge`);
  const corner = firsts.find((pad) => pad.poly.some((p) => [[1, 1], [1, -1], [-1, 1], [-1, -1]].some(([a, b]) => Math.hypot(p[0] - centre[0] - a * half[0], p[1] - centre[1] - b * half[1]) < 0.02)));
  assert.ok(corner, 'one round a corner of the core, the corner among its points');
  const { plan } = dressSettlement(g.input, g.layout);
  assert.deepEqual(validateSettlement(plan), []);
  for (const l of plan.links.filter((x) => x.from === 'plaza')) {
    const rise = Math.abs(plan.pads.find((p) => p.id === l.to).y);
    assert.ok(rise <= 0.75 * (g.input.core.clear - 0.5) + 1e-6, `${l.id}: ${rise} m, a flight its street holds`);
  }
});

test('ORGANIC a yard tree never stands on a way, whatever ways a layout hands the dressing: one laid across a tree takes that tree and no other (mutant: the ways)', () => {
  const input = { place: 9, origin: { px: 1000, py: 200, east: 0, north: 0 }, seed: 1, archetype: 'oasis', style: 'IliacBay', site: { east: 400, north: 400, radius: 90 }, params: { sectors: 12 }, env: { heightAt: () => 50 } };
  const layout = layoutSettlement(input, input.env), trees = yardTrees(input, layout);
  assert.ok(trees.length > 3, 'the oasis stands yard trees');
  const tree = trees[1], way = { a: [tree.at[0] - 4, tree.at[1]], b: [tree.at[0] + 4, tree.at[1]], width: 2 };
  const near = trees.filter((t) => distance(t.at, way.a, way.b) < way.width / 2 + 1).map((t) => t.id);
  const kept = yardTrees(input, { ...layout, links: [...layout.links, way] }).map((t) => t.id);
  assert.ok(!kept.includes(tree.id), 'the tree the way crosses is not stood');
  assert.deepEqual(kept, trees.map((t) => t.id).filter((id) => !near.includes(id)), 'every other tree stands as it stood');
});
