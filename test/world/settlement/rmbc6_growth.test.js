// A TOWN GROWS. Every city, town and village keeps its
// legacy core whole and grows outskirts in rings round it, on the land its pixel leaves - never on its own ground,
// a camp or water, never near its pixel's edge - carved round a core the carve never touches; the host dresses the same
// layout from the input the worker handed back, in a model run of its own. A Bay village and a Hammerfell town beside it
// (TAMRIEL-WIDE). Pins mutation-checked (tools/mutants/rmbc6.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { townGrowthJob, growthInput, growthBlocked, standTownGrowth, growthClearing, GROWTH_MARGIN, GROWTH_TYPES, isGrownBuilding, grownHomeWaits } from '../../../src/world/settlement/townGrowth.js';
import { generatePixelTerrain } from '../../../src/world/terrain/terrainGen.js';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { groundWoods } from '../../../src/world/tamriel/tamrielGround.js';
import { DIR } from '../../../src/world/road/roadNetwork.js';
import { settlementPlaceId } from '../../../src/world/settlement/settlementPlaces.js';
import { syntheticWoodsBytes } from '../../landformWorld.mjs';
import { growthJobAt, growthRoadsKnown, growthJobKnown, growthReadyAt } from '../../../src/world/settlement/townGrowthJob.js';
import { keepArenaRoadsHost } from '../../../src/world/arenaRoads.js';
import { createTamrielRoadsHost } from '../../../src/scenes/tamrielRoadsHost.js';
import { dressSettlement, openGround } from '../../../src/world/settlement/settlementGen.js';
import { validateSettlement, keyBandOf } from '../../../src/world/settlement/settlementContract.js';
import { pointInRing, edgeDistance, padAt, distanceToSegment } from '../../../src/world/settlement/settlementGeometry.js';
import { featureReach, FEATURE_CLEAR, MARKET_RING } from '../../../src/world/settlement/settlementLimits.js';
import { stallsOf, featuresModel } from '../../../src/world/settlement/settlementFeatures.js';
import { PAD_REACH, GROUND_EASE, SEA_SHORE, PAD_CLEAR, padHoldsAt } from '../../../src/world/settlement/settlementGround.js';
import { SAMPLE_M, SEA_M, settlementMovedAt } from '../../../src/world/settlement/settlementStand.js';
import { settlementGroundAt } from '../../../src/world/settlement/settlementGround.js';
import { SETTLEMENT_ARCHETYPES } from '../../../src/world/settlement/settlementStyles.js';
import { standSettlement, takeSlot, releaseSlot, SETTLEMENT_SLOTS } from '../../../src/scenes/settlementHost.js';
import { buildingModelId, groundModelId } from '../../../src/world/settlement/settlementModels.js';
import { MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE } from '../../../src/world/terrain/terrainSampler.js';
import { theatreAt, THEATRE_KEYS } from '../../../src/world/worldWide/worldGrid.js';
import { natureCleared, NATURE_CLEARANCE } from '../../../src/world/terrain/terrainNature.js';

const M = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE, D = 129, T = 128;
const HAMMERFELL = [1150, 380];
/** A pixel's ground: `slope` metres a metre east, a gentle swell north; the town's rect flattened to its middle. */
function ground(slope, rect) {
  const s = new Float32Array(D * D);
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) s[x * D + y] = (60 + slope * x * SAMPLE_M + 6 * Math.sin(y / 9)) / M;
  const mid = s[64 * D + 64];
  for (let x = rect.xMin; x <= rect.xMax; x++) for (let y = rect.yMin; y <= rect.yMax; y++) s[x * D + y] = mid;
  return s;
}
const rectOf = (blocks) => ({ xMin: 64 - blocks * 8, xMax: 64 + blocks * 8, yMin: 64 - blocks * 8, yMax: 64 + blocks * 8 });
const village = (mapId, style, region = 17) => townGrowthJob({ mapTableData: { mapId, locationType: 2 }, name: 'Testford' }, style, region);

test('RMBC6 the job: a city, town or village grows; a farm, a dungeon, a capital does not; past the Bay its province\'s style and region, on the Bay a desert\'s the Alik\'r\'s (mutants: the types, the capital, the Bay\'s desert)', () => {
  assert.deepEqual(GROWTH_TYPES, [0, 1, 2]);
  for (const t of [0, 1, 2]) assert.ok(townGrowthJob({ mapTableData: { mapId: 9, locationType: t }, name: 'A' }, 'IliacBay', 1));
  for (const t of [3, 4, 5, 6, 7, 8, 12]) assert.equal(townGrowthJob({ mapTableData: { mapId: 9, locationType: t }, name: 'A' }, 'IliacBay', 1), null, `type ${t}`);
  assert.equal(townGrowthJob({ mapTableData: { mapId: 9, locationType: 0 }, name: 'A', capital: {} }, 'IliacBay', 1), null, 'a capital spans pixels');
  const past = growthJobAt({ mapTableData: { mapId: 77, locationType: 2 }, name: 'Sentinel Rise' }, ...HAMMERFELL);
  assert.equal(past.style, 'Hammerfell');
  assert.equal(past.regionIndex, 63, 'Hammerfell\'s region, never a Bay region');
  assert.equal(growthJobAt({ mapTableData: { mapId: 77, locationType: 2 }, name: 'Bayside', regionIndex: 17 }, 200, 200).regionIndex, 17);
  // a Bay town in a desert builds as the Alik'r's do; the Bay's other climates keep its own look, and past the Bay the
  // theatre's style stands whatever a row's climate says
  const town = (/** @type {number} */ climateType) => ({ mapTableData: { mapId: 78, locationType: 2 }, name: 'Sandhold', regionIndex: 1, climate: { climateType } });
  assert.deepEqual([0, 100, 300, 400].map((climate) => growthJobAt(town(climate), 200, 200).style), ['Hammerfell', 'IliacBay', 'IliacBay', 'IliacBay']);
  assert.equal(growthJobAt(town(0), 1500, 0).style, THEATRE_KEYS[theatreAt(1500, 0)]);
  assert.equal(THEATRE_KEYS[theatreAt(1500, 0)], 'Skyrim', 'a theatre of another style');
  assert.ok(!SETTLEMENT_ARCHETYPES.village.core && SETTLEMENT_ARCHETYPES.outskirts.core, 'the outskirts stand round a core alone');
});

