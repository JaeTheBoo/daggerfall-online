// WG2 PHASE 3 EXIT: SETTLEMENTS WITHOUT RMB - the five prototype towns the
// specification names, each made from its region's ground: every building a whole record with a door on a street, none
// floating or buried, every street joined to the plaza, the type's services standing, a water town's dock; the
// culture changes the geometry (stilts and boardwalks in Black Marsh, terraces and walls in the Dragontails); one
// district made again leaves the rest and their ids; a Daggerfall town's buildings read as records with their keys.
// Pins mutation-checked (tools/mutants/wg2.json).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readBake, BAKE_DIR, townLedger } from '../../../tools/wg2Bake.mjs';
import { decodeBake } from '../../../src/world/gen2/bakeCodec.js';
import { regionSampler, REGION_BLEND_PX } from '../../../src/world/gen2/regionSampler.js';
import { generateBakedTown, doorSillLevel, padBuriesSill, FIELD_WATER_M, STALL_FOOT, STALL_BACK, townRectOf, wayGap, PREFABS, SETTLEMENT_KINDS } from '../../../src/world/gen2/settle/settlementGen.js';
import { settlementProblems } from '../../../src/world/gen2/settle/settlementValidate.js';
import { siteNeeds, siteScore, townSites } from '../../../src/world/gen2/settle/siteSelect.js';
import { TEST_SETTLEMENTS } from '../../../src/world/gen2/settle/testSettlements.js';
import { mintIds, buildingProblems, settlementMapId, parseBuildingId, legacyBuildingId, WG2_SETTLEMENT_LANE, WG2_ORDINAL_BASE, SETTLEMENT_ORDINAL_MAX } from '../../../src/world/gen2/settle/buildingRecord.js';
import { legacyBuildings } from '../../../src/world/gen2/settle/rmbAdapter.js';
import { buildingSummaries } from '../../../src/world/buildingSummaries.js';
import { isMadePlaceId } from '../../../src/world/placeIds.js';
import { homeBuildingKeyOk, homeMapIdOk } from '../../../src/net/homeLaw.js';
import { CAPITAL_LANE } from '../../../src/world/capitalLane.js';
import { drawnAt, groundOnPad, DRAWN_NODES } from '../../../src/world/gen2/padLaw.js';
import { surfaceHeightAt } from '../../../src/world/terrain/terrainSurface.js';
import { HEIGHTMAP_DIMENSION, TERRAIN_SIZE, MAX_TERRAIN_HEIGHT, STREAMING_TERRAIN_SCALE } from '../../../src/world/terrain/terrainSampler.js';
import { makeBuildingKey } from '../../../src/systems/talk/talkTopics.js';

const S = {}, BAKED = {};
for (const id of ['hammerfell-test', 'blackmarsh-test']) {
  const d = decodeBake(readBake(`${BAKE_DIR}/${id}.wg2.gz`));
  S[id] = regionSampler(d, { bare: true });   // the ground the towns were made on; each town's validator lays its pads
  BAKED[id] = regionSampler(d);
}
const towns = new Map();
/** A prototype town made again on its region's ground (as the bake made it, before its ids). */
const town = (spec) => {
  if (!towns.has(spec.id)) towns.set(spec.id, generateBakedTown(S[spec.region], spec));
  return towns.get(spec.id);
};
/** The town the bake ships. */
const baked = (spec) => BAKED[spec.region].towns.find((t) => t.id === spec.id);

