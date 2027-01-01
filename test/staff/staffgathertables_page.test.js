// @ts-check
// The staff page's Gathering tab: its view models (staff/app/gatherTablesModel.js) - an edit of the regional tables,
// one section a region with each ore's and wood's chance, each herb's rarity and weight, and their climates, one
// resource changed in every region at once, each
// climate's common tables with each entry's weight, the tables it saves, the lines that say what it changes, the change
// log's rows and the version in force in words, regions in the Bay and past it - and its made-up answers
// (staff/app/gatherTablesMock.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  CLIMATE_CHOICES, REGION_CHOICES, regionWords, climateWords, percentText, chanceWords, chanceOfPercent, weightText, weightOfText,
} from '../../staff/app/gatherFields.js';
import {
  RESOURCE_KINDS, resourceKey, resourceChoices, choiceWords, draftOf, newResource, draftChance, tablesOfDraft, regionCountWords, isMainSource,
  regionsWords, resourceAcross, acrossWords, acrossHolders, acrossChance, acrossWeight, acrossScale, acrossClimates, acrossAdd, acrossChoices,
  rarityWords, RARITY_CHOICES, draftAmount, acrossTakeOut, acrossDoneWords, tablesChanges, logRows, forceWords, savedWords, gatherRefusalWords,
  commonChoices, materialNameOf, entryKey, newCommonEntry, draftWeight, draftCommon, commonWords, sharesByKey, nameShown, regionsShown, shownWords,
} from '../../staff/app/gatherTablesModel.js';
import { COMMON_WEIGHT_MOST, PINE_SHARE } from '../../src/net/commonDraws.js';
import { gatherTablesMockData } from '../../staff/app/gatherTablesMock.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { refusalWords } from '../../staff/app/actionsModel.js';
import { REGIONAL_DEFAULTS, REGIONAL_TIER_CHANCE, SURVEYOR_MULT_MOST, regionalTablesOf, regionalTablesToSave } from '../../src/net/regionalNodes.js';
import { NATIVE_WEIGHT } from '../../src/net/herbLands.js';
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { gatherChoices } from '../../server-account/src/staffGatherTables.js';
import { asSaved, oreAt, woodAt, herbAt } from '../regionalTables.mjs';

const NOW_SECONDS = 1_800_000_000;
const NOW_MS = NOW_SECONDS * 1000;
/** A time's words, plain enough to read in a test. @param {number} seconds */
const when = (seconds) => `t${seconds}`;
const WAYREST = 23;
const MORROWIND = 65;
const SENTINEL = REGION_NAMES.indexOf('Sentinel');
const NAMES = Object.freeze({ material: (/** @type {string} */ key) => `[${key}]`, herb: (/** @type {number} */ herb) => `[plant ${herb}]` });
const MOUNTAIN = CLIMATES.Mountain;
const WOODLANDS = CLIMATES.Woodlands;
const DESERT = CLIMATES.Desert;
/** White Rose at Uncommon: a region's herb is named by its plant and rarity. */
const ROSE = 'plant 22 at 2';
/** The resources an edit holds in `region`. @param {any} draft @param {number} region */
const draftIn = (draft, region) => draft.regions.find((/** @type {any} */ home) => home.region === region).resources;
/** The resources saved tables hold in `region`. @param {any} tables @param {number} region */
const heldIn = (tables, region) => tables.regions.find((/** @type {any} */ home) => home.region === region).resources;
/** The resource named `key` an edit holds in `region`, if it holds it. @param {any} draft @param {number} region @param {string} key */
const draftHeld = (draft, region, key) => draftIn(draft, region).find((/** @type {any} */ resource) => resourceKey(resource) === key);
/**
 * An edit where Wayrest and Sentinel hold ebony at 5% on Mountain, and Morrowind at 2.5% on Mountain and Woodlands
 * beside a wood and an Uncommon White Rose at weight a third, which no edit of ebony may touch.
 */
const ebonyInThree = () => draftOf({
  surveyor: 2,
  common: asSaved(REGIONAL_DEFAULTS.common),
  regions: [
    { region: SENTINEL, resources: [oreAt('ore:ebony', 0.05, [MOUNTAIN])] },
    { region: WAYREST, resources: [oreAt('ore:ebony', 0.05, [MOUNTAIN])] },
    { region: MORROWIND, resources: [woodAt('log:teak', 0.1, [WOODLANDS]), oreAt('ore:ebony', 0.025, [MOUNTAIN, WOODLANDS]), herbAt(22, 2, 1 / 3, [DESERT])] },
  ],
});

test('the climates a node stands in, in words, and every region, past the Bay named so', () => {
  assert.ok(!CLIMATE_CHOICES.some((choice) => choice.id === CLIMATES.Ocean), 'never the sea');
  assert.equal(CLIMATE_CHOICES.length, Object.keys(CLIMATES).length - 1);
  assert.equal(climateWords(CLIMATES.HauntedWoodlands), 'Haunted Woodlands');
  assert.equal(climateWords(CLIMATES.Desert2), 'Desert 2');
  assert.equal(climateWords(999), 'Climate 999');
  assert.equal(regionWords(WAYREST), 'Wayrest');
  assert.equal(regionWords(MORROWIND), 'Morrowind (past the Bay)');
  assert.equal(regionWords(BAY_REGION_COUNT - 1).includes('past the Bay'), false, 'the Bay\'s last region');
  assert.ok(regionWords(BAY_REGION_COUNT).endsWith('(past the Bay)'), 'the first past it');
  assert.equal(regionWords(999), 'Region 999 (past the Bay)');
  assert.deepEqual(REGION_CHOICES.map((choice) => choice.id), REGION_NAMES.map((_, region) => region));
});