test('RMBC6 a town made without RMB blocks never grows: map id lane 0x342 - a published settlement, or World 2.0\'s Tava Wells on its own region\'s ground - is whole; a town of another made lane past the Bay still grows (mutant: the lane unread)', () => {
  const lane = (high, n) => ((high << 20) | 0x80000 | n) >>> 0;
  for (const type of [1, 2]) {
    assert.equal(growthJobAt({ mapTableData: { mapId: lane(0x342, 1), locationType: type }, name: 'Tava Wells' }, ...HAMMERFELL), null, `World 2.0's town, type ${type}`);
    assert.equal(townGrowthJob({ mapTableData: { mapId: lane(0x342, 9), locationType: type }, name: 'Hrolfsfork' }, 'Skyrim', 1), null, 'a published settlement');
  }
  assert.ok(growthJobAt({ mapTableData: { mapId: lane(0x300, 5), locationType: 2 }, name: 'Countryside' }, ...HAMMERFELL), 'the countryside\'s town grows');
});

test('RMBC6 the outskirts keep the contract round a core that never moves: its pad legacy, at the datum, no building on it, the way in its; Valenwood\'s decks on a slope too (mutants: the core\'s fixed give, the datum, the gate, a deck too steep kept)', () => {
  for (const [job, slope, blocks] of [[village(5001, 'IliacBay'), 0, 4], [village(5002, 'Hammerfell', 63), 0.04, 2], [village(5003, 'Valenwood', 67), 0.08, 2]]) {
    const rect = rectOf(blocks), g = standTownGrowth(...HAMMERFELL, ground(slope, rect), job, rect, {});
    assert.ok(g, job.style);
    const { plan, report } = dressSettlement(g.input, g.layout);
    assert.deepEqual(validateSettlement(plan), [], job.style);
    assert.ok(report.ok, `${job.style}: ${JSON.stringify(report.fit)}`);
    const core = plan.pads.find((p) => p.legacy);
    assert.equal(core.id, 'plaza');
    assert.equal(core.y, 0, 'the town stands at the datum');
    assert.equal(plan.pads.filter((p) => p.legacy).length, 1);
    assert.ok(plan.buildings.every((b) => b.pad !== 'plaza'), 'no building on the town\'s own ground');
    assert.equal(plan.gates[0].pad, 'plaza', 'the outskirts\' way in is their town');
    assert.ok(!plan.features.some((f) => f.pad === 'plaza'), 'no well in the town\'s square');
    assert.ok(plan.buildings.length >= 3 && plan.buildings.every((b) => keyBandOf(b.key) === 'minted'));
    for (const b of plan.buildings) for (const [e, n] of b.footprint) assert.ok(!pointInRing([e, n], core.poly), 'outside the core');
    if (job.style === 'Valenwood') assert.ok(plan.pads.some((p) => p.base === 'raised'), 'its decks stand where their links hold');
  }
});

test('RMBC6 barred ground: no cell on the town\'s own ground, a camp or water, none within the margin of the pixel\'s edge; a road bars a building, never its cell (mutants: the bounds, the barred sweep, each bar, the road soft)', () => {
  const rect = rectOf(3), paths = new Uint8Array(T * T), mask = new Uint8Array(T * T), tilemap = new Uint8Array(T * T).fill(2);
  for (let x = 0; x < T; x++) paths[64 * T + x] = 1;   // a road across, north 64
  for (let y = 0; y < 30; y++) for (let x = 90; x < 128; x++) tilemap[y * T + x] = 0;   // a lake in the south-east
  for (let y = 70; y < 90; y++) for (let x = 20; x < 40; x++) mask[y * T + x] = 1;   // the town's fields
  const camps = [{ xMin: 90, xMax: 110, yMin: 95, yMax: 115 }];
  const g = standTownGrowth(200, 200, ground(0, rect), village(5003, 'IliacBay'), rect, { paths, mask, tilemap, camps });
  assert.ok(g);
  const hard = growthBlocked({ mask, tilemap, camps }), road = growthBlocked({ paths }), far = T * SAMPLE_M - GROWTH_MARGIN;
  for (const pad of g.layout.pads.filter((p) => !p.legacy)) {
    for (const [e, n] of pad.poly) assert.ok(e >= GROWTH_MARGIN && e <= far && n >= GROWTH_MARGIN && n <= far, `${pad.id} inside the margin`);
    for (let e = 0; e < T * SAMPLE_M; e += 3) for (let n = 0; n < T * SAMPLE_M; n += 3) {
      if (pointInRing([e, n], pad.poly)) assert.ok(!hard(e, n), `${pad.id} on barred ground at ${e}, ${n}`);
    }
  }
  const { plan } = dressSettlement(g.input, g.layout);
  for (const b of plan.buildings) for (let t = 0; t <= 1; t += 0.125) for (let s = 0; s <= 1; s += 0.125) {
    const [a, b1, c, d] = b.footprint, e = (a[0] * (1 - t) + b1[0] * t) * (1 - s) + (d[0] * (1 - t) + c[0] * t) * s, n = (a[1] * (1 - t) + b1[1] * t) * (1 - s) + (d[1] * (1 - t) + c[1] * t) * s;
    assert.ok(!road(e, n), `${b.anchor} on the road`);
  }
  // a road north 60 runs through its sectors off their lanes: still no building on it
  const off = new Uint8Array(T * T);
  for (let x = 0; x < T; x++) off[60 * T + x] = 1;
  const g60 = standTownGrowth(200, 200, ground(0, rect), village(5003, 'IliacBay'), rect, { paths: off, mask, tilemap, camps }), road60 = growthBlocked({ paths: off });
  for (const b of dressSettlement(g60.input, g60.layout).plan.buildings) for (let t = 0; t <= 1; t += 0.125) for (let s = 0; s <= 1; s += 0.125) {
    const [a, b1, c, d] = b.footprint, e = (a[0] * (1 - t) + b1[0] * t) * (1 - s) + (d[0] * (1 - t) + c[0] * t) * s, n = (a[1] * (1 - t) + b1[1] * t) * (1 - s) + (d[1] * (1 - t) + c[1] * t) * s;
    assert.ok(!road60(e, n), `${b.anchor} on the road north 60`);
  }
  const crossed = g.layout.cells.filter((c) => c.road?.length);
  assert.ok(crossed.length > 0, 'the road crosses cells it keeps');
  assert.ok(plan.buildings.some((b) => crossed.some((c) => c.id === b.pad)), 'and houses stand beside it in them');
  assert.ok(hard(10, 64 * SAMPLE_M + 1) === false && road(10, 64 * SAMPLE_M + 1), 'a road is no hard bar');
  assert.ok(hard(100 * SAMPLE_M, 10) && hard(25 * SAMPLE_M, 75 * SAMPLE_M) && hard(95 * SAMPLE_M, 100 * SAMPLE_M));
  assert.ok(!hard(30 * SAMPLE_M, 30 * SAMPLE_M));
  // a town by its pixel's west edge: its west cells would cross the margin, and are not built
  const west = { xMin: 14, xMax: 38, yMin: 52, yMax: 76 }, w = standTownGrowth(200, 200, ground(0, west), village(5006, 'IliacBay'), west, {});
  assert.ok(w && w.layout.pads.some((p) => !p.legacy));
  for (const pad of w.layout.pads.filter((p) => !p.legacy)) for (const [e] of pad.poly) assert.ok(e >= GROWTH_MARGIN, `${pad.id} past the west margin`);
});

