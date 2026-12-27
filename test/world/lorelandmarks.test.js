// The lore's places and landmarks past the Bay: the towns and villages the lore names, each on its province's land
// (world/tamriel/tamrielGeography.js CITIES, `kind`); the isles the heightmap lacks, raised (world/tamriel/loreIsles.js);
// the lakes and rivers past Cyrodiil, carved (world/tamriel/tamrielWaters.js); the peaks, regions and seas named, and
// the map lettering and naming them (world/tamriel/tamrielLandmarks.js, ui/tamrielLandmarkInk.js).
import test from 'node:test';
import assert from 'node:assert/strict';
import { LORE_LAND } from '../../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../../src/world/tamriel/loreLand.js';
import { carveLoreNiben } from '../../src/world/tamriel/loreNiben.js';
import { raiseLoreCauseway } from '../../src/world/tamriel/loreCauseway.js';
import { LORE_ISLES, LORE_ISLE_SHORE, loreIsleHeight, raiseLoreIsles } from '../../src/world/tamriel/loreIsles.js';
import { loreCells, loreTraceAlone } from '../../src/world/tamriel/loreTrace.js';
import { PROVINCE_IDS } from '../../src/world/tamriel/loreBorders.js';
import { CITIES, SEAS } from '../../src/world/tamriel/tamrielGeography.js';
import { LAKES, CARVED_RIVERS, tamrielWaters, waterAt } from '../../src/world/tamriel/tamrielWaters.js';
import { LANDMARKS, PEAK_SEEK, landmarkPoint, landmarkAt } from '../../src/world/tamriel/tamrielLandmarks.js';
import { makeTamrielPlaces, nearLake, provinceCells, provinceLand, TOWN_SLOT } from '../../src/world/tamrielPlaces.js';
import { standArenaPixels } from '../../src/world/arenaPlaces.js';
import { tamrielTrace, provinceKeyAt } from '../../src/world/tamriel/tamrielLand.js';
import { pictureToBay } from '../../src/world/tamriel/tamrielFrame.js';
import { buildTamrielInk, tamrielHoverAt } from '../../src/ui/tamrielInk.js';
import { installLoreWorld, NO_ARENA2 } from '../loreWorld.mjs';

const { width: W, cellsPerUnit: C } = LORE_LAND;
const cellOf = (u, v) => Math.floor(v * C) * W + Math.floor(u * C);
const LORE_KINDS = ['town', 'village'];

test('lore isles: a dome on its ellipse - its peak at the centre, falling to a shore byte at the edge, sea past it and in a bite; only sea raised', () => {
  for (const isle of LORE_ISLES) {
    assert.equal(loreIsleHeight(isle, isle.at[0], isle.at[1]), isle.peak, `${isle.name}'s peak`);
    assert.equal(loreIsleHeight(isle, isle.at[0] + 2 * isle.r[0], isle.at[1]), 0, `${isle.name}: sea past its shore`);
    const half = loreIsleHeight(isle, isle.at[0] + 0.5 * isle.r[0], isle.at[1]);
    assert.ok(half > LORE_ISLE_SHORE && half < isle.peak, `${isle.name}: ${half} halfway out, between its shore and its peak`);
  }
  // a grid of land under Bleakrock keeps its own heights; the same grid of sea takes the isle
  const grid = { width: 190, height: 80, cellsPerUnit: 1 }, centre = 72 * grid.width + 184;
  const land = raiseLoreIsles(new Uint8Array(grid.width * grid.height).fill(40), grid);
  assert.ok(land.every((h) => h === 40), 'no land cell raised');
  assert.ok(raiseLoreIsles(new Uint8Array(grid.width * grid.height), grid)[centre] > 0, 'the sea raised');
  const horseshoe = LORE_ISLES.find((isle) => isle.bite);
  assert.ok(horseshoe, 'one isle open to the sea');
  assert.equal(loreIsleHeight(horseshoe, horseshoe.bite.at[0], horseshoe.bite.at[1]), 0, 'its bite is sea');
});