test("a percent field's text as a chance, and a chance in words", () => {
  const cases = [['10', 0.1], [' 2.5 ', 0.025], ['0', 0], ['100', 1], ['100.5', null], ['-1', null], ['1e1', null], ['', null], ['ten', null], ['5.', null]];
  for (const [text, chance] of cases) assert.equal(chanceOfPercent(/** @type {string} */ (text)), chance, JSON.stringify(text));
  assert.equal(chanceWords(0.1), '10% (1 in 10)');
  assert.equal(chanceWords(1 / 6), '16.667% (1 in 6)');
  assert.equal(chanceWords(0.025), '2.5% (1 in 40)');
  assert.equal(chanceWords(0), 'never');
  assert.equal(percentText(1 / 3), '33.333');
});

test("an edit of the code's own tables: every region a section in map order; saved as they were, each chance's and weight's exact number kept; its lists its own", () => {
  const draft = draftOf(REGIONAL_DEFAULTS);
  assert.deepEqual(draft.regions.map((home) => home.region), REGION_NAMES.map((_, region) => region), 'every region, in map order');
  const morrowind = draftIn(draft, MORROWIND);
  const nativeAt = morrowind.find((/** @type {any} */ resource) => resource.kind === 'herb');
  assert.deepEqual([nativeAt.weight, nativeAt.started], [String(NATIVE_WEIGHT), NATIVE_WEIGHT], "a province's own herb at its weight, as text");
  assert.ok(!('chance' in nativeAt), 'a herb has no chance');
  assert.equal(draftAmount(nativeAt), NATIVE_WEIGHT);
  const made = tablesOfDraft(draft, SURVEYOR_MULT_MOST);
  assert.equal(heldIn(made.tables, MORROWIND).find((/** @type {any} */ resource) => resource.kind === 'herb').weight, NATIVE_WEIGHT, 'its weight saved as the number');
  assert.deepEqual(regionalTablesToSave(made.tables), REGIONAL_DEFAULTS, 'the same tables, each tier read off its material, a save takes');
  const twice = draftIn(draft, 0).filter((/** @type {any} */ resource) => resource.herb === 13).map((/** @type {any} */ resource) => resourceKey(resource));
  assert.deepEqual(twice, ['plant 13 at 2', 'plant 13 at 1'], 'a Bay region grows Root Bulb at two rarities, one row each');
  assert.deepEqual(tablesChanges(REGIONAL_DEFAULTS, made.tables, NAMES), [], 'no change');
  morrowind[0].climates.push(WOODLANDS);
  nativeAt.climates.push(DESERT);
  assert.ok(!heldIn(REGIONAL_DEFAULTS, MORROWIND).find((/** @type {any} */ resource) => resource.kind === 'herb').climates.includes(DESERT), "a herb's list its own too");
  nativeAt.climates.pop();
  morrowind.pop();
  const startMorrowind = heldIn(REGIONAL_DEFAULTS, MORROWIND);
  assert.ok(!startMorrowind[0].climates.includes(WOODLANDS) && startMorrowind.length === morrowind.length + 1, 'the start is untouched');
  const edited = tablesOfDraft(draft, SURVEYOR_MULT_MOST).tables;
  morrowind[0].climates.pop();
  assert.ok(heldIn(edited, MORROWIND)[0].climates.includes(WOODLANDS), 'the saved tables keep their own lists');
});

test('a resource added to a region: on no climate, an ore at no chance and a herb at weight 1 at its land\'s rarity, its key and name from the choices; a region emptied is left out of the save', () => {
  const choices = resourceChoices(gatherChoices());
  const ebony = choices.find((choice) => choice.key === 'ore:ebony');
  const rose = choices.find((choice) => choice.key === ROSE);
  assert.deepEqual(ebony, { key: 'ore:ebony', kind: 'vein', material: 'ore:ebony', tier: 6, name: 'Ebony Ore' });
  assert.deepEqual(rose, { key: ROSE, kind: 'herb', herb: 22, tier: 2, name: 'White Rose' });
  assert.deepEqual(choices.find((choice) => choice.kind === 'herb' && choice.herb === 786), { key: 'plant 786 at 5', kind: 'herb', herb: 786, tier: 5, name: 'Hist Sap' });
  assert.ok(choices.every((choice) => RESOURCE_KINDS.some(({ kind }) => kind === choice.kind)), 'every kind a section lists');
  const draft = draftOf(REGIONAL_DEFAULTS);
  const wayrest = draftIn(draft, WAYREST);
  wayrest.push(newResource(/** @type {any} */ (ebony)));
  assert.deepEqual(wayrest.at(-1), { kind: 'vein', material: 'ore:ebony', chance: '0', started: null, climates: [] });
  assert.equal(resourceKey(wayrest.at(-1)), 'ore:ebony');
  assert.deepEqual(newResource(/** @type {any} */ (rose)), { kind: 'herb', herb: 22, tier: 2, weight: '1', started: null, climates: [] });
  assert.equal(resourceKey(newResource(/** @type {any} */ (rose))), ROSE);
  wayrest.at(-1).chance = '2.5';
  wayrest.at(-1).climates.push(MOUNTAIN);
  draftIn(draft, MORROWIND).length = 0;
  const made = /** @type {any} */ (tablesOfDraft(draft, SURVEYOR_MULT_MOST).tables);
  assert.deepEqual(heldIn(made, WAYREST).at(-1), { kind: 'vein', material: 'ore:ebony', chance: 0.025, climates: [MOUNTAIN] });
  assert.ok(!made.regions.some((/** @type {any} */ home) => home.region === MORROWIND), 'Morrowind holds nothing: left out');
  assert.ok(regionalTablesOf(made), 'tables the service takes');
});

/** A climate's common table of `kind` in an edit. @param {any} draft @param {string} kind @param {number} climate */
const commonIn = (draft, kind, climate) => draft.common[kind].find((/** @type {any} */ table) => table.climate === climate).entries;

