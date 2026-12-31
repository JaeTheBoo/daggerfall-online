// The regional tables staff save and their versions (src/net/regionalNodes.js regionalTablesOf, src/net/regionalVersions.js):
// saved tables are checked bound by bound, a version is in force from the first half hour that starts five minutes or
// more after its save, a roll draws by the newest version in force when its half hour began, and every node kind, a
// region's writs, the Motherlodes and the map's ore card draw by the tables they are handed. In the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { REGIONAL_DEFAULTS, SURVEYOR_MULT_MOST, regionalTablesOf, regionalDraws, mainSourceOres, regionHerbs } from '../../src/net/regionalNodes.js';
import { REGIONAL_LEAD_MS, REGIONAL_KNOWN_MS, regionalFromOf, rollStartMs, tablesInForce, regionalVersionsOf } from '../../src/net/regionalVersions.js';
import { veins, trees, herbPatches, regionWritTable } from '../../src/net/nodeLaw.js';
import { motherlodeOre, motherlodeSiteOf } from '../../src/net/motherlodeLaw.js';
import { oreMapTip, oreWord } from '../../src/ui/oreMapTip.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { herbKey } from '../../src/net/professionLaw.js';
import { SPAWN_HALF_HOUR_MS } from '../../src/net/realm/spawnLaw.js';
import { asSaved, oreAt, woodAt, herbAt, regionHolding, nothingRegional } from '../regionalTables.mjs';

const DAY = 20_000;
const HALF_HOUR = SPAWN_HALF_HOUR_MS;
const GOLDEN_POPPY = 25;
/** A tier 3 herb whose homes by the code's own tables hold neither place's woods. */
const WHITE_ROSE = 22;
/** Wayrest's in the Bay, Hammerfell's past it: neither holds Ebony in the code's own tables. */
const PLACES = /** @type {const} */ ([
  ['in the Bay', 23],
  ['past the Bay', regionOfTheatre(2)],
]);

/** The code's own tables, saved, with `change` laid over them. @param {object} change */
const savedWith = (change) => ({ ...asSaved(REGIONAL_DEFAULTS), ...change });
/** Saved tables where every vein of `region`'s mountains is Ebony, every tree of its rainforest Ironwood, and most
 *  herb patches of its woods a White Rose, and nothing else is regional. @param {number} region */
const certainIn = (region) =>
  regionalTablesOf(
    regionHolding(region, [
      oreAt('ore:ebony', 1, [CLIMATES.Mountain]),
      woodAt('log:ironwood', 1, [CLIMATES.Rainforest]),
      herbAt(WHITE_ROSE, 3, 100, [CLIMATES.Woodlands]),
    ]),
  );