test('RMBC6 the carve: the core never moves, nor the town\'s own ground off its outskirts\' pads, nor the pixel\'s edge; what moved is handed back as a record\'s frame reads it (mutants: the keep, the moved field\'s units, a legacy pad carved)', () => {
  const rect = rectOf(3), job = village(5004, 'Skyrim', 64);
  // the town's own ground laid in the ease beside an outskirts pad, held by none: the carve would move it, and must not
  const first = standTownGrowth(200, 200, ground(0.05, rect), job, rect, {}), mask = new Uint8Array(T * T);
  const near = first.layout.pads.filter((p) => !p.legacy);
  for (let y = 0; y < T; y++) for (let x = 0; x < T; x++) {
    const c = [(x + 0.5) * SAMPLE_M, (y + 0.5) * SAMPLE_M], d = Math.min(...near.map((p) => (pointInRing(c, p.poly) ? 0 : edgeDistance(c, p.poly))));
    const corners = [[x, y], [x + 1, y], [x, y + 1], [x + 1, y + 1]].map(([a, b]) => [a * SAMPLE_M, b * SAMPLE_M]);
    if (d > PAD_REACH + 4 && d < PAD_REACH + GROUND_EASE - 4 && !corners.some((q) => padHoldsAt(near, q[0], q[1]))) mask[y * T + x] = 1;
  }
  assert.ok(mask.some(Boolean), 'ground in the ease to keep');
  const before = ground(0.05, rect), after = Float32Array.from(before);
  const g = standTownGrowth(200, 200, after, job, rect, { mask });
  assert.deepEqual(g.layout.pads.map((p) => p.id), first.layout.pads.map((p) => p.id), 'the mask bars no cell');
  assert.ok(g);
  const half = g.layout.core.half, [ce, cn] = g.layout.core.centre;
  let moved = 0;
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) {
    const i = x * D + y, e = x * SAMPLE_M, n = y * SAMPLE_M;
    const edge = x === 0 || y === 0 || x === D - 1 || y === D - 1, inCore = Math.abs(e - ce) <= half[0] && Math.abs(n - cn) <= half[1];
    const onMask = [[0, 0], [-1, 0], [0, -1], [-1, -1]].some(([dx, dy]) => x + dx >= 0 && y + dy >= 0 && x + dx < T && y + dy < T && mask[(y + dy) * T + x + dx]);
    if (edge || inCore || onMask) assert.equal(after[i], before[i], `kept at ${x}, ${y}`);
    if (after[i] !== before[i]) {
      moved++;
      assert.ok(Math.abs(g.moved[i] - (after[i] - before[i]) * MAX_TERRAIN_HEIGHT) < 1e-3, 'kernel units');
    }
  }
  assert.ok(moved > 100, 'the outskirts carved');
  assert.equal(settlementGroundAt(g.layout.pads, g.layout.datum, ce, cn, 123), null, 'a legacy pad asks nothing of its ground');
  const corner = [[1, 1], [1, -1], [-1, 1], [-1, -1]].map(([a, b]) => [ce + a * (half[0] - 1), cn + b * (half[1] - 1)])
    .find((q) => g.layout.pads.some((p) => !p.legacy && edgeDistance(q, p.poly) < PAD_REACH));
  assert.ok(corner, 'a core corner beside its outskirts');
  assert.equal(settlementGroundAt(g.layout.pads, g.layout.datum, corner[0], corner[1], 123), null, 'not even beside its outskirts');
  const out = g.layout.pads.find((p) => !p.legacy && p.base === 'cut'), [oe, on] = out.poly.reduce(([a, b], [e, n]) => [a + e / out.poly.length, b + n / out.poly.length], [0, 0]);
  assert.equal(settlementGroundAt(g.layout.pads, g.layout.datum, oe, on, 123), g.layout.datum + out.y - 0.2, 'an outskirts pad its paving\'s ground');
  const k = g.moved.findIndex((v) => Math.abs(v) > 0.5), kx = Math.floor(k / D), ky = k % D, cell = SAMPLE_M;
  assert.ok(Math.abs(settlementMovedAt(g, [0, 0, 0], kx * cell, ky * cell, cell) - g.moved[k] * STREAMING_TERRAIN_SCALE) < 1e-4, 'read where it moved, metres');
  assert.deepEqual([settlementMovedAt(null, [0, 0, 0], kx * cell, ky * cell, cell), settlementMovedAt(g, [0, 0, 0], -cell, ky * cell, cell)], [0, 0], 'none stood, or off its pixel');
  const { shape, ...clear } = growthClearing(rect, g);
  const span = (a, b) => ({ xMin: Math.min(a.xMin, b.xMin), xMax: Math.max(a.xMax, b.xMax), yMin: Math.min(a.yMin, b.yMin), yMax: Math.max(a.yMax, b.yMax) });
  assert.deepEqual(clear, span(rect, g.rect), 'the trees clear town and outskirts as one box, every side');
  assert.ok(shape instanceof Uint8Array && shape[64 * T + 64] === 1, 'its shape the town as it stands');
  assert.ok(g.rect.yMin < rect.yMin && g.rect.yMax > rect.yMax && g.rect.xMin < rect.xMin && g.rect.xMax > rect.xMax, 'the outskirts past the town on every side');
  assert.equal(growthClearing(rect, null), rect);
});