test("an edit's common tables: each kind's, one a climate in climate order, each entry its tier and its weight as text", () => {
  const draft = draftOf(asSaved(REGIONAL_DEFAULTS));
  const climatesOf = (/** @type {string} */ kind) => draft.common[kind].map((/** @type {any} */ table) => table.climate);
  const order = CLIMATE_CHOICES.map((choice) => choice.id);
  for (const kind of ['vein', 'tree', 'herb']) {
    assert.deepEqual(climatesOf(kind), order.filter((climate) => Object.hasOwn(REGIONAL_DEFAULTS.common[kind], climate)), kind);
  }
  assert.ok(!climatesOf('tree').includes(DESERT), 'no table where no tree grows');
  assert.deepEqual(commonIn(draft, 'vein', MOUNTAIN), [
    { material: 'metal:iron', tier: 1, weight: '1', started: 1 },
    { material: 'metal:silver', tier: 3, weight: '1', started: 1 },
    { material: 'metal:gold', tier: 4, weight: '0.5', started: 0.5 },
  ]);
  assert.deepEqual(commonIn(draft, 'herb', MOUNTAIN).map((/** @type {any} */ entry) => [entry.herb, entry.tier]), [[8, 1], [13, 1], [752, 1], [1611, 1]]);
  commonIn(draft, 'vein', MOUNTAIN).pop();
  assert.equal(REGIONAL_DEFAULTS.common.vein[MOUNTAIN].length, 3, 'the start is untouched');
  assert.deepEqual(draftCommon(draft).vein[MOUNTAIN], [{ material: 'metal:iron', tier: 1, weight: 1 }, { material: 'metal:silver', tier: 3, weight: 1 }]);
});

test('a weight as text and back: above 0 up to the most, an exact start kept until its text changes', () => {
  assert.deepEqual(['1', ' 0.5 ', String(COMMON_WEIGHT_MOST), '2.25'].map((text) => weightOfText(text)), [1, 0.5, COMMON_WEIGHT_MOST, 2.25]);
  for (const text of ['0', '', ' ', 'x', '-1', '1e2', String(COMMON_WEIGHT_MOST + 0.5)]) assert.equal(weightOfText(text), null, JSON.stringify(text));
  assert.equal(weightText(1 / 3), '0.333');
  assert.equal(draftWeight({ weight: weightText(1 / 3), started: 1 / 3 }), 1 / 3, 'a third kept exact');
  assert.equal(draftWeight({ weight: '0.3', started: 1 / 3 }), 0.3, 'its text, once changed');
  assert.equal(draftWeight({ weight: '2', started: null }), 2);
});

test('what a common table may hold, from the service: raw materials of tiers 1 to 4 of their kind, and every plant at its land\'s rarity', () => {
  const choices = gatherChoices();
  const veins = commonChoices(choices, 'vein');
  assert.deepEqual(veins.find((choice) => choice.key === 'metal:gold'), { key: 'metal:gold', kind: 'vein', material: 'metal:gold', tier: 4, name: 'Gold' });
  assert.ok(veins.every((choice) => choice.tier >= 1 && choice.tier <= 4), 'tiers 1 to 4');
  assert.ok(!veins.some((choice) => choice.key === 'metal:brass'), 'Brass is smelted');
  assert.ok(!veins.some((choice) => choice.key === 'ore:ebony'), 'Ebony is a region\'s alone');
  assert.deepEqual(commonChoices(choices, 'tree').map((choice) => choice.key), ['log:pine', 'log:oak', 'log:cherry', 'log:teak']);
  const herbs = commonChoices(choices, 'herb');
  assert.equal(herbs.length, choices.herbs.length);
  assert.deepEqual(herbs.find((choice) => choice.herb === 13), { key: 'plant 13', kind: 'herb', herb: 13, tier: 1, name: 'Root Bulb' });
  assert.deepEqual(herbs.find((choice) => choice.herb === 22)?.tier, 2, 'White Rose, Uncommon');
  assert.deepEqual(RARITY_CHOICES.map((rarity) => rarity.name), ['Common', 'Uncommon', 'Rare', 'Very rare', 'Fabled']);
  assert.deepEqual([rarityWords(4), rarityWords(9)], ['Very rare', 'Rarity 9']);
  assert.deepEqual(newCommonEntry(/** @type {any} */ (veins[0])), { material: veins[0].material, tier: veins[0].tier, weight: '1', started: null });
  assert.deepEqual(newCommonEntry({ herb: 13, tier: 1 }), { herb: 13, tier: 1, weight: '1', started: null });
  assert.equal(entryKey({ herb: 13 }), 'plant 13');
  assert.equal(entryKey({ material: 'metal:gold' }), 'metal:gold');
  assert.equal(materialNameOf(choices, 'metal:gold'), 'Gold', 'a common material by name');
  assert.equal(materialNameOf(choices, 'ore:ebony'), 'Ebony Ore', 'a rare one too');
  assert.equal(materialNameOf(choices, 'log:nothing'), 'log:nothing');
});

test('a common table edited: saved as the service takes it, each change a line, and a table emptied or a weight out of bounds a fault', () => {
  const draft = draftOf(asSaved(REGIONAL_DEFAULTS));
  commonIn(draft, 'vein', MOUNTAIN).find((/** @type {any} */ entry) => entry.material === 'metal:gold').weight = '1';
  commonIn(draft, 'herb', CLIMATES.Swamp).find((/** @type {any} */ entry) => entry.herb === 13).tier = 2;
  commonIn(draft, 'herb', CLIMATES.Swamp).push(newCommonEntry({ herb: 22, tier: 2 }));
  commonIn(draft, 'tree', WOODLANDS).push({ ...newCommonEntry({ material: 'log:teak', tier: 4 }), weight: '2' });
  commonIn(draft, 'vein', WOODLANDS).splice(3, 1);
  const made = /** @type {any} */ (tablesOfDraft(draft, SURVEYOR_MULT_MOST).tables);
  const taken = regionalTablesOf(asSaved(made));
  assert.ok(taken, 'tables the service takes');
  assert.deepEqual(taken.common.vein[MOUNTAIN].map((entry) => entry.weight), [1, 1, 1]);
  assert.deepEqual(taken.common.tree[WOODLANDS].at(-1), { material: 'log:teak', tier: 4, weight: 2 });
  assert.deepEqual(tablesChanges(REGIONAL_DEFAULTS, made, NAMES), [
    'Mountain ores, [metal:gold]: weight x0.5 to x1.',
    'Woodlands ores, [metal:lodestone]: taken out.',
    'Woodlands trees, [log:teak]: added at weight x2.',
    'Swamp herbs, [plant 13]: rarity Common to Uncommon.',
    'Swamp herbs, [plant 22]: added at Uncommon, weight x1.',
  ]);
  commonIn(draft, 'vein', MOUNTAIN).length = 0;
  commonIn(draft, 'tree', WOODLANDS)[0].weight = '0';
  commonIn(draft, 'herb', DESERT)[0].weight = String(COMMON_WEIGHT_MOST + 1);
  assert.deepEqual(tablesOfDraft(draft, SURVEYOR_MULT_MOST), {
    faults: [
      'Mountain ores: keep one at least.',
      `Woodlands trees: each weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.`,
      `Desert herbs: each weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.`,
    ],
  });
  assert.equal(commonWords('tree', CLIMATES.MountainWoods), 'Mountain Woods trees');
  assert.equal(commonWords('herb', CLIMATES.Desert2), 'Desert 2 herbs');
});