test('saved tables: the code\'s own come back whole through JSON, and each bound refuses what passes it (mutants: the saved tables\' bounds)', () => {
  assert.deepEqual(regionalTablesOf(asSaved(REGIONAL_DEFAULTS)), REGIONAL_DEFAULTS, 'the code\'s own, a material\'s tier read off the material');
  const ebony = oreAt('ore:ebony', 0.025, [CLIMATES.Mountain]);
  const poppy = herbAt(GOLDEN_POPPY, 3, 1, [CLIMATES.Woodlands]);
  /** Saved tables where Wayrest alone holds `resources`. @param {object[]} resources */
  const wayrestHolding = (resources) => regionHolding(23, resources);
  assert.ok(regionalTablesOf(regionHolding(regionOfTheatre(4), [ebony])), 'a region past the Bay');
  assert.ok(regionalTablesOf(wayrestHolding([{ ...ebony, material: 'metal:gold' }])), 'Gold: a tier 4 metal');
  assert.ok(regionalTablesOf(wayrestHolding([{ ...ebony, chance: 0 }, woodAt('log:ironwood', 1, []), { ...poppy, weight: 100 }])), 'every chance and weight at its bounds');
  assert.ok(regionalTablesOf({ ...wayrestHolding([ebony, poppy]), surveyor: SURVEYOR_MULT_MOST }), 'the most raise');
  const sorted = regionalTablesOf({ surveyor: 2, regions: [{ region: 40, resources: [ebony] }, { region: 23, resources: [] }, { region: 5, resources: [poppy] }] });
  assert.deepEqual(sorted?.regions.map((home) => home.region), [5, 40], 'in map order, a region holding nothing left out');
  const refused = [
    ['nothing', null],
    ['no object', 'tables'],
    ['a Surveyor\'s raise under 1', savedWith({ surveyor: 0.5 })],
    ['a Surveyor\'s raise past the most', savedWith({ surveyor: SURVEYOR_MULT_MOST + 1 })],
    ['a Surveyor\'s raise as text', savedWith({ surveyor: '2' })],
    ['no list of regions', savedWith({ regions: {} })],
    ['a region that is nothing', savedWith({ regions: [null] })],
    ['a region past the world\'s', regionHolding(71, [ebony])],
    ['a region under 0', regionHolding(-1, [ebony])],
    ['a region that is no whole number', regionHolding(2.5, [ebony])],
    ['a region twice', { surveyor: 2, regions: [{ region: 5, resources: [ebony] }, { region: 5, resources: [poppy] }] }],
    ['no list of resources', { surveyor: 2, regions: [{ region: 5, resources: ebony }] }],
    ['a chance past 1', wayrestHolding([{ ...ebony, chance: 1.5 }])],
    ['a chance under 0', wayrestHolding([{ ...ebony, chance: -0.05 }])],
    ['a weight of nothing', wayrestHolding([{ ...poppy, weight: 0 }])],
    ['a rarity past Fabled', wayrestHolding([{ ...poppy, tier: 6 }])],
    ['a chance that is no number', wayrestHolding([{ ...ebony, chance: '0.025' }])],
    ['no chance', wayrestHolding([{ ...ebony, chance: undefined }])],
    ['a material that is none', wayrestHolding([{ ...ebony, material: 'ore:unobtainium' }])],
    ['a tier 3 metal', wayrestHolding([{ ...ebony, material: 'metal:silver' }])],
    ['a wood as a vein', wayrestHolding([{ ...ebony, material: 'log:ironwood' }])],
    ['an ore as a tree', wayrestHolding([{ ...ebony, kind: 'tree' }])],
    ['a kind that is no node of the tables', wayrestHolding([{ ...ebony, kind: 'boulder' }])],
    ['an ingot as a vein', wayrestHolding([{ ...ebony, material: 'ingot:ebony' }])],
    ['a plank as a tree', wayrestHolding([{ ...ebony, material: 'plank:ironwood', kind: 'tree' }])],
    ['Heartwood as a tree: a find, never felled', wayrestHolding([{ ...ebony, material: 'wood:heartwood', kind: 'tree' }])],
    ['a climate the map does not hold', wayrestHolding([{ ...ebony, climates: [999] }])],
    ['a climate twice', wayrestHolding([{ ...ebony, climates: [CLIMATES.Mountain, CLIMATES.Mountain] }])],
    ['no list of climates', wayrestHolding([{ ...poppy, climates: CLIMATES.Woodlands }])],
    ['a material twice in a region', wayrestHolding([ebony, { ...ebony, chance: 0.5 }])],
    ['a herb that is no plant', wayrestHolding([{ ...poppy, herb: 99 }])],
    ['a herb with no plant named', wayrestHolding([{ ...ebony, kind: 'herb' }])],
    ['a herb\'s climate the map does not hold', wayrestHolding([{ ...poppy, climates: [0] }])],
    ['a herb twice in a region', wayrestHolding([poppy, { ...poppy, climates: [] }])],
  ];
  for (const [why, raw] of refused) assert.equal(regionalTablesOf(raw), null, why);
});

test('a version comes in force at the first half hour that starts five minutes or more after its save (mutants: the versions\' times)', () => {
  const four = rollStartMs(DAY, 8);
  assert.equal(four, DAY * 86_400_000 + 4 * 3_600_000, 'half hour 8 begins at four');
  assert.equal(rollStartMs(DAY), DAY * 86_400_000, 'a node of the day\'s: the day\'s start');
  assert.equal(regionalFromOf(four), four + HALF_HOUR, 'saved on the half hour: the next one');
  assert.equal(regionalFromOf(four - REGIONAL_LEAD_MS), four, 'saved five minutes before it: that one');
  assert.equal(regionalFromOf(four - REGIONAL_LEAD_MS + 1), four + HALF_HOUR, 'a moment later: the next');
  for (let saved = four; saved < four + 2 * HALF_HOUR; saved += 61_007) {
    const from = regionalFromOf(saved);
    assert.ok(from >= saved + REGIONAL_LEAD_MS && from < saved + REGIONAL_LEAD_MS + HALF_HOUR && from % HALF_HOUR === 0, `${saved}`);
  }
  assert.equal(REGIONAL_KNOWN_MS * 2, REGIONAL_LEAD_MS, 'a read stays complete for half the lead');
});

test('a roll draws by the newest version in force when its half hour began, else the code\'s own (mutants: the versions\' times)', () => {
  const four = rollStartMs(DAY, 8);
  const first = certainIn(23);
  const second = certainIn(regionOfTheatre(2));
  const third = regionalTablesOf(nothingRegional());
  const versions = [
    { v: 2, from: four + HALF_HOUR, tables: second },
    { v: 1, from: four, tables: first },
    { v: 3, from: four + HALF_HOUR, tables: third },
  ];
  assert.equal(tablesInForce([], four), REGIONAL_DEFAULTS, 'none saved');
  assert.equal(tablesInForce(versions, four - 1), REGIONAL_DEFAULTS, 'before the first');
  assert.equal(tablesInForce(versions, four), first, 'from its start');
  assert.equal(tablesInForce(versions, four + HALF_HOUR - 1), first, 'until the next');
  assert.equal(tablesInForce(versions, four + HALF_HOUR), third, 'two in force at once: the newer');
  const heard = regionalVersionsOf([
    ...versions.map((version) => asSaved(version)),
    { v: 0, from: four, tables: asSaved(REGIONAL_DEFAULTS) },
    { v: 4.5, from: four, tables: asSaved(REGIONAL_DEFAULTS) },
    { v: 5, from: '0', tables: asSaved(REGIONAL_DEFAULTS) },
    { v: 6, from: four, tables: savedWith({ surveyor: 9 }) },
    null,
  ]);
  assert.deepEqual(heard.map((version) => version.v), [2, 1, 3], 'a malformed number, start or tables dropped');
  assert.deepEqual(heard[1].tables, first, 'each one\'s tables checked');
  assert.deepEqual(regionalVersionsOf({ versions }), [], 'no list');
});