for (const spec of TEST_SETTLEMENTS) {
  test(`WG2 SETTLEMENT ${spec.name} (${spec.type}, ${spec.style}): sound - its buildings whole once minted, its doors on its streets, nothing floating, buried or in the water, its streets one network, its services and its dock standing; no RMB block read (mutants: the plinth, the door's street, the services, the dock)`, () => {
    const t = town(spec), s = S[spec.region], shipped = baked(spec);
    assert.deepEqual(settlementProblems(s, t), []);
    const { buildings } = mintIds(t.id, settlementMapId(spec.ordinal), t.buildings, townLedger()[spec.id]?.book);   // its book's ids: a building that stands again keeps its own
    assert.deepEqual(settlementProblems(s, { ...t, buildings }, { minted: true }), []);
    assert.deepEqual(settlementProblems(s, shipped, { minted: true }), [], 'the bake ships it sound');
    const plain = (v) => JSON.parse(JSON.stringify(v));   // the file's JSON (a -0 is a 0 there)
    assert.deepEqual(shipped.buildings.map((b) => [b.id, b.at, b.prefab, b.slot, b.home ?? null]), plain(buildings.map((b) => [b.id, b.at, b.prefab, b.slot, b.home ?? null])), 'the bake ships what the law makes');
    assert.equal(shipped.mapId, settlementMapId(spec.ordinal));
    for (const b of shipped.buildings.filter((x) => x.ground.kind === 'terrace')) assert.ok(Math.abs(BAKED[spec.region].heightAt(b.at.x, b.at.y) - b.at.z) < 1e-6, 'the streamed ground stands on its pad');
    assert.ok(buildings.length >= 10, `${buildings.length} buildings`);
    assert.ok(buildings.every((b) => b.prefab !== 'rmb' && !b.legacy && b.interior.kind !== 'rmb'));
    for (const b of buildings) if (b.home) assert.ok(homeBuildingKeyOk(b.home.key) && homeMapIdOk(b.home.mapId));
    for (const b of buildings) if (b.role === 'house') assert.equal(b.home.key, makeBuildingKey(b.slot[0], b.slot[1], b.slot[2]), 'a house\'s home key is its slot\'s building key');
  });
}