test("a common table's shares by entry: its tier's share split by weight, Pine's where no tier-1 wood grows, and a herb's by its rarity's weight times its own", () => {
  const veins = sharesByKey('vein', REGIONAL_DEFAULTS.common.vein[MOUNTAIN]);
  assert.ok(Math.abs(/** @type {number} */ (veins.get('metal:gold')) - 5 / 60) < 1e-12);
  assert.ok(Math.abs(/** @type {number} */ (veins.get('metal:iron')) - 40 / 60) < 1e-12);
  const woods = sharesByKey('tree', REGIONAL_DEFAULTS.common.tree[CLIMATES.Rainforest]);
  assert.equal(woods.get('log:pine'), PINE_SHARE, 'Pine, though the table holds none');
  assert.ok(Math.abs(/** @type {number} */ (woods.get('log:teak')) - (1 - PINE_SHARE)) < 1e-12);
  assert.equal(sharesByKey('herb', REGIONAL_DEFAULTS.common.herb[MOUNTAIN]).get('plant 13'), 1 / 4, 'four Commons');
  assert.equal(sharesByKey('herb', REGIONAL_DEFAULTS.common.herb[CLIMATES.Swamp]).get('plant 783'), 8 / 248, 'Nightshade, Rare, beside six Commons');
  assert.equal(sharesByKey('vein', []).size, 0);
});

test("a draft chance keeps its start's exact number until its text changes; a new one reads its text", () => {
  assert.equal(draftChance({ chance: percentText(1 / 6), started: 1 / 6 }), 1 / 6);
  assert.equal(draftChance({ chance: '16.667', started: 1 / 3 }), 0.16667, 'its text, once changed');
  assert.equal(draftChance({ chance: '5', started: null }), 0.05);
  assert.equal(draftChance({ chance: 'x', started: null }), null);
});

test("an edit's faults: an Ore Surveyor's raise past 1 to the most, and once a region a chance that is no percent, a herb's weight out of bounds and a herb twice at one rarity", () => {
  const draft = draftOf(REGIONAL_DEFAULTS);
  draft.surveyor = '5';
  draftIn(draft, WAYREST)[0].chance = '150';
  const wayrestHerb = draftIn(draft, WAYREST).find((/** @type {any} */ resource) => resource.kind === 'herb');
  draftIn(draft, WAYREST).push({ ...wayrestHerb, climates: [] });
  draftIn(draft, MORROWIND)[0].chance = 'x';
  draftIn(draft, MORROWIND)[1].chance = '';
  draftIn(draft, MORROWIND).find((/** @type {any} */ resource) => resource.kind === 'herb').weight = String(COMMON_WEIGHT_MOST + 1);
  assert.deepEqual(tablesOfDraft(draft, SURVEYOR_MULT_MOST), {
    faults: [
      `The Ore Surveyor's raise must be from 1 to ${SURVEYOR_MULT_MOST}.`,
      'Wayrest: each chance must be a percent from 0 to 100.',
      'Wayrest: a herb is listed twice at one rarity.',
      'Morrowind (past the Bay): each chance must be a percent from 0 to 100.',
      `Morrowind (past the Bay): each herb's weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.`,
    ],
  });
  const twoRarities = draftOf(REGIONAL_DEFAULTS);
  draftIn(twoRarities, WAYREST).push({ ...draftIn(twoRarities, WAYREST).find((/** @type {any} */ resource) => resource.kind === 'herb' && resource.tier === 1), tier: 5 });
  assert.ok(regionalTablesToSave(tablesOfDraft(twoRarities, SURVEYOR_MULT_MOST).tables), 'one herb at two rarities is two rows');
  for (const surveyor of ['', ' ', '0.5', 'two']) assert.ok(tablesOfDraft({ ...draftOf(REGIONAL_DEFAULTS), surveyor }, SURVEYOR_MULT_MOST).faults, JSON.stringify(surveyor));
  const fine = tablesOfDraft({ ...draftOf(REGIONAL_DEFAULTS), surveyor: ` ${SURVEYOR_MULT_MOST} ` }, SURVEYOR_MULT_MOST).tables;
  assert.equal(fine?.surveyor, SURVEYOR_MULT_MOST);
});