test('lore isles: each raised from the sea in the lore land, no land cell moved, and each its own province\'s', () => {
  const before = raiseLoreCauseway(carveLoreNiben(decodeLoreCells(LORE_LAND), LORE_LAND), LORE_LAND);
  const after = loreCells(LORE_LAND);
  const raised = new Map(LORE_ISLES.map((isle) => [isle.name, 0]));
  for (let i = 0; i < before.length; i++) {
    if (before[i] === after[i]) continue;
    assert.equal(before[i], 0, `cell ${i} was land and moved`);
    const u = ((i % W) + 0.5) / C, v = (Math.floor(i / W) + 0.5) / C;
    const isle = LORE_ISLES.find((s) => Math.abs(u - s.at[0]) <= 2 * s.r[0] && Math.abs(v - s.at[1]) <= 2 * s.r[1]);
    assert.ok(isle, `cell ${u},${v} raised off every isle`);
    raised.set(isle.name, raised.get(isle.name) + 1);
  }
  for (const [name, count] of raised) assert.ok(count >= 30, `${name}: ${count} cells raised`);
  const horseshoe = LORE_ISLES.find((isle) => isle.bite);
  assert.equal(after[cellOf(horseshoe.bite.at[0], horseshoe.bite.at[1])], 0, 'the Horseshoe\'s bay is sea');
  const trace = loreTraceAlone(LORE_LAND);
  for (const isle of LORE_ISLES)
    assert.equal(trace.labels[cellOf(isle.at[0], isle.at[1])], PROVINCE_IDS[isle.province], `${isle.name} is ${isle.province}'s`);
});

test('lore cities: at most sixteen a province, no name twice, a small place a town or a village', () => {
  const count = new Map();
  for (const c of CITIES) count.set(c.province, (count.get(c.province) ?? 0) + 1);
  for (const [province, n] of count) assert.ok(n <= TOWN_SLOT, `${province}: ${n} cities`);
  assert.equal(new Set(CITIES.map((c) => c.name)).size, CITIES.length, 'every name once');
  for (const c of CITIES) if (c.kind) assert.ok(LORE_KINDS.includes(c.kind), `${c.name}: ${c.kind}`);
  assert.ok(CITIES.filter((c) => c.kind).length >= 30, 'the lore\'s towns and villages');
});

test('lore cities: every one stands on its province\'s land as its kind, every port on a shore, and no made place by a lake', { skip: NO_ARENA2 }, async () => {
  await installLoreWorld();
  const model = makeTamrielPlaces(tamrielTrace());
  assert.deepEqual(model.lost.map((p) => p.name), [], 'no city left off');
  const stood = standArenaPixels(model, tamrielTrace());
  assert.deepEqual(stood.unstood.map((p) => p.name), [], 'every place on a pixel');
  const byName = new Map(stood.stood.map((p) => [p.name, p]));
  for (const c of CITIES) {
    const place = model.places.find((p) => p.name === c.name);
    assert.equal(place?.kind, c.kind ?? 'city-state', `${c.name}'s kind`);
    if (c.port) assert.equal(byName.get(c.name)?.port, true, `${c.name} stands on a shore`);
  }
  for (const place of model.places.filter((p) => p.id >= TOWN_SLOT))
    assert.ok(!nearLake(place.px, place.py), `${place.name} beside a lake`);
  // the made places' ground: no square whose quarter-in middle, where a made place stands, comes near a lake
  const inner = [0.25, 0.5, 0.75];
  let lakeside = 0;
  for (const { key, cells } of model.provinces) {
    const land = provinceCells(provinceLand(tamrielTrace(), key));
    const clear = land.filter(([x, y]) => inner.every((dx) => inner.every((dy) => !nearLake(x + dx, y + dy))));
    lakeside += land.length - clear.length;
    assert.ok(cells <= clear.length, `${key}: ${cells} squares of ground, ${clear.length} clear of its lakes`);
  }
  assert.ok(lakeside > 0, 'a lake on the land');
});