test('RMBC6 the town\'s edge ground an outskirts pad holds is the pad\'s: off the core, no yard lies under the town\'s ground, and the rest of it stands (mutant: the hold unread)', () => {
  const rect = rectOf(3), job = village(5004, 'Skyrim', 64), mask = new Uint8Array(T * T);
  // the town's ground its rect's tiles and one more all round, flattened to its middle as a town's blend leaves it
  for (let y = rect.yMin - 1; y <= rect.yMax; y++) for (let x = rect.xMin - 1; x <= rect.xMax; x++) mask[y * T + x] = 1;
  const before = ground(0.05, rect), mid = before[64 * D + 64];
  for (let x = rect.xMin - 1; x <= rect.xMax + 1; x++) for (let y = rect.yMin - 1; y <= rect.yMax + 1; y++) before[x * D + y] = mid;
  const after = Float32Array.from(before), g = standTownGrowth(200, 200, after, job, rect, { mask });
  assert.ok(g);
  const half = g.layout.core.half, [ce, cn] = g.layout.core.centre, pads = g.layout.pads;
  const inCore = (/** @type {number} */ e, /** @type {number} */ n) => Math.abs(e - ce) <= half[0] && Math.abs(n - cn) <= half[1];
  let taken = 0, stood = 0;
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) {
    const i = x * D + y, e = x * SAMPLE_M, n = y * SAMPLE_M;
    const onMask = [[0, 0], [-1, 0], [0, -1], [-1, -1]].some(([dx, dy]) => x + dx >= 0 && y + dy >= 0 && x + dx < T && y + dy < T && mask[(y + dy) * T + x + dx]);
    if (!onMask || inCore(e, n)) continue;
    if (padHoldsAt(pads, e, n)) {
      taken++;
      assert.ok(pads.some((p) => !p.legacy && p.base === 'cut' && (pointInRing([e, n], p.poly) || edgeDistance([e, n], p.poly) <= PAD_REACH)), `an outskirts pad by ${x}, ${y}`);
      assert.ok(Math.abs(after[i] * M - settlementGroundAt(pads, g.layout.datum, e, n, before[i] * M, SEA_M)) < 1e-3, `held at ${x}, ${y}`);
    }
    else { stood++; assert.equal(after[i], before[i], `kept at ${x}, ${y}`); }
  }
  assert.ok(taken > 10 && stood > 10, `the town's edge both taken and kept (${taken}, ${stood})`);
  // every point of a yard's paving off the core's own cells lies over every corner of its terrain cell
  let read = 0, buried = 0;
  for (const pad of pads.filter((p) => !p.legacy && p.base === 'cut')) {
    const level = g.layout.datum + pad.y, es = pad.poly.map((q) => q[0]), ns = pad.poly.map((q) => q[1]);
    for (let e = Math.min(...es) + 0.5; e < Math.max(...es); e += 1) for (let n = Math.min(...ns) + 0.5; n < Math.max(...ns); n += 1) {
      if (padAt(pads, [e, n])?.id !== pad.id) continue;
      const x0 = Math.floor(e / SAMPLE_M), y0 = Math.floor(n / SAMPLE_M), corners = [[x0, y0], [x0 + 1, y0], [x0, y0 + 1], [x0 + 1, y0 + 1]];
      if (corners.some(([x, y]) => inCore(x * SAMPLE_M, y * SAMPLE_M))) continue;
      read++;
      if (Math.max(...corners.map(([x, y]) => after[x * D + y] * M)) > level - PAD_CLEAR + 1e-3) buried++;
    }
  }
  assert.ok(read > 1000, 'yards read');
  assert.equal(buried, 0, 'no yard under its ground');
});