test('one resource across every region: how many regions hold it, at which chances, on which climates, in words', () => {
  const draft = ebonyInThree();
  assert.deepEqual(resourceAcross(draft, 'ore:ebony'), {
    key: 'ore:ebony',
    regions: 3,
    amounts: [{ amount: '5', count: 2 }, { amount: '2.5', count: 1 }],
    climates: [MOUNTAIN],
    climatesAlike: false,
  });
  assert.equal(acrossWords(resourceAcross(draft, ROSE)), 'In 1 region, at weight x0.333 in 1. On Desert in each.');
  assert.equal(acrossWords(resourceAcross(draft, 'ore:ebony')), 'In 3 regions, at 5% in 2, 2.5% in 1. Its climates differ by region. Each has Mountain.');
  assert.equal(acrossWords(resourceAcross(draft, 'log:teak')), 'In 1 region, at 10% in 1. On Woodlands in each.');
  assert.deepEqual(resourceAcross(draft, 'ore:orichalcum'), { key: 'ore:orichalcum', regions: 0, amounts: [], climates: [], climatesAlike: true });
  assert.equal(acrossWords(resourceAcross(draft, 'ore:orichalcum')), 'No region holds it.');
  draftHeld(draft, WAYREST, 'ore:ebony').climates = [DESERT];
  assert.equal(acrossWords(resourceAcross(draft, 'ore:ebony')).endsWith('Its climates differ by region. No climate is in all.'), true);
  draftHeld(draft, WAYREST, 'ore:ebony').climates = [];
  draftHeld(draft, SENTINEL, 'ore:ebony').climates = [];
  draftHeld(draft, MORROWIND, 'ore:ebony').climates = [];
  assert.equal(acrossWords(resourceAcross(draft, 'ore:ebony')).endsWith('On no climate in each.'), true);
  assert.equal(regionsWords(1), '1 region');
  assert.equal(regionsWords(71), '71 regions');
  assert.equal(acrossDoneWords('Taken out of', 3, 'None.'), 'Taken out of 3 regions. Save to keep it.');
  assert.equal(acrossDoneWords('Added to', 1, 'None.'), 'Added to 1 region. Save to keep it.');
  assert.equal(acrossDoneWords('Added to', 0, 'None.'), 'None.');
  const choices = resourceChoices(gatherChoices());
  assert.equal(choiceWords(/** @type {any} */ (choices.find((choice) => choice.key === 'ore:ebony'))), 'Ebony Ore (tier 6)');
  assert.equal(choiceWords(/** @type {any} */ (choices.find((choice) => choice.key === ROSE))), 'White Rose (Uncommon)');
  // the panel offers each herb at its land's rarity, and at every other one a region holds it at
  const offered = acrossChoices(gatherChoices(), draftOf(REGIONAL_DEFAULTS));
  assert.deepEqual(offered.filter((choice) => choice.kind === 'herb' && choice.herb === 13).map((choice) => choice.key), ['plant 13 at 1', 'plant 13 at 2']);
  assert.equal(new Set(offered.map((choice) => choice.key)).size, offered.length, 'each once');
  assert.deepEqual(offered.filter((choice) => choice.kind !== 'herb'), choices.filter((choice) => choice.kind !== 'herb'), 'the ores and woods as the choices list them');
});

test('the filter by name: a resource shows where its name holds the words, case aside; the regions that hold one in map order, and how many in words', () => {
  const draft = ebonyInThree();
  /** A resource by name, as the tab names it. @param {any} resource */
  const nameOf = (resource) => (resource.kind === 'herb' ? 'White Rose' : resource.material === 'ore:ebony' ? 'Ebony Ore' : 'Teak Log');
  assert.deepEqual([nameShown('White Rose', 'rose'), nameShown('White Rose', ' ROSE '), nameShown('Ebony Ore', 'rose'), nameShown('Ebony Ore', '')], [true, true, false, true]);
  assert.deepEqual(regionsShown(draft, 'ebony', nameOf), draft.regions.map((/** @type {any} */ home) => home.region).filter((/** @type {number} */ region) => [SENTINEL, WAYREST, MORROWIND].includes(region)), 'in map order');
  assert.deepEqual(regionsShown(draft, 'Rose', nameOf), [MORROWIND]);
  assert.deepEqual(regionsShown(draft, 'mithril', nameOf), []);
  assert.equal(regionsShown(draft, '  ', nameOf).length, 3, 'blank words hold every name: each region that holds anything');
  assert.deepEqual([shownWords(3, 'ebony'), shownWords(1, 'rose'), shownWords(0, 'mithril'), shownWords(71, ' ')], ['3 regions hold a match.', '1 region holds a match.', 'No region holds a match.', '']);
});

test('each region that holds a resource, as the edit stands: its name, and its climates and chance for its hint', () => {
  const draft = ebonyInThree();
  const inMapOrder = [SENTINEL, WAYREST, MORROWIND].sort((first, second) => first - second);
  const holders = acrossHolders(draft, 'ore:ebony');
  assert.deepEqual(holders.map((holder) => holder.region), inMapOrder, 'in map order');
  assert.deepEqual(holders.find((holder) => holder.region === MORROWIND), {
    region: MORROWIND,
    name: 'Morrowind (past the Bay)',
    hint: 'Climates: Mountain, Woodlands. Chance: 2.5% (1 in 40).',
  });
  assert.equal(holders.find((holder) => holder.region === WAYREST)?.hint, 'Climates: Mountain. Chance: 5% (1 in 20).');
  assert.deepEqual(acrossHolders(draft, 'log:teak').map((holder) => holder.name), ['Morrowind (past the Bay)'], 'only the regions that hold it');
  assert.deepEqual(acrossHolders(draft, 'ore:orichalcum'), []);
  assert.deepEqual(acrossHolders(draft, ROSE).map((holder) => holder.hint), ['Climates: Desert. Weight: x0.333.'], 'a herb by its weight');
  draftHeld(draft, MORROWIND, ROSE).weight = 'x';
  assert.deepEqual(acrossHolders(draft, ROSE).map((holder) => holder.hint), ['Climates: Desert. Weight: not a number yet.']);
  draftHeld(draft, WAYREST, 'ore:ebony').chance = '0';
  draftHeld(draft, WAYREST, 'ore:ebony').climates = [];
  draftHeld(draft, SENTINEL, 'ore:ebony').chance = '5x';
  const edited = acrossHolders(draft, 'ore:ebony');
  assert.equal(edited.find((holder) => holder.region === WAYREST)?.hint, 'Climates: none. Chance: never.', 'an edit in a region, before any save');
  assert.equal(edited.find((holder) => holder.region === SENTINEL)?.hint, 'Climates: Mountain. Chance: not a percent yet.');
  const moved = /** @type {any} */ (acrossClimates(acrossChance(ebonyInThree(), 'ore:ebony', '4').draft, 'ore:ebony', [DESERT])).draft;
  assert.ok(acrossHolders(moved, 'ore:ebony').every((holder) => holder.hint === 'Climates: Desert. Chance: 4% (1 in 25).'), 'an edit across every region');
  assert.deepEqual(acrossHolders(acrossTakeOut(moved, 'ore:ebony').draft, 'ore:ebony'), [], 'taken out everywhere');
});