test('lore waters: each lake in its province, each river\'s surface falling to its mouth, out of its lake at the lake\'s level and into its river at that river\'s', { skip: NO_ARENA2 }, async () => {
  await installLoreWorld();
  const LAKE_PROVINCES = { ilinalta: 'Skyrim', honrich: 'Skyrim', geir: 'Skyrim', yorgrim: 'Skyrim', fjalding: 'Skyrim', amayaAscadian: 'Morrowind', masobi: 'Morrowind', hlaalu: 'Morrowind', amayaDeshaan: 'Morrowind' };
  for (const [key, province] of Object.entries(LAKE_PROVINCES)) {
    const lake = LAKES.find((l) => l.key === key);
    assert.equal(provinceKeyAt(lake.at[0], lake.at[1]), province, `${lake.name} (${key})`);
    const [x, y] = pictureToBay(lake.at[0], lake.at[1]);
    assert.equal(waterAt(x, y)?.name, lake.name, `${lake.name}: its water named`);
  }
  const law = tamrielWaters();
  assert.equal(law.rivers.length, CARVED_RIVERS.length);
  const lakeOf = new Map(law.lakes.map((l) => [l.key, l]));
  const riverOf = new Map(law.rivers.map((r) => [r.key, r]));
  for (const river of law.rivers) {
    for (let i = 1; i < river.n; i++) assert.ok(river.level[i] <= river.level[i - 1] + 1e-3, `${river.key} rises at ${i}`);
    if (river.from) assert.ok(Math.abs(river.level[0] - lakeOf.get(river.from).level) < 1e-3, `${river.key} leaves ${river.from} at its level`);
    if (river.into !== 'water') {
      const main = riverOf.get(river.into);
      let lowest = Infinity;
      for (let i = 0; i < main.n; i++) lowest = Math.min(lowest, main.level[i]);
      assert.ok(river.level[river.n - 1] >= lowest, `${river.key} joins ${river.into} on its surface`);
    }
  }
});

test('lore landmarks: each new sea at sea, each peak on its own summit near its point, Kand and Assarnibibi apart, and each landmark named at its point', { skip: NO_ARENA2 }, async () => {
  await installLoreWorld();
  for (const sea of SEAS) assert.equal(provinceKeyAt(sea.at[0], sea.at[1]), null, `${sea.name} at sea`);
  const point = (name) => landmarkPoint(LANDMARKS.find((m) => m.name === name));
  for (const peak of LANDMARKS.filter((m) => m.kind === 'peak')) {
    const [u, v] = landmarkPoint(peak);
    assert.equal(provinceKeyAt(u, v), peak.province, `${peak.name} on ${peak.province}`);
    assert.ok(Math.hypot(u - peak.at[0], v - peak.at[1]) <= PEAK_SEEK, `${peak.name} near its point`);
  }
  const [kand, assarnibibi] = [point('Mount Kand'), point('Mount Assarnibibi')];
  assert.ok(Math.hypot(kand[0] - assarnibibi[0], kand[1] - assarnibibi[1]) > 1, 'two summits');
  for (const landmark of LANDMARKS) assert.equal(landmarkAt(...landmarkPoint(landmark))?.name, landmark.name, landmark.name);
});

test('lore landmarks on the map: the lakes, rivers, isles and peaks lettered, and a hover on a lake names it in to the Bay\'s own scale', { skip: NO_ARENA2 }, async () => {
  await installLoreWorld();
  const ink = buildTamrielInk();
  const names = new Set(ink.landmarks.map((m) => m.name));
  for (const name of ['Lake Ilinalta', 'White River', 'Xylo River', 'Bleakrock Isle', 'Mount Anthor', 'Pale Pass']) assert.ok(names.has(name), name);
  const [x, y] = pictureToBay(155.8, 91.2);
  const view = { ox: x - 200, oy: y - 200, scale: 2 };
  assert.deepEqual(tamrielHoverAt(x, y, view, ink, null), { on: 'land', label: 'Skyrim : Lake Ilinalta' });
  assert.deepEqual(tamrielHoverAt(x, y, view, ink, { placesIn: null, continent: true }), { on: 'land', label: 'Skyrim' }, 'on the continent the province alone');
});