test('RMBC6 a grown town\'s open ground: by each road in, a well or a wayside shrine facing its road on its innermost open plot with the room; its largest open plot that fits a small market; never a building\'s plot, so no key moves (mutants: the road unread, one a road, the room, the market\'s fit, the shrine\'s facing, its model\'s)', async () => {
  const { grow } = await import('../../groundPrintTown.mjs');
  const roomOf = (f, poly) => Math.min(...poly.map((corner, i) => distanceToSegment(f.at, corner, poly[(i + 1) % poly.length])));
  for (const city of [false, true]) {
    const g = grow({ city }).settlement, L = g.layout, plan = dressSettlement(g.input, L).plan, cells = new Map(L.cells.map((c) => [c.id, c]));
    const plots = new Map(plan.plots.map((plot) => [plot.id, plot])), built = new Set(plan.buildings.map((b) => b.anchor));
    const byRoad = plan.features.filter((f) => f.kind === 'well' || f.kind === 'statue'), sectors = byRoad.map((f) => cells.get(f.pad).j);
    assert.ok(byRoad.length > 0, `${city ? 'a city' : 'a village'}: a well or a shrine by a road in`);
    for (const f of byRoad) {
      const cell = cells.get(f.pad), plot = plots.get(f.id.slice(1));
      assert.ok(f.id.startsWith('g') && plot && !built.has(plot.id), `${f.id} an open plot`);
      assert.ok(cell.road?.length, `${f.id} by a road in`);
      assert.ok(roomOf(f, plot.poly) >= featureReach({ kind: f.kind }) + FEATURE_CLEAR, `${f.id} has its room`);
      const nearer = plan.features.filter((x) => x.kind === 'garden' && cells.get(x.pad)?.j === cell.j && cells.get(x.pad)?.road?.length && cells.get(x.pad).k < cell.k);
      assert.ok(nearer.every((x) => roomOf(x, plots.get(x.id.slice(1)).poly) < featureReach({ kind: 'statue' }) + FEATURE_CLEAR), `${f.id} the innermost by its road`);
    }
    assert.equal(new Set(sectors).size, sectors.length, 'one a road');
    const markets = plan.features.filter((f) => f.kind === 'market');
    assert.ok(markets.length <= 1);
    for (const m of markets) {
      const plot = plots.get(m.id.slice(1));
      assert.ok(m.id.startsWith('g') && plot && !built.has(plot.id) && [1, 0.85, 0.7, 0.6].some((k) => Math.abs(m.size - MARKET_RING * k) < 1e-9));
      for (const stall of stallsOf(m.at, m.id, m.size)) assert.ok(pointInRing(stall, plot.poly), `${m.id}'s stalls on its plot`);
    }
    assert.ok(plan.features.some((f) => f.kind === 'garden'), 'gardens still');
    assert.deepEqual(validateSettlement(plan), [], 'the contract kept');
  }
  // a plot with too little room is left a garden; one with room takes its well or shrine
  const square = (half) => [[-half, -half], [half, -half], [half, half], [-half, half]];
  const tight = [{ id: 'gA', kind: 'garden', pad: 'c1.0', at: [0, 0] }], roomy = [{ id: 'gA', kind: 'garden', pad: 'c1.0', at: [0, 0] }];
  const roadCell = new Map([['c1.0', { k: 1, j: 0, road: [0] }]]), draw = () => () => 0.25;
  openGround(tight, [{ id: 'A', poly: square(0.5) }], roadCell, draw);
  openGround(roomy, [{ id: 'A', poly: square(4) }], roadCell, draw);
  assert.deepEqual([tight[0].kind, roomy[0].kind], ['garden', 'well'], 'the room read');
  // the innermost plot by its road takes it, whichever side of the road the dressing listed first
  const listed = [{ id: 'gB', kind: 'garden', pad: 'c3.0', at: [0, 0] }, { id: 'gA', kind: 'garden', pad: 'c1.0', at: [0, 0] }];
  openGround(listed, [{ id: 'A', poly: square(4) }, { id: 'B', poly: square(4) }], new Map([['c1.0', { k: 1, j: 0, road: [0] }], ['c3.0', { k: 3, j: 0, road: [0] }]]), draw);
  assert.deepEqual(listed.map((f) => f.kind), ['garden', 'well'], 'the innermost');
  // a wayside shrine faces its road, square off its plot's front, and stands so: its model turns with it
  const shrine = [{ id: 'gA', kind: 'garden', pad: 'c1.0', at: [0, 0] }], beside = new Map([['c1.0', { k: 1, j: 0, road: [0], frame: { out: [1, 0] } }]]);
  openGround(shrine, [{ id: 'A', poly: square(4) }], beside, () => () => 0.75);
  assert.deepEqual([shrine[0].kind, shrine[0].yaw], ['statue', 270], 'toward its road, to the west');
  const statuePlan = (yaw) => ({ pads: [{ id: 'p', poly: square(6), y: 0 }], gates: [{ id: 'g', pad: 'p', at: [5, 5] }], plots: [], features: [{ id: 'gA', kind: 'statue', pad: 'p', at: [0, 0], ...(yaw === undefined ? {} : { yaw }) }] });
  const turned = (yaw) => [...featuresModel(/** @type {any} */ (statuePlan(yaw)), 0).positions];
  assert.notDeepEqual(turned(270), turned(0), 'its model turns with its facing');
  assert.notDeepEqual(turned(270), turned(undefined), 'never toward the way in when it has its own');
});

test('RMBC6 one layout, every client: the same job, rect and ground lay the same plan twice, and the host dresses it in a run of its own (mutants: the slot\'s run, the growth\'s input, the free list)', () => {
  const rect = rectOf(2), job = village(5005, 'HighRock', 62);
  const a = standTownGrowth(200, 200, ground(0.02, rect), job, rect, {}), b = standTownGrowth(200, 200, ground(0.02, rect), job, rect, {});
  assert.deepEqual(a.layout, b.layout);
  assert.deepEqual(growthInput(job, 200, 200, rect, a.input.core.y), a.input);
  const p1 = dressSettlement(a.input, a.layout).plan, p2 = dressSettlement(b.input, b.layout).plan;
  assert.deepEqual(p1.buildings.map((x) => x.key), p2.buildings.map((x) => x.key), 'the keys a ledger mints in order');
  const made = standSettlement({ px: 200, py: 200, settlement: a }, null, 19);
  assert.equal(made.groundId, groundModelId(19));
  assert.equal(made.pieces[0].id, buildingModelId(19, 0));
  assert.deepEqual([made.pieces[0].record.townMapId, made.pieces[0].record.townName, made.pieces[0].record.regionIndex], [5005, 'Testford', 62], 'its doors are its town\'s');
  assert.ok(standSettlement({ px: 200, py: 200, settlement: a }, null, SETTLEMENT_SLOTS) === null, 'no run past the band');
  // the runs come from a free list: none taken twice while it stands, a run let go comes round after every other
  const taken = Array.from({ length: SETTLEMENT_SLOTS }, () => takeSlot());
  assert.equal(new Set(taken).size, SETTLEMENT_SLOTS);
  assert.ok(taken.every((slot) => slot >= 0 && slot < SETTLEMENT_SLOTS));
  assert.equal(takeSlot(), -1, 'every run stands');
  releaseSlot(taken[7]);
  releaseSlot(taken[3]);
  releaseSlot(taken[7]);
  assert.deepEqual([takeSlot(), takeSlot(), takeSlot()], [taken[7], taken[3], -1], 'oldest let go first, once each');
  for (const slot of taken) releaseSlot(slot);
});