test("one resource's chance set or scaled in every region that holds it: nothing else moved, the edit it started from untouched, a scale kept exact", () => {
  const draft = ebonyInThree();
  const untouched = structuredClone(draft);
  const set = /** @type {any} */ (acrossChance(draft, 'ore:ebony', ' 4 '));
  assert.equal(set.count, 3);
  assert.deepEqual([SENTINEL, WAYREST, MORROWIND].map((region) => draftChance(draftHeld(set.draft, region, 'ore:ebony'))), [0.04, 0.04, 0.04]);
  assert.deepEqual(draft, untouched, 'the edit it started from');
  assert.deepEqual(draftIn(set.draft, MORROWIND).map(resourceKey), ['log:teak', 'ore:ebony', ROSE], 'its place in the list kept');
  assert.equal(draftHeld(set.draft, MORROWIND, 'log:teak').chance, '10', 'another resource');
  draftHeld(set.draft, MORROWIND, 'ore:ebony').climates.push(DESERT);
  assert.deepEqual(draft, untouched, 'the new edit holds its own climate lists');
  assert.deepEqual(tablesChanges(tablesOfDraft(draft, SURVEYOR_MULT_MOST).tables, tablesOfDraft(acrossChance(draft, 'ore:ebony', '4').draft, SURVEYOR_MULT_MOST).tables, NAMES), [
    'Sentinel, [ore:ebony]: chance 5% (1 in 20) to 4% (1 in 25).',
    'Wayrest, [ore:ebony]: chance 5% (1 in 20) to 4% (1 in 25).',
    'Morrowind (past the Bay), [ore:ebony]: chance 2.5% (1 in 40) to 4% (1 in 25).',
  ]);
  for (const bad of ['', '150', '-1', 'x']) assert.deepEqual(acrossChance(draft, 'ore:ebony', bad), { fault: 'The spawn chance must be a percent from 0 to 100.' }, JSON.stringify(bad));
  assert.equal(/** @type {any} */ (acrossChance(draft, 'ore:orichalcum', '4')).count, 0, 'no region holds it');

  const doubled = /** @type {any} */ (acrossScale(draft, 'ore:ebony', '2'));
  assert.equal(doubled.count, 3);
  assert.deepEqual([SENTINEL, MORROWIND].map((region) => draftChance(draftHeld(doubled.draft, region, 'ore:ebony'))), [0.1, 0.05], 'the main source still twice the lesser');
  assert.deepEqual(draft, untouched);
  const twoThirds = /** @type {any} */ (acrossScale(draft, ROSE, '2'));
  assert.equal(draftHeld(twoThirds.draft, MORROWIND, ROSE).weight, '0.667', 'a herb\'s weight scaled: its field shows three decimals');
  assert.equal(heldIn(tablesOfDraft(twoThirds.draft, SURVEYOR_MULT_MOST).tables, MORROWIND).at(-1).weight, 2 / 3, 'two thirds saved as two thirds, not its text');
  assert.equal(draftChance(draftHeld(acrossScale(draft, 'ore:ebony', '0').draft, WAYREST, 'ore:ebony')), 0, 'scaled to nothing');
  assert.deepEqual(acrossScale(draft, ROSE, '301'), { fault: `That puts it past x${COMMON_WEIGHT_MOST} in 1 region.` });
  assert.deepEqual(acrossScale(draft, ROSE, '0'), { fault: 'Scale a weight by a number above 0.' }, 'a herb is never weighed nothing');
  const weighed = /** @type {any} */ (acrossWeight(draft, ROSE, ' 2 '));
  assert.deepEqual([weighed.count, draftHeld(weighed.draft, MORROWIND, ROSE).weight], [1, '2']);
  for (const bad of ['0', '', 'x', String(COMMON_WEIGHT_MOST + 1)]) assert.deepEqual(acrossWeight(draft, ROSE, bad), { fault: `A herb\'s weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.` }, JSON.stringify(bad));
  assert.deepEqual(acrossScale(draft, 'ore:ebony', '25'), { fault: 'That puts it past 100% in 2 regions.' });
  assert.ok(/** @type {any} */ (acrossScale(draft, 'ore:ebony', '20')).draft, 'exactly 100%');
  for (const bad of ['', ' ', '-1', 'two', 'Infinity']) assert.deepEqual(acrossScale(draft, 'ore:ebony', bad), { fault: 'Scale by a number of 0 or more.' }, JSON.stringify(bad));
  const typo = ebonyInThree();
  draftHeld(typo, WAYREST, 'ore:ebony').chance = '5x';
  assert.deepEqual(acrossScale(typo, 'ore:ebony', '2'), { fault: 'A region holds it at a chance that is no percent. Fix that region first.' });
  draftHeld(typo, MORROWIND, ROSE).weight = 'heavy';
  assert.deepEqual(acrossScale(typo, ROSE, '2'), { fault: 'A region holds it at a weight that is no number. Fix that region first.' });
});