for (const [where, region] of PLACES) {
  test(`the nodes draw by the tables they are handed ${where}: veins, trees, herbs, a region's writs, a Motherlode and the map's ore card (mutants: the tables passed on)`, () => {
    const certain = /** @type {NonNullable<ReturnType<typeof certainIn>>} */ (certainIn(region));
    const read = { x: 300, y: 200, day: DAY, region, confirmed: true };
    const mountain = { ...read, climate: CLIMATES.Mountain };
    const ores = (/** @type {any} */ tables) => veins({ ...mountain, tables }).map((vein) => vein.material);
    assert.ok(ores(certain).length > 0 && ores(certain).every((ore) => ore === 'ore:ebony'), 'every vein Ebony');
    assert.ok(!ores(undefined).includes('ore:ebony'), 'by the code\'s own, none');
    assert.ok(veins({ ...mountain, confirmed: false, tables: certain }).every((vein) => !vein.regional), 'unread ground draws none');
    assert.ok(veins({ ...mountain, tables: regionalTablesOf(nothingRegional()) }).every((vein) => !vein.regional), 'no materials, no regional vein');
    assert.ok(veins({ ...mountain, tables: regionalTablesOf(regionHolding(region, [oreAt('ore:ebony', 0, [CLIMATES.Mountain])])) }).every((vein) => !vein.regional), 'held at no chance: none');
    const woods = trees({ ...read, climate: CLIMATES.Rainforest, tables: certain }).map((tree) => tree.material);
    assert.ok(woods.length > 0 && woods.every((wood) => wood === 'log:ironwood'), 'every tree Ironwood');
    const roseOf = (/** @type {any} */ tables) =>
      Array.from({ length: 8 }, (_, east) => 300 + east).flatMap((x) => herbPatches({ ...read, x, climate: CLIMATES.Woodlands, seasonalEye: true, tables })).filter((patch) => patch.herb === WHITE_ROSE);
    assert.ok(roseOf(certain).length > 16 && roseOf(certain).every((patch) => patch.tier === 3), 'most patches the tables\' herb, at its rarity');
    assert.equal(roseOf(undefined).length, 0, 'by the code\'s own, none');
    assert.deepEqual(regionHerbs(CLIMATES.Woodlands, region, certain), [{ herb: WHITE_ROSE, tier: 3, weight: 100 }]);
    const ground = [CLIMATES.Mountain, CLIMATES.Rainforest, CLIMATES.Woodlands].map((climate) => ({ climate, confirmed: true }));
    const writs = (/** @type {any} */ tables) => regionWritTable(region, ground, 1, tables).map((row) => row.material);
    const roses = regionalTablesOf(regionHolding(region, [herbAt(WHITE_ROSE, 2, 1, [CLIMATES.Woodlands])]));
    for (const [key, tables] of /** @type {const} */ ([['ore:ebony', certain], ['log:ironwood', certain], [herbKey(WHITE_ROSE, region), roses]])) {
      assert.ok(writs(tables).includes(key) && !writs(undefined).includes(key), `the Court asks what the tables grow: ${key}`);
    }
    assert.deepEqual(mainSourceOres(region, certain), ['ore:ebony']);
    const card = oreMapTip({ climate: CLIMATES.Mountain, region, tables: certain })?.lines ?? [];
    const ebony = oreWord('ore:ebony');
    assert.ok(card.includes(`Rare veins: ${ebony}`) && card.includes(`Main source of ${ebony}`), `the map's card: ${card}`);
    assert.equal(motherlodeOre(DAY, 0, region, certain), 'ore:ebony', 'a Motherlode its main source\'s');
    assert.equal(motherlodeSiteOf(DAY, { k: 1, x: 300, y: 200, climate: CLIMATES.Mountain, region }, certain).material, 'ore:ebony');
    const raised = regionalTablesOf(savedWith({ surveyor: 3 }));
    const base = regionalDraws('vein', CLIMATES.Mountain, 23, false, raised).map((draw) => draw.chance);
    assert.deepEqual(regionalDraws('vein', CLIMATES.Mountain, 23, true, raised).map((draw) => draw.chance), base.map((chance) => chance * 3), 'a Surveyor: the tables\' raise');
  });
}

test('Wayrest\'s Motherlode by the code\'s own tables is its Orichalcum', () => {
  assert.equal(motherlodeOre(DAY, 0, 23), 'ore:orichalcum');
});
