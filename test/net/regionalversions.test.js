// The regional tables staff save and their versions (src/net/regionalNodes.js regionalTablesOf, src/net/regionalVersions.js):
// saved tables are checked bound by bound, a version is in force from the first half hour that starts five minutes or
// more after its save, a roll draws by the newest version in force when its half hour began, and every node kind, a
// region's writs, the Motherlodes and the map's ore card draw by the tables they are handed. In the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { REGIONAL_DEFAULTS, SURVEYOR_MULT_MOST, regionalTablesOf, regionalDraws, mainSourceOres, homeHerbs } from '../../src/net/regionalNodes.js';
import { REGIONAL_LEAD_MS, REGIONAL_KNOWN_MS, regionalFromOf, rollStartMs, tablesInForce, regionalVersionsOf } from '../../src/net/regionalVersions.js';
import { veins, trees, herbPatches, regionWritTable } from '../../src/net/nodeLaw.js';
import { motherlodeOre, motherlodeSiteOf } from '../../src/net/motherlodeLaw.js';
import { oreMapTip, oreWord } from '../../src/ui/oreMapTip.js';
import { CLIMATES, regionOfTheatre } from '../../src/formats/mapsTables.js';
import { herbKey } from '../../src/net/professionLaw.js';
import { SPAWN_HALF_HOUR_MS } from '../../src/net/realm/spawnLaw.js';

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

/** `tables` as the database hands them back: JSON. @param {unknown} tables */
const asSaved = (tables) => JSON.parse(JSON.stringify(tables));
/** The code's own tables, saved, with `change` laid over them. @param {object} change */
const savedWith = (change) => ({ ...asSaved(REGIONAL_DEFAULTS), ...change });
/** Saved tables where every vein of `region`'s mountains is Ebony, every tree of its rainforest Ironwood, and every
 *  herb patch of its woods a Golden Poppy, and nothing else is regional. @param {number} region */
const certainIn = (region) =>
  regionalTablesOf(
    savedWith({
      chances: { 4: 1, 5: 1, 6: 1 },
      herbChance: 1,
      materials: [
        { material: 'ore:ebony', kind: 'vein', climates: [CLIMATES.Mountain], full: [region], half: [] },
        { material: 'log:ironwood', kind: 'tree', climates: [CLIMATES.Rainforest], full: [region], half: [] },
      ],
      herbs: [{ herb: GOLDEN_POPPY, climates: [CLIMATES.Woodlands], homes: [region] }],
    }),
  );