test('one resource\'s climates set, added where missing and taken out, across every region: each region its own lists; the tables saved are ones the service takes', () => {
  const draft = ebonyInThree();
  const untouched = structuredClone(draft);
  const climates = [WOODLANDS];
  const moved = /** @type {any} */ (acrossClimates(draft, 'ore:ebony', climates));
  assert.equal(moved.count, 3);
  assert.deepEqual([SENTINEL, WAYREST, MORROWIND].map((region) => draftHeld(moved.draft, region, 'ore:ebony').climates), [[WOODLANDS], [WOODLANDS], [WOODLANDS]]);
  assert.deepEqual(draftHeld(moved.draft, MORROWIND, ROSE).climates, [DESERT], 'another resource');
  climates.push(DESERT);
  draftHeld(moved.draft, WAYREST, 'ore:ebony').climates.push(MOUNTAIN);
  assert.deepEqual(draftHeld(moved.draft, SENTINEL, 'ore:ebony').climates, [WOODLANDS], 'no list shared with the panel or another region');
  assert.deepEqual(draft, untouched);

  const ebony = /** @type {any} */ (resourceChoices(gatherChoices()).find((choice) => choice.key === 'ore:ebony'));
  const added = /** @type {any} */ (acrossAdd(draft, ebony, '1.5', [MOUNTAIN]));
  assert.equal(added.count, REGION_CHOICES.length - 3, 'every region without it');
  assert.deepEqual(draftHeld(added.draft, 0, 'ore:ebony'), { kind: 'vein', material: 'ore:ebony', chance: '1.5', started: null, climates: [MOUNTAIN] });
  assert.equal(draftHeld(added.draft, WAYREST, 'ore:ebony').chance, '5', 'a region that held it keeps its own');
  draftHeld(added.draft, 0, 'ore:ebony').climates.push(DESERT);
  assert.deepEqual(draftHeld(added.draft, 1, 'ore:ebony').climates, [MOUNTAIN], 'each region its own list');
  assert.deepEqual(draft, untouched);
  const made = /** @type {any} */ (tablesOfDraft(added.draft, SURVEYOR_MULT_MOST).tables);
  assert.equal(made.regions.length, REGION_CHOICES.length);
  assert.ok(regionalTablesOf(made), 'every region a resource added to is one the service takes');
  assert.equal(/** @type {any} */ (acrossAdd(added.draft, ebony, '1.5', [MOUNTAIN])).count, 0, 'every region holds it already');
  assert.deepEqual(acrossAdd(draft, ebony, '', [MOUNTAIN]), { fault: 'The spawn chance must be a percent from 0 to 100.' });
  const rose = /** @type {any} */ (resourceChoices(gatherChoices()).find((choice) => choice.key === ROSE));
  const roses = /** @type {any} */ (acrossAdd(draft, rose, '2', [WOODLANDS]));
  assert.equal(roses.count, REGION_CHOICES.length - 1, 'every region but Morrowind');
  assert.deepEqual(draftHeld(roses.draft, 0, ROSE), { kind: 'herb', herb: 22, tier: 2, weight: '2', started: null, climates: [WOODLANDS] });
  assert.ok(regionalTablesToSave(tablesOfDraft(roses.draft, SURVEYOR_MULT_MOST).tables), 'a herb added everywhere is one the service takes');
  assert.deepEqual(acrossAdd(draft, rose, '0', []), { fault: `A herb\'s weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.` });

  const taken = /** @type {any} */ (acrossTakeOut(draft, 'ore:ebony'));
  assert.equal(taken.count, 3);
  assert.equal(resourceAcross(taken.draft, 'ore:ebony').regions, 0);
  assert.deepEqual(draftIn(taken.draft, MORROWIND).map(resourceKey), ['log:teak', ROSE]);
  assert.deepEqual(tablesOfDraft(taken.draft, SURVEYOR_MULT_MOST).tables?.regions.map((home) => home.region), [MORROWIND], 'regions emptied left out of the save');
  assert.deepEqual(draft, untouched);
  assert.equal(/** @type {any} */ (acrossTakeOut(draft, 'ore:orichalcum')).count, 0);
});

test("a region's section words: its resources counted by kind; an ore at its tier's chance at a main source or more marked so", () => {
  assert.equal(regionCountWords([]), 'None');
  assert.equal(regionCountWords([{ kind: 'vein' }, { kind: 'herb' }, { kind: 'vein' }]), '2 ores, 1 herb');
  assert.equal(regionCountWords([{ kind: 'tree' }]), '1 tree');
  const ebony = { kind: 'vein', tier: 6 };
  assert.equal(isMainSource(ebony, REGIONAL_TIER_CHANCE[6], REGIONAL_TIER_CHANCE), true);
  assert.equal(isMainSource(ebony, REGIONAL_TIER_CHANCE[6] / 2, REGIONAL_TIER_CHANCE), false, 'a lesser source');
  assert.equal(isMainSource(ebony, null, REGIONAL_TIER_CHANCE), false, 'no chance yet');
  assert.equal(isMainSource({ kind: 'tree', tier: 6 }, 1, REGIONAL_TIER_CHANCE), false, 'a wood is no Motherlode');
  assert.equal(isMainSource({ kind: 'herb' }, 1, REGIONAL_TIER_CHANCE), false);
});

test('what an edit changes, one line a change in map order: the raise, a resource added, its chance and climates or a herb\'s weight moved, one taken out, past the Bay too', () => {
  const before = asSaved(REGIONAL_DEFAULTS);
  const after = asSaved(REGIONAL_DEFAULTS);
  after.surveyor = 3;
  const wayrestHerb = heldIn(after, WAYREST).find((/** @type {any} */ resource) => resource.kind === 'herb');
  wayrestHerb.weight = 2;
  heldIn(after, WAYREST).push(oreAt('ore:ebony', 0.05, [MOUNTAIN, WOODLANDS]), woodAt('log:teak', 0, []), herbAt(786, 5, 0.5, [MOUNTAIN]));
  const ebony = heldIn(after, MORROWIND).find((/** @type {any} */ resource) => resource.material === 'ore:ebony');
  ebony.chance = 0.05;
  ebony.climates = [...ebony.climates.filter((/** @type {number} */ climate) => climate !== MOUNTAIN), WOODLANDS];
  after.regions.find((/** @type {any} */ home) => home.region === MORROWIND).resources = heldIn(after, MORROWIND).filter((/** @type {any} */ resource) => resource.kind !== 'herb');
  const natives = heldIn(before, MORROWIND).filter((/** @type {any} */ resource) => resource.kind === 'herb');
  after.regions = after.regions.filter((/** @type {any} */ home) => home.region !== 0);
  const dropped = heldIn(before, 0);
  /** A resource as a line names it: a herb with its rarity. @param {any} resource */
  const named = (resource) => (resource.kind === 'herb' ? `${NAMES.herb(resource.herb)} (${rarityWords(resource.tier)})` : NAMES.material(resource.material));
  assert.deepEqual(tablesChanges(before, after, NAMES), [
    "The Ore Surveyor's raise: x2 to x3.",
    ...dropped.map((/** @type {any} */ resource) => `${regionWords(0)}, ${named(resource)}: taken out.`),
    `Wayrest, ${named(wayrestHerb)}: weight x1 to x2.`,
    'Wayrest, [ore:ebony]: added at 5% (1 in 20) on Mountain, Woodlands.',
    'Wayrest, [log:teak]: added at 0% on no climate.',
    'Wayrest, [plant 786] (Fabled): added at Fabled, weight x0.5 on Mountain.',
    'Morrowind (past the Bay), [ore:ebony]: chance 2.5% (1 in 40) to 5% (1 in 20); climates + Woodlands, - Mountain.',
    ...natives.map((/** @type {any} */ resource) => `Morrowind (past the Bay), ${named(resource)}: taken out.`),
  ]);
});