test('RMBC6 the wiring (by source): the kernel grows a location\'s pixel, the build hands it its town, the trees clear both, the frame reads the carve (mutants: each seam)', () => {
  const read = (f) => readFileSync(new URL(`../../../src/${f}`, import.meta.url), 'utf8');
  const gen = read('world/terrain/terrainGen.js');
  assert.match(gen, /const settlement = hasLocation \? \(growth && locationRect && roads \? standTownGrowth\(px, py, samples, growth, locationRect, \{ paths: untrailedIn \?\? paths, led, tilemap, camps, wet \}\) : null\) : standSettlementGround\(px, py, samples, bare, wet\);/);
  assert.match(gen, /locationRect: wodResult\?\.locationRect \?\? growthClearing\(locationRect, settlement\) \?\? settlement\?\.rect \?\? null,/);
  assert.match(read('scenes/pixelBuild.js'), /\n {6}growth: growthJobKnown\(groundLocation, px, py\),/);
  assert.match(read('scenes/tamrielSweepsHost.js'), /\|\| townWallReadyAt\(p\.px, p\.py\) \|\| growthReadyAt\(p\.px, p\.py\);/, 'a pixel whose growth waited, built again as its roads land');
  assert.match(read('scenes/groundFrameHost.js'), /return settlementMovedAt\(stood\.settlement, origin, x, z, heightCell\);/);
  assert.match(read('scenes/settlementHost.js'), /const slot = takeSlot\(\);\n[^]*?try \{\n\s+made = standSettlement\(pixel, blocksFile\(\), slot, lines\(\)\);/);
});

test('RMBC6 the woods keep their clearance off a grown town as it stands, not off its box: its own ground and every outskirts pad cleared, and the box\'s ground far from both left to them (mutants: the shape given up, the pads unmarked)', () => {
  const rect = rectOf(2), paths = new Uint8Array(T * T), own = new Uint8Array(T * T);
  for (let y = 0; y < T; y++) paths[y * T + 60] = 1;
  for (let y = rect.yMin; y < rect.yMax; y++) for (let x = rect.xMin; x < rect.xMax; x++) own[y * T + x] = 1;
  const g = standTownGrowth(200, 200, ground(0, rect), village(5013, 'IliacBay'), rect, { paths }), clear = growthClearing({ ...rect, shape: own }, g);
  const taken = [];
  for (let y = 0; y < T; y++) for (let x = 0; x < T; x++) {
    const at = [(x + 0.5) * SAMPLE_M, (y + 0.5) * SAMPLE_M];
    if (own[y * T + x] || g.layout.pads.some((pad) => !pad.legacy && pointInRing(at, pad.poly))) taken.push([x, y]);
  }
  for (const [x, y] of taken) assert.ok(natureCleared(clear, x, y), `${x}, ${y} cleared`);
  let left = 0;
  for (let y = clear.yMin; y < clear.yMax; y++) for (let x = clear.xMin; x < clear.xMax; x++) {
    if (Math.min(...taken.map(([a, b]) => Math.hypot(a - x, b - y))) <= NATURE_CLEARANCE + 1.5) continue;
    left++;
    assert.ok(!natureCleared(clear, x, y), `${x}, ${y} far from the town and its pads, left to the woods`);
  }
  assert.ok(left > 200, `${left} tiles of its box left to the woods`);
});

test('RMBC6 a settlement\'s ground is kept by the herbs and the ore as by the trees: a grown town\'s town and outskirts as one, a published one\'s own, a plain town\'s rect (mutants: the herbs, the ore, the outskirts forgotten)', async () => {
  const { settlementClearing } = await import('../../../src/world/settlement/townGrowth.js');
  const core = { xMin: 50, xMax: 70, yMin: 50, yMax: 70 }, grown = { growth: true, rect: { xMin: 40, xMax: 80, yMin: 45, yMax: 75 } };
  const { shape, ...box } = settlementClearing({ locationRect: core, settlement: grown });
  assert.deepEqual(box, { xMin: 40, xMax: 80, yMin: 45, yMax: 75 });
  assert.ok(shape[60 * T + 60] === 1 && shape[46 * T + 41] === 0, 'its shape the town\'s own ground, its pads with it');
  assert.deepEqual(settlementClearing({ locationRect: null, settlement: { rect: core } }), core, 'a published settlement: its own');
  assert.equal(settlementClearing({ locationRect: core, settlement: null }), core, 'a town that did not grow');
  assert.equal(settlementClearing({}), null);
  for (const f of ['scenes/herbHost.js', 'scenes/mineHost.js']) assert.match(readFileSync(new URL(`../../../src/${f}`, import.meta.url), 'utf8'), /locationRect: settlementClearing\(entry\) \?\? entry\.locationRect \?\? entry\.wodSite \?\? null,/, f);
});

test('RMBC6 a grown town by the sea leaves its bed: off its pads the carve never raises ground under the sea (mutant: the sea unread by the growth)', () => {
  const rect = rectOf(2), job = village(5009, 'IliacBay', 17), metres = M, sea = SEA_M;
  const before = new Float32Array(D * D);
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) before[x * D + y] = (x < 40 ? sea : sea + 4 + 0.02 * x * SAMPLE_M) / metres;   // the kernel's clamped sea floor
  const mid = before[64 * D + 64];
  for (let x = rect.xMin; x <= rect.xMax; x++) for (let y = rect.yMin; y <= rect.yMax; y++) before[x * D + y] = mid;
  const after = Float32Array.from(before), g = standTownGrowth(200, 200, after, job, rect, {});
  assert.ok(g);
  let near = 0;
  for (let x = 0; x < D; x++) for (let y = 0; y < D; y++) {
    const p = [x * SAMPLE_M, y * SAMPLE_M], i = x * D + y;
    if (before[i] * metres >= sea + SEA_SHORE || g.layout.pads.some((pad) => pointInRing(p, pad.poly))) continue;
    assert.equal(after[i], before[i], `the bed at ${x}, ${y}`);
    if (g.layout.pads.some((pad) => !pad.legacy && edgeDistance(p, pad.poly) < PAD_REACH + GROUND_EASE)) near++;
  }
  assert.ok(near > 3, `${near} of its bed within the carve's reach`);
});