test('saved tables: the code\'s own come back whole through JSON, and each bound refuses what passes it (mutants: the saved tables\' bounds)', () => {
  assert.deepEqual(regionalTablesOf(asSaved(REGIONAL_DEFAULTS)), REGIONAL_DEFAULTS, 'the code\'s own, a material\'s tier read off the material');
  const ebony = { material: 'ore:ebony', kind: 'vein', climates: [CLIMATES.Mountain], full: [23], half: [] };
  const poppy = { herb: GOLDEN_POPPY, climates: [CLIMATES.Woodlands], homes: [23] };
  assert.ok(regionalTablesOf(savedWith({ materials: [{ ...ebony, full: [regionOfTheatre(4)] }] })), 'a home past the Bay');
  assert.ok(regionalTablesOf(savedWith({ materials: [{ ...ebony, material: 'metal:gold' }] })), 'Gold: a tier 4 metal');
  assert.ok(regionalTablesOf(savedWith({ surveyor: SURVEYOR_MULT_MOST, herbChance: 0, chances: { 4: 0, 5: 0.5, 6: 1 } })), 'at the bounds');
  const refused = [
    ['nothing', null],
    ['no object', 'tables'],
    ['a tier\'s chance missing', savedWith({ chances: { 4: 0.1, 5: 0.05 } })],
    ['a chance past 1', savedWith({ chances: { 4: 1.5, 5: 0.05, 6: 0.025 } })],
    ['a chance under 0', savedWith({ chances: { 4: 0.1, 5: -0.05, 6: 0.025 } })],
    ['a chance that is no number', savedWith({ chances: { 4: 0.1, 5: 0.05, 6: '0.025' } })],
    ['a Surveyor\'s raise under 1', savedWith({ surveyor: 0.5 })],
    ['a Surveyor\'s raise past the most', savedWith({ surveyor: SURVEYOR_MULT_MOST + 1 })],
    ['a Surveyor\'s raise as text', savedWith({ surveyor: '2' })],
    ['a home herb\'s chance past 1', savedWith({ herbChance: 2 })],
    ['no list of materials', savedWith({ materials: {} })],
    ['no list of herbs', savedWith({ herbs: null })],
    ['a material that is none', savedWith({ materials: [{ ...ebony, material: 'ore:unobtainium' }] })],
    ['a tier 3 metal', savedWith({ materials: [{ ...ebony, material: 'metal:silver' }] })],
    ['a wood as a vein', savedWith({ materials: [{ ...ebony, material: 'log:ironwood' }] })],
    ['an ore as a tree', savedWith({ materials: [{ ...ebony, kind: 'tree' }] })],
    ['a kind that is no node of the tables', savedWith({ materials: [{ ...ebony, kind: 'boulder' }] })],
    ['an ingot as a vein', savedWith({ materials: [{ ...ebony, material: 'ingot:ebony' }] })],
    ['a plank as a tree', savedWith({ materials: [{ ...ebony, material: 'plank:ironwood', kind: 'tree' }] })],
    ['Heartwood as a tree: a find, never felled', savedWith({ materials: [{ ...ebony, material: 'wood:heartwood', kind: 'tree' }] })],
    ['a climate the map does not hold', savedWith({ materials: [{ ...ebony, climates: [999] }] })],
    ['a climate twice', savedWith({ materials: [{ ...ebony, climates: [CLIMATES.Mountain, CLIMATES.Mountain] }] })],
    ['a region past the world\'s', savedWith({ materials: [{ ...ebony, full: [71] }] })],
    ['a region under 0', savedWith({ materials: [{ ...ebony, half: [-1] }] })],
    ['a region that is no whole number', savedWith({ materials: [{ ...ebony, full: [2.5] }] })],
    ['a region twice', savedWith({ materials: [{ ...ebony, half: [5, 5] }] })],
    ['a material twice', savedWith({ materials: [ebony, ebony] })],
    ['a herb that is no plant', savedWith({ herbs: [{ ...poppy, herb: 99 }] })],
    ['a herb\'s home past the world\'s', savedWith({ herbs: [{ ...poppy, homes: [71] }] })],
    ['a herb\'s climate the map does not hold', savedWith({ herbs: [{ ...poppy, climates: [0] }] })],
    ['a herb twice', savedWith({ herbs: [poppy, poppy] })],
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
  const third = regionalTablesOf(savedWith({ materials: [] }));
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
    assert.ok(veins({ ...mountain, tables: regionalTablesOf(savedWith({ materials: [] })) }).every((vein) => !vein.regional), 'no materials, no regional vein');
    const woods = trees({ ...read, climate: CLIMATES.Rainforest, tables: certain }).map((tree) => tree.material);
    assert.ok(woods.length > 0 && woods.every((wood) => wood === 'log:ironwood'), 'every tree Ironwood');
    const patches = herbPatches({ ...read, climate: CLIMATES.Woodlands, seasonalEye: true, tables: certain });
    assert.ok(patches.length > 0 && patches.every((patch) => patch.herb === GOLDEN_POPPY && patch.tier === 3), 'every patch its home herb');
    assert.deepEqual(homeHerbs(CLIMATES.Woodlands, region, certain), [GOLDEN_POPPY]);
    const ground = [CLIMATES.Mountain, CLIMATES.Rainforest, CLIMATES.Woodlands].map((climate) => ({ climate, confirmed: true }));
    const writs = (/** @type {any} */ tables) => regionWritTable(region, ground, 1, tables).map((row) => row.material);
    const roses = regionalTablesOf(savedWith({ herbs: [{ herb: WHITE_ROSE, climates: [CLIMATES.Woodlands], homes: [region] }] }));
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