test('the change log: each version saved by whom, and whether it is in force, waits or came before; what is in force in words', () => {
  const log = [
    { v: 3, from: NOW_MS + 1_800_000, savedAt: NOW_SECONDS - 60, savedBy: 'Ada', note: 'Next' },
    { v: 2, from: NOW_MS - 1_800_000, savedAt: NOW_SECONDS - 3600, savedBy: 'Ada', note: 'Now' },
    { v: 1, from: NOW_MS - 7_200_000, savedAt: NOW_SECONDS - 9000, savedBy: 'Sela', note: 'Before' },
  ];
  assert.deepEqual(logRows(log, NOW_MS, 2, when).map((row) => [row.v, row.title, row.state, row.stateWords, row.saved, row.note]), [
    [3, 'Version 3', 'waiting', `Comes in force t${NOW_SECONDS + 1800}`, `Saved t${NOW_SECONDS - 60} by Ada`, 'Next'],
    [2, 'Version 2', 'in-force', 'In force now', `Saved t${NOW_SECONDS - 3600} by Ada`, 'Now'],
    [1, 'Version 1', 'earlier', 'Came before', `Saved t${NOW_SECONDS - 9000} by Sela`, 'Before'],
  ]);
  assert.equal(forceWords({ inForce: 2, log, nowMs: NOW_MS }, when), `Version 2 is in force. Version 3 comes in force t${NOW_SECONDS + 1800}.`);
  assert.equal(forceWords({ inForce: null, log: [], nowMs: NOW_MS }, when), "The code's own tables are in force.");
  assert.equal(logRows(log, NOW_MS, null, when)[1].state, 'earlier', 'a version the code no longer takes is never in force');
  assert.equal(savedWords({ v: 4, from: NOW_MS + 3_600_000 }, when), `Saved as version 4. It comes in force t${NOW_SECONDS + 3600}, and each pixel takes it at its next roll.`);
});

test("the tab's refusals in words, and every other one as the page says it", () => {
  for (const error of ['gather-tables-bad', 'gather-tables-same', 'no-gather-version', 'staff-note']) {
    assert.notEqual(gatherRefusalWords(error), refusalWords(error), error);
  }
  assert.equal(gatherRefusalWords('staff-grant'), refusalWords('staff-grant'));
});

test('the made-up answers: tables the code would take, a log with one in force and one waiting, a version and a save', () => {
  const read = actionsMockAnswer('/v1/staff/gather-tables', {}, NOW_MS);
  assert.equal(read.ok, true);
  const data = read.data;
  assert.ok(regionalTablesOf(data.defaults) && regionalTablesOf(data.latest.tables), 'tables the code takes');
  assert.deepEqual(asSaved(regionalTablesOf(data.defaults)?.common), asSaved(REGIONAL_DEFAULTS.common), "the code's own common tables");
  for (const choice of data.choices.commonMaterials) assert.ok(gatherChoices().commonMaterials.some((real) => real.material === choice.material && real.tier === choice.tier && real.name === choice.name), choice.material);
  for (const choice of data.choices.herbs) assert.ok(gatherChoices().herbs.some((real) => real.herb === choice.herb && real.rarity === choice.rarity && real.name === choice.name), `plant ${choice.herb}`);
  assert.ok(data.defaults.regions.some((/** @type {any} */ home) => home.region >= BAY_REGION_COUNT), 'a region past the Bay');
  assert.deepEqual(Object.keys(data.mainChances), ['4', '5', '6'], "each tier's chance at a main source");
  assert.deepEqual(logRows(data.log, data.nowMs, data.inForce, when).map((row) => row.state), ['waiting', 'in-force', 'earlier']);
  for (const choice of resourceChoices(data.choices)) {
    const resource = choice.kind === 'herb' ? herbAt(choice.herb, choice.tier, 1, []) : { ...newResource(choice), chance: 0 };
    assert.ok(regionalTablesToSave({ surveyor: 2, regions: [{ region: WAYREST, resources: [resource] }] }), choice.key);
  }
  assert.ok(data.saveFrom > data.nowMs);
  const version = actionsMockAnswer('/v1/staff/gather-tables/version', { v: 2 }, NOW_MS).data;
  assert.equal(version.accepted, true);
  assert.ok(tablesChanges(data.latest.tables, version.tables, NAMES).includes('Mountain ores, [metal:gold]: weight x0.5 to x1.'), 'version 2 differs from the newest, its common tables too');
  assert.deepEqual(actionsMockAnswer('/v1/staff/gather-tables/save', { tables: data.defaults, note: 'x' }, NOW_MS).data, gatherTablesMockData('/v1/staff/gather-tables/save', {}, NOW_SECONDS));
  assert.equal(gatherTablesMockData('/v1/staff/bestiary', {}, NOW_SECONDS), null, 'another tab\'s route');
});