test('RMBC6 a town grows only once its roads are here: a pixel built before the network lands stands its core alone, so no plan laid without its roads ever stands houses under keys the roads\' plan gives others (mutant: the roads unasked)', () => {
  const w = new WoodsFile();
  w.load(syntheticWoodsBytes());
  const [px, py] = [500, 250], roads = new Uint8Array(1000 * 500);
  roads[py * 1000 + px] = DIR.N | DIR.S | DIR.E | DIR.W;
  const job = townGrowthJob({ mapTableData: { mapId: 5003, locationType: 2 }, name: 'Testford', exterior: { exteriorData: { width: 2, height: 2 } } }, 'IliacBay', 17);
  const base = { woods: groundWoods(w), px, py, stride: 1, climateType: 0, hasLocation: true, locationRect: { xMin: 58, xMax: 70, yMin: 58, yMax: 70 }, growth: job };
  const before = generatePixelTerrain({ ...base, tilemap: new Uint8Array(T * T) });
  assert.equal(before.withRoads, false);
  assert.equal(before.settlement, null, 'roadless: its core alone');
  const landed = generatePixelTerrain({ ...base, tilemap: new Uint8Array(T * T), roads: { roads, tracks: new Uint8Array(1000 * 500), smooth: true } });
  assert.ok(landed.withRoads && landed.settlement?.layout.pads.length > 5, 'its roads here: its outskirts');
});

test('RMBC6 online, a grown town\'s house is bought only where this client\'s roads are the room\'s; a published settlement\'s and Daggerfall\'s own are never held back by the roads (mutants: the grown test, the gate, the building handed)', () => {
  assert.equal(isGrownBuilding({ settlement: true, townMapId: 5003, buildingKey: 0x800001 }), true, 'a grown town\'s house');
  assert.equal(isGrownBuilding({ settlement: true, townMapId: settlementPlaceId(1), buildingKey: 0x800001 }), false, 'a published settlement\'s: its plan reads no road');
  assert.equal(isGrownBuilding({ townMapId: 5003, buildingKey: 12 }), false, 'a block\'s house');
  assert.equal(isGrownBuilding(undefined), false);
  const read = (f) => readFileSync(new URL(`../../../src/${f}`, import.meta.url), 'utf8');
  const world = read('scenes/world.js'), modes = read('scenes/worldModes.js');
  const grown = { settlement: true, townMapId: 5003, buildingKey: 0x800001 };
  assert.equal(grownHomeWaits(grown, 'arena'), true, 'a grown house on other roads waits');
  assert.equal(grownHomeWaits(grown, undefined), true, 'and with none landed');
  assert.equal(grownHomeWaits(grown, 'basic-roads'), false, 'on the room\'s roads it is sold');
  assert.equal(grownHomeWaits({ settlement: true, townMapId: settlementPlaceId(1), buildingKey: 1 }, 'arena'), false, 'a published settlement\'s never waits');
  assert.equal(grownHomeWaits({ townMapId: 5003, buildingKey: 12 }, undefined), false, 'nor a block\'s');
  assert.match(world, /homeTownsMissing: \(building\) => homeLayoutsOnline && \(worldDataPacksMissing\(\)\.length > 0 \|\| grownHomeWaits\(building, terrainGen\.roads\(\)\?\.source\)\),/);
  assert.equal((modes.match(/if \(host\.homeTownsMissing\?\.\(bd\)\) \{ townTalk\?\.say\?\.\(accountRefusalText\('home-towns'\)\); return; \}/g) ?? []).length, 2, 'a home and a hall bought hand their building to the gate');
  assert.match(modes, /if \(host\.homeTownsMissing\?\.\(decision\.house\)\) return/, 'and a guild\'s house given');
});

test('RMBC6 past the Bay a town grows only once its roads have landed: by the Bay\'s edge a crossing\'s join, past it every region a road on the pixel or a corner of it may come from - the Bay\'s own wait for its network alone, and no land past the Bay waits for none (mutants: the edge band, the build begun, the box)', () => {
  const asked = [];
  const host = (build, landed) => ({ build: () => build, landedIn: (...box) => { asked.push(box); return landed; } });
  assert.equal(growthRoadsKnown(1150, 380, null), true, 'no roads host: no land past the Bay to wait for');
  assert.equal(growthRoadsKnown(500, 250, host(0, false)), true, 'inside the Bay\'s band: its network alone');
  assert.deepEqual(asked, []);
  for (const [x, y] of [[995, 250], [3, 250], [500, 495], [500, 4]]) {
    assert.equal(growthRoadsKnown(x, y, host(0, true)), false, `${x},${y}: by the edge, the crossings not yet laid`);
    assert.equal(growthRoadsKnown(x, y, host(1, true)), true, `${x},${y}: and once they are`);
  }
  assert.equal(growthRoadsKnown(990, 490, host(0, true)), true, 'the band\'s last pixel reads no join');
  asked.length = 0;
  assert.equal(growthRoadsKnown(...HAMMERFELL, host(1, false)), false, 'Hammerfell, its region still to land');
  assert.deepEqual(asked, [[1149, 379, 1152, 382]], 'the pixel and its corners\' neighbours asked');
  assert.equal(growthRoadsKnown(...HAMMERFELL, host(1, true)), true);
});