test('WG2 SETTLEMENT: one spec makes one town, and the culture shapes it - stilts and boardwalk water in Black Marsh, terraces with their pads and walls in the Dragontails, never stilts under a Redguard roof (mutants: the stilts, the pad, the walls)', () => {
  const [tava, mine, hold, , hist] = TEST_SETTLEMENTS.map(town);
  assert.deepEqual(generateBakedTown(S['hammerfell-test'], { ...TEST_SETTLEMENTS[0] }), tava, 'one spec, one town');
  assert.ok(hist.buildings.filter((b) => b.ground.kind === 'stilts').length > hist.buildings.length / 2);
  assert.ok(hist.features.some((f) => f.kind === 'platform' && f.stilts > 0));
  for (const t of [tava, mine, hold]) assert.ok(t.buildings.every((b) => b.ground.kind !== 'stilts'));
  for (const t of [mine, hold]) {
    const terraced = t.buildings.filter((b) => b.ground.kind === 'terrace');
    assert.ok(terraced.length > 0 && terraced.every((b) => t.terrainOps.some((o) => o.kind === 'pad' && o.at[0] === b.at.x && o.level === b.at.z)));
  }
  assert.ok(hold.features.some((f) => f.kind === 'wall') && hold.features.filter((f) => f.kind === 'gate').length >= 2, 'a fortified town walls itself');
  assert.ok(tava.features.some((f) => f.kind === 'field'), 'an oasis farms');
  // a town on a pixel's edge spills into the next pixel, and the streamed world stands one pixel a location
  const spill = generateBakedTown(S['hammerfell-test'], { ...TEST_SETTLEMENTS[2], x: 1095.02, y: 420.5 });   // Sentry Hold on its pixel's west edge, dry ground
  assert.ok(settlementProblems(S['hammerfell-test'], spill).some((p) => /the town's pixel/.test(p)));
});

test('WG2 SETTLEMENT: a field stands whole on its town\'s pixel and clear of every building, well, stall, gate and dock - the generator sows none else and the validator refuses one (mutants: the pixel unread by the sower and its track, by the validator, a building in a field, a well in a field)', () => {
  const tava = town(TEST_SETTLEMENTS[0]), fields = tava.features.filter((f) => f.kind === 'field'), field = fields[0], P = TERRAIN_SIZE;
  const px = Math.floor(tava.centre.x), py = Math.floor(tava.centre.y);
  for (const f of fields) {
    const rect = townRectOf([(f.at[0] - tava.centre.x) * P, (f.at[1] - tava.centre.y) * P], f.dir, [f.size[1], f.size[0]], 0);
    assert.ok(rect.corners.every(([x, y]) => Math.floor(tava.centre.x + x / P) === px && Math.floor(tava.centre.y + y / P) === py), 'each field whole on the pixel');
  }
  const swap = (moved) => ({ ...tava, features: tava.features.map((f) => (f === field ? moved : f)) });
  const edge = swap({ ...field, at: [px + 1 - 2 / P, field.at[1]] });
  assert.ok(settlementProblems(S['hammerfell-test'], edge).includes("a field leaves the town's pixel"), 'a field over the edge refused');
  const b = tava.buildings[0], under = swap({ ...field, at: [b.at.x, b.at.y] });
  assert.ok(settlementProblems(S['hammerfell-test'], under).includes(`${b.id ?? b.genKey} (${b.role}): a field runs through it`), 'a field under a building refused');
  const well = tava.features.find((f) => f.kind === 'well'), round = swap({ ...field, at: [...well.at] });
  assert.ok(settlementProblems(S['hammerfell-test'], round).includes('the well: a field runs through it'), 'a field round the well refused');
  assert.ok(!settlementProblems(S['hammerfell-test'], tava).some((p) => /field/.test(p)), 'Tava Wells\'s fields are sound');
  // a spec near its pixel's edge: its tracks and fields kept on its own pixel, the town sound
  const near = generateBakedTown(S['hammerfell-test'], { ...TEST_SETTLEMENTS[0], x: px + 0.82 });
  assert.ok(near.features.some((f) => f.kind === 'field'), 'it farms');
  assert.deepEqual(settlementProblems(S['hammerfell-test'], near), [], 'sown on its pixel alone');
});

test('WG2 SETTLEMENT: a field stands on fertile ground or within FIELD_WATER_M of water - made again and as baked (mutant: the field\'s water unread)', () => {
  let fields = 0;
  for (const spec of TEST_SETTLEMENTS) for (const t of [town(spec), baked(spec)]) {
    const ground = S[spec.region];
    for (const f of t.features.filter((one) => one.kind === 'field')) {
      const fertile = /** @type {any} */ (ground.env(...f.at)).fertility >= 0.15, wet = ground.waterNear(...f.at, FIELD_WATER_M) < FIELD_WATER_M;
      assert.ok(fertile || wet, `${t.id}: a field at ${f.at} on barren ground with no water within ${FIELD_WATER_M} m`);
      fields++;
    }
  }
  assert.ok(fields > 8, `${fields} fields`);
});

test('WG2 SETTLEMENT: a stall stands clear of every way by its half-width and 0.2 m, as a plot does - made again and as baked (mutant: a stall in a way)', () => {
  let stalls = 0;
  for (const spec of TEST_SETTLEMENTS) for (const t of [town(spec), baked(spec)]) {
    const L = ([x, y]) => [(x - t.centre.x) * TERRAIN_SIZE, (y - t.centre.y) * TERRAIN_SIZE];
    for (const stall of t.features.filter((one) => one.kind === 'stall')) {
      const c = L(stall.at), ground = townRectOf([c[0] - stall.dir[0] * STALL_BACK, c[1] - stall.dir[1] * STALL_BACK], stall.dir, STALL_FOOT, 0);
      for (const way of t.roads) assert.ok(wayGap(way.pts.map(L), ground) >= way.width / 2 + 0.2 - 1e-9, `${t.id}: a stall at ${c.map((v) => v.toFixed(1))} in a ${way.kind} way`);
      stalls++;
    }
  }
  assert.ok(stalls > 10, `${stalls} stalls`);
});

test('WG2 SETTLEMENT: a district\'s own trade stands in its own building alone, so a house stands for no more than one of each service the town needs - made again and as baked (mutant: a district\'s trade in a house)', () => {
  const houses = new Set(PREFABS.filter((p) => p.role === 'house').map((p) => p.id));
  for (const spec of TEST_SETTLEMENTS) for (const t of [town(spec), baked(spec)]) {
    const standIns = t.buildings.filter((b) => b.role !== 'house' && houses.has(b.prefab)), wanted = new Set(t.services.map((svc) => (svc === 'store' ? 'shop' : svc)));
    for (const b of standIns) assert.ok(wanted.has(b.role), `${t.id}: a house stands for a ${b.role} the town does not need`);
    for (const role of wanted) assert.ok(standIns.filter((b) => b.role === role).length <= 1, `${t.id}: more than one house stands for its ${role}`);
  }
});

test('WG2 SITES: each type finds its own ground - the mine by the ore, the fortress on its height, the stilt village at the water\'s edge; a type\'s best sites are its best scores, best first, each its spacing from the others and none in the edge band (mutants: a type\'s weights, the water town\'s reach, the sites\' spacing, their order)', () => {
  const [, mine, hold, , hist] = TEST_SETTLEMENTS.map(town), H = S['hammerfell-test'];
  assert.ok(siteNeeds(H, mine.centre.x, mine.centre.y).ore > 0.5);
  assert.ok(siteNeeds(H, hold.centre.x, hold.centre.y).defense > 0.2);
  assert.ok(siteNeeds(S['blackmarsh-test'], hist.centre.x, hist.centre.y).water > 0.8);
  // a type's best site is its own ground - a mine's by the ore - and a water town stands on its water or nowhere
  const [mineSite] = townSites(H, 'miningTown', { step: 4, count: 1 });
  assert.ok(siteNeeds(H, mineSite.x, mineSite.y).ore > 0.5, 'a mining town\'s best site by the ore');
  const reedford = TEST_SETTLEMENTS.find((spec) => spec.type === 'riverTown');
  assert.ok(siteScore(H, 'riverTown', reedford.x, reedford.y) > -Infinity, 'Reedford\'s own site');
  assert.equal(siteScore(H, 'riverTown', mineSite.x, mineSite.y), -Infinity, `no river town ${H.waterNear(mineSite.x, mineSite.y, 1000)} m from water`);
  // a hamlet's best ground is broad, so its next-best lattice points stand within its spacing of one another
  const step = 2, sites = townSites(H, 'hamlet', { step, count: 4 }), gap = SETTLEMENT_KINDS.find((kind) => kind.key === 'hamlet').spacing / 819.2;
  assert.equal(sites.length, 4);
  let best = -Infinity;
  const R = H.rect;
  for (let y = R.y + REGION_BLEND_PX + 1; y < R.y + R.h - REGION_BLEND_PX - 1; y += step) for (let x = R.x + REGION_BLEND_PX + 1; x < R.x + R.w - REGION_BLEND_PX - 1; x += step) best = Math.max(best, siteScore(H, 'hamlet', x + 0.5, y + 0.5));
  assert.equal(sites[0].v, best, 'the first the lattice\'s best');
  sites.forEach((site, i) => {
    assert.equal(site.v, siteScore(H, 'hamlet', site.x, site.y));
    assert.ok(H.weight(site.x, site.y) >= 1, 'past the edge band');
    if (i) assert.ok(site.v <= sites[i - 1].v, 'best first');
    for (const other of sites.slice(0, i)) assert.ok((other.x - site.x) * (other.x - site.x) + (other.y - site.y) * (other.y - site.y) >= gap * gap, 'its spacing from each');
  });
});

test('WG2 REGENERATE: one district made again leaves every other district\'s buildings where they stood with their ids, the town\'s shape and roads its own, sound under the validator, no service twice; a retired id is never given again (mutants: the kept districts, the id book, the structure by the variant, the services kept)', () => {
  const spec = TEST_SETTLEMENTS[2], t = town(spec), mapId = settlementMapId(spec.ordinal);
  const first = mintIds(t.id, mapId, t.buildings);
  const tally = new Map();
  for (const b of t.buildings) tally.set(b.district, (tally.get(b.district) ?? 0) + 1);
  const d = [...tally.keys()].sort((a, b) => tally.get(b) - tally.get(a) || (a < b ? -1 : 1))[0];   // the busiest district
  assert.ok(tally.size > 1, 'more than one district to keep');
  const kept = { ...t, buildings: first.buildings };
  const again = generateBakedTown(S[spec.region], { ...spec, x: t.centre.x, y: t.centre.y, regenerate: [d], keep: kept, variant: 1 });
  const second = mintIds(t.id, mapId, again.buildings, first.book);
  assert.deepEqual(settlementProblems(S[spec.region], { ...again, mapId, buildings: second.buildings }, { minted: true }), [], 'the remade town is sound');
  assert.deepEqual([again.footprint, again.plaza, again.roads.filter((r) => r.kind === 'main')], [t.footprint, t.plaza, t.roads.filter((r) => r.kind === 'main')], 'its shape, plaza and main roads the seed\'s');
  const drawn = (town) => town.buildings.filter((b) => b.district === d).map((b) => [b.at, b.prefab]);
  assert.notDeepEqual(drawn(again), drawn(t), 'the district drawn again');
  const next = generateBakedTown(S[spec.region], { ...spec, x: t.centre.x, y: t.centre.y, regenerate: [d], keep: kept, variant: 2 });
  assert.notDeepEqual(drawn(next), drawn(again), 'and each variant its own drawing');
  for (const role of ['tavern', 'temple', 'bank', 'guild']) assert.ok(second.buildings.filter((b) => b.role === role).length <= Math.max(1, t.buildings.filter((b) => b.role === role).length), `${role} once`);
  const before = first.buildings.filter((b) => b.district !== d), after = second.buildings.filter((b) => b.district !== d);
  assert.deepEqual(after.map((b) => [b.id, b.at, b.slot, b.home?.key]), before.map((b) => [b.id, b.at, b.slot, b.home?.key]), 'their ids, slots and home keys kept');
  const fresh = second.buildings.filter((b) => b.district === d).map((b) => b.id);
  for (const id of fresh) assert.ok(!second.book.retired.includes(id), id);
  assert.ok(new Set(second.buildings.map((b) => b.id)).size === second.buildings.length, 'every id once');
});

test('WG2 LEGACY: a Daggerfall town\'s buildings read as records - the key and the layout kept in the id, the block and the record pointed at, the role read from the building type; a record of a new building can never parse as a legacy one (mutants: the layout in the id, the role of a tavern)', () => {
  const block = { x: 1, y: 0, dfBlock: { rmbBlock: {
    fldHeader: { numBlockDataRecords: 2, buildingDataList: [{ buildingType: 15, nameSeed: 1, factionId: 0, quality: 10 }, { buildingType: 17, nameSeed: 2, factionId: 0, quality: 4 }] },
    subRecords: [{ xPos: 2048, zPos: 1024, yRotation: 0, exterior: { block3dObjectRecords: [] }, interior: {} }, { xPos: 512, zPos: 3072, yRotation: 0, exterior: { block3dObjectRecords: [] }, interior: {} }],
  } } };
  const rows = buildingSummaries([{ buildingType: 15, nameSeed: 1, factionId: 0, quality: 10 }], [block], {});
  const recs = legacyBuildings({ mapId: 1234567, layout: 'beautiful-cities@1.2' }, rows);
  assert.equal(recs.length, 2);
  assert.deepEqual(recs.map((r) => r.id), rows.map((r) => legacyBuildingId(1234567, r.buildingKey, 'beautiful-cities@1.2')));
  assert.deepEqual(recs.map((r) => r.role), ['tavern', 'house']);
  for (const r of recs) assert.deepEqual(buildingProblems(r), [], r.id);
  assert.deepEqual(parseBuildingId(recs[0].id), { legacy: true, mapId: 1234567, key: rows[0].buildingKey, layout: 'beautiful-cities@1.2' });
  assert.notEqual(legacyBuildingId(1, 2, 'classic'), legacyBuildingId(1, 2, 'beautiful-cities@1.2'), 'a pack\'s layout is another building');
  assert.equal(parseBuildingId('set-tava-wells/b3').legacy, false);
  assert.equal(parseBuildingId('rmb:1:2'), null, 'no layout, no legacy id');
  assert.equal(settlementMapId(1) >>> 20, WG2_SETTLEMENT_LANE);
  assert.ok(WG2_SETTLEMENT_LANE !== CAPITAL_LANE && isMadePlaceId(settlementMapId(1)), 'its own lane, past every Bay pixel id');
});

test('WG2 IDS: a town\'s map id is in the upper half of lane 0x342, its lower half RMB-CONTRACTS\' published settlements\' - so no two towns share one; the last ordinal is the lane\'s last id, every shipped town past the half (mutants: the base, the ceiling)', () => {
  assert.equal(WG2_ORDINAL_BASE, 0x40000);
  assert.equal(settlementMapId(1), 0x342c0001);
  assert.equal(settlementMapId(SETTLEMENT_ORDINAL_MAX), 0x342fffff, 'the last ordinal the lane\'s last id');
  assert.equal(settlementMapId(SETTLEMENT_ORDINAL_MAX) >>> 20, WG2_SETTLEMENT_LANE, 'never past the lane');
  for (const spec of TEST_SETTLEMENTS) {
    const id = baked(spec).mapId;
    assert.ok((id & 0x7ffff) >= WG2_ORDINAL_BASE && id >>> 20 === WG2_SETTLEMENT_LANE, `${spec.name}: ${id.toString(16)}`);
  }
});

test('WG2 SILL: a door is judged on the ground the stream draws - drawnAt is the kernel\'s own two triangles over its nodes (terrainSurface.js surfaceHeightAt), and every shipped door stands on or over it, though most pads are narrower than a quad (mutants: the diagonal, the sill\'s fixed point, the plinth\'s sill)', () => {
  const R = BAKED['hammerfell-test'], spec = TEST_SETTLEMENTS[2], px = Math.floor(spec.x), py = Math.floor(spec.y), D = HEIGHTMAP_DIMENSION;
  const scale = MAX_TERRAIN_HEIGHT * STREAMING_TERRAIN_SCALE, nodes = new Float64Array(D * D), h = (x, y) => R.heightAt(x, y);
  assert.equal(DRAWN_NODES, D - 1);
  for (let i = 0; i < D; i++) for (let j = 0; j < D; j++) nodes[i * D + j] = h(px + i / DRAWN_NODES, py + 1 - j / DRAWN_NODES) / scale;
  let worst = 0;
  for (let k = 0; k < 4000; k++) {
    const x = px + ((k * 0.6180339887) % 1), y = py + ((k * 0.7548776662) % 1);
    worst = Math.max(worst, Math.abs(drawnAt(h, x, y) - surfaceHeightAt(nodes, (x - px) * TERRAIN_SIZE, (py + 1 - y) * TERRAIN_SIZE)));
  }
  assert.ok(worst < 1e-6, `drawnAt is the drawn surface (${worst} m)`);
  const narrow = R.towns.flatMap((t) => t.terrainOps).filter((o) => o.kind === 'pad' && Math.min(...o.size) < TERRAIN_SIZE / DRAWN_NODES * 2);
  assert.ok(narrow.length > 10, 'most pads are narrower than the stream can draw whole');
  for (const t of R.towns) assert.deepEqual(settlementProblems(S['hammerfell-test'], t, { minted: true }).filter((p) => /buried/.test(p)), [], t.name);
});

test('WG2 SILL LAW: a plinth\'s floor is lifted to the drawn ground at its sill and never lowered; a terrace\'s to the fixed point where its own pad\'s drawn sill meets it; a pad over a node of an earlier door\'s quad that raises its sill is caught; the validator names a buried door (mutants: the plinth\'s sill, the fixed point, the later pad, the validator)', () => {
  const n = DRAWN_NODES, M = TERRAIN_SIZE, slope = (x) => 100 + (x - 1000) * M * 0.1;   // a 10% slope up to the east
  const sill = [1000 + 64.5 / n, 400 + 64.25 / n];
  assert.equal(doorSillLevel(slope, [sill], null, 0), drawnAt(slope, ...sill), 'a plinth stands on the drawn ground at its sill');
  assert.equal(doorSillLevel(slope, [sill], null, 1e4), 1e4, 'and never lower than it stood');
  const pad = { kind: 'pad', at: [sill[0] - 1.8 / M, sill[1]], dir: [1, 0], size: [4, 4] };   // a door facing the rise, its sill on the pad
  const L = doorSillLevel(slope, [sill], pad, 0), on = (x, y) => groundOnPad({ ...pad, level: L }, x, y, slope(x));
  assert.ok(L > drawnAt(slope, pad.at[0], pad.at[1]) && Math.abs(drawnAt(on, ...sill) - L) < 1e-9, `the terrace's sill on its own pad is its floor (${L})`);
  const flat = () => 100, node = [1000 + 64 / n, 400 + 64 / n], sq = { kind: 'pad', at: node, dir: [0, -1], size: [3, 3] };
  assert.ok(padBuriesSill({ ...sq, level: 103 }, [{ pts: [sill], level: 100 }], flat), 'a pad raising a node of the quad buries the sill');
  assert.ok(!padBuriesSill({ ...sq, level: 100 }, [{ pts: [sill], level: 100 }], flat) && !padBuriesSill({ ...sq, at: [node[0] - 0.1, node[1]], level: 103 }, [{ pts: [sill], level: 100 }], flat));
  const hold = baked(TEST_SETTLEMENTS[2]), b = hold.buildings.find((x) => x.ground.kind === 'terrace' && x.doors.length), down = 1.5;
  const sunk = { ...hold, buildings: hold.buildings.map((x) => (x === b ? { ...x, at: { ...x.at, z: x.at.z - down }, doors: x.doors.map((d) => ({ ...d, z: d.z - down })) } : x)),
    terrainOps: hold.terrainOps.map((o) => (o.kind === 'pad' && o.at[0] === b.at.x && o.at[1] === b.at.y ? { ...o, level: o.level - down } : o)) };
  assert.ok(settlementProblems(S['hammerfell-test'], sunk).some((p) => p.startsWith(`${b.id} (${b.role}): its door is buried`)), 'a door sunk under the drawn ground is refused');
});