test('RMBC6 a pixel built while its town waited for its roads stands its core alone and is built again once they land, once; a place that does not grow never waits (mutants: the job withheld, the wait forgotten, the debt paid twice)', () => {
  let landed = false;
  keepArenaRoadsHost({ build: () => 1, landedIn: () => landed });
  try {
    const town = { mapTableData: { mapId: 77, locationType: 2 }, name: 'Sentinel Rise' }, [x, y] = HAMMERFELL;
    assert.equal(growthJobKnown(town, x, y), null, 'its roads still to land: no growth');
    assert.equal(growthReadyAt(x, y), false, 'and none owed yet');
    landed = true;
    assert.equal(growthReadyAt(x, y), true, 'they landed: built again');
    assert.equal(growthReadyAt(x, y), false, 'once');
    assert.ok(growthJobKnown(town, x, y), 'built again, it grows');
    landed = false;
    assert.equal(growthJobKnown({ mapTableData: { mapId: 78, locationType: 5 }, name: 'Farm' }, x + 2, y), null);
    landed = true;
    assert.equal(growthReadyAt(x + 2, y), false, 'a farm never waited');
  } finally { keepArenaRoadsHost(null); }
});

test('RMBC6 a region reads as laid before its layer\'s word goes out, so a pixel the landing asks of is built on it; a region of an older build never does (mutant: the region marked after its word)', () => {
  const starts = [], heard = [];
  let api = null;
  const terrainGen = { addArenaRoads: (layer, on) => on?.(1, layer, false), roads: () => null, hasRoads: false };
  const client = { start: (o) => { starts.push(o); return Promise.resolve(); }, near: () => {}, pending: () => 1, dispose: () => {} };
  let pixels = { stood: [] };
  const standing = { pixels: () => pixels, towns: () => [], spec: () => ({}), capitals: () => false };
  const onLanded = (epoch, layer) => { if (layer?.probe && api) heard.push(api.landedIn(layer.probe[0], layer.probe[1], layer.probe[0] + 1, layer.probe[1] + 1)); };
  api = createTamrielRoadsHost({ terrainGen, woodsBytes: new Uint8Array(3), heightAt: () => 30, joinLand: () => true, onLanded, standing, client, log: { log() {}, warn() {} } });
  try {
    api.frame({ x: 500, y: 250 });
    const run = starts[0], region = run.regions.find((r) => r.core.x1 <= 0 || r.core.y1 <= 0);
    assert.ok(region, 'a region past the Bay');
    const probe = [(region.core.x0 + region.core.x1) >> 1, (region.core.y0 + region.core.y1) >> 1];   // its core's middle: its grid's alone
    assert.equal(api.landedIn(probe[0], probe[1], probe[0] + 1, probe[1] + 1), false, 'not yet');
    run.onRegion(region, { roads: new Map(), tracks: new Map(), probe }, { cached: true });
    assert.deepEqual(heard, [true], 'laid when its word is heard');
    pixels = { stood: [] };
    api.frame(null);
    assert.equal(starts.length, 2, 'the places moved: a build again');
    const other = run.regions.find((r) => r !== region && (r.core.x1 <= 0 || r.core.y1 <= 0));
    assert.ok(other);
    const at = [(other.core.x0 + other.core.x1) >> 1, (other.core.y0 + other.core.y1) >> 1];
    heard.length = 0;
    run.onRegion(other, { roads: new Map(), tracks: new Map(), probe: at }, { cached: true });
    assert.deepEqual(heard, [false], 'the older build\'s region is not this one\'s');
  } finally { api.dispose(); }
});

test('RMBC6 on the Bay a grown town\'s carve keeps off its tiles\' water - the rivers its roads\' painter laid among them - and a water tile\'s every corner keeps its bed (mutants: the Bay\'s water unread, a shared corner read as one tile\'s)', async () => {
  const { tileWaters } = await import('../../../src/world/settlement/settlementStand.js');
  const { isOutdoorWaterTile } = await import('../../../src/world/terrain/terrainSurface.js');
  const tm = new Uint8Array(T * T).fill(1);
  let water = -1;
  for (let v = 0; v < 256 && water < 0; v++) if (isOutdoorWaterTile(v)) water = v;
  assert.ok(water >= 0 && !isOutdoorWaterTile(1), 'a water tile and a dry one');
  tm[41 * T + 86] = water;   // one water tile: (86, 41)
  const wet = tileWaters(tm);
  assert.equal(wet((86 + 0.5) * SAMPLE_M, (41 + 0.5) * SAMPLE_M), true, 'its middle');
  for (const [cx, cy] of [[86, 41], [87, 41], [86, 42], [87, 42]]) assert.equal(wet(cx * SAMPLE_M, cy * SAMPLE_M), true, `its corner ${cx},${cy}`);
  assert.equal(wet((88 + 0.5) * SAMPLE_M, (41 + 0.5) * SAMPLE_M), false, 'a dry tile beside it');
  assert.equal(wet(88 * SAMPLE_M, 43 * SAMPLE_M), false, 'a corner no water tile shares');
  const gen = readFileSync(new URL('../../../src/world/terrain/terrainGen.js', import.meta.url), 'utf8');
  assert.match(gen, /const wet = inBay\(px, py\) \? tileWaters\(tilemap\) : landforms \? pixelWaters\(px, py\) : null;/);
});
