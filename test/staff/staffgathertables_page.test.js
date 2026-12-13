// @ts-check
// The staff page's Gathering tab: its view models (staff/app/gatherTablesModel.js) - an edit of the regional tables,
// one section a region with each resource's chance and climates, the tables it saves, the lines that say what it
// changes, the change log's rows and the version in force in words, regions in the Bay and past it - and its made-up
// answers (staff/app/gatherTablesMock.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  RESOURCE_KINDS, CLIMATE_CHOICES, REGION_CHOICES, regionWords, climateWords, percentText, chanceWords, chanceOfPercent,
  resourceKey, resourceChoices, draftOf, newResource, draftChance, tablesOfDraft, regionCountWords, isMainSource,
  tablesChanges, logRows, forceWords, savedWords, gatherRefusalWords,
} from '../../staff/app/gatherTablesModel.js';
import { gatherTablesMockData } from '../../staff/app/gatherTablesMock.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { refusalWords } from '../../staff/app/actionsModel.js';
import { REGIONAL_DEFAULTS, REGIONAL_TIER_CHANCE, SURVEYOR_MULT_MOST, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { gatherChoices } from '../../server-account/src/staffGatherTables.js';
import { asSaved, oreAt, woodAt } from '../regionalTables.mjs';

const NOW_SECONDS = 1_800_000_000;
const NOW_MS = NOW_SECONDS * 1000;
/** A time's words, plain enough to read in a test. @param {number} seconds */
const when = (seconds) => `t${seconds}`;
const WAYREST = 23;
const MORROWIND = 65;
const NAMES = Object.freeze({ material: (/** @type {string} */ key) => `[${key}]`, herb: (/** @type {number} */ herb) => `[plant ${herb}]` });
const MOUNTAIN = CLIMATES.Mountain;
const WOODLANDS = CLIMATES.Woodlands;
/** The resources an edit holds in `region`. @param {any} draft @param {number} region */
const draftIn = (draft, region) => draft.regions.find((/** @type {any} */ home) => home.region === region).resources;
/** The resources saved tables hold in `region`. @param {any} tables @param {number} region */
const heldIn = (tables, region) => tables.regions.find((/** @type {any} */ home) => home.region === region).resources;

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

test("an edit of the code's own tables: every region a section in map order; saved as they were, each chance's exact number kept; its lists its own", () => {
  const draft = draftOf(REGIONAL_DEFAULTS);
  assert.deepEqual(draft.regions.map((home) => home.region), REGION_NAMES.map((_, region) => region), 'every region, in map order');
  const morrowind = draftIn(draft, MORROWIND);
  const roseAt = morrowind.find((/** @type {any} */ resource) => resource.kind === 'herb');
  assert.equal(roseAt.chance, percentText(1 / 6), 'a home herb\'s chance as a percent');
  const made = tablesOfDraft(draft, SURVEYOR_MULT_MOST);
  assert.equal(heldIn(made.tables, MORROWIND).find((/** @type {any} */ resource) => resource.kind === 'herb').chance, 1 / 6, 'a sixth stays a sixth');
  assert.deepEqual(regionalTablesOf(made.tables), REGIONAL_DEFAULTS, 'the same tables, each tier read off its material');
  assert.deepEqual(tablesChanges(REGIONAL_DEFAULTS, made.tables, NAMES), [], 'no change');
  morrowind[0].climates.push(WOODLANDS);
  morrowind.pop();
  const startMorrowind = heldIn(REGIONAL_DEFAULTS, MORROWIND);
  assert.ok(!startMorrowind[0].climates.includes(WOODLANDS) && startMorrowind.length === morrowind.length + 1, 'the start is untouched');
  const edited = tablesOfDraft(draft, SURVEYOR_MULT_MOST).tables;
  morrowind[0].climates.pop();
  assert.ok(heldIn(edited, MORROWIND)[0].climates.includes(WOODLANDS), 'the saved tables keep their own lists');
});

test('a resource added to a region: at no chance on no climate, its key and name from the choices; a region emptied is left out of the save', () => {
  const choices = resourceChoices(gatherChoices());
  const ebony = choices.find((choice) => choice.key === 'ore:ebony');
  const rose = choices.find((choice) => choice.key === 'plant 22');
  assert.deepEqual(ebony, { key: 'ore:ebony', kind: 'vein', material: 'ore:ebony', tier: 6, name: 'Ebony Ore' });
  assert.deepEqual(rose, { key: 'plant 22', kind: 'herb', herb: 22, name: 'White Rose' });
  assert.ok(choices.every((choice) => RESOURCE_KINDS.some(({ kind }) => kind === choice.kind)), 'every kind a section lists');
  const draft = draftOf(REGIONAL_DEFAULTS);
  const wayrest = draftIn(draft, WAYREST);
  wayrest.push(newResource(/** @type {any} */ (ebony)));
  assert.deepEqual(wayrest.at(-1), { kind: 'vein', material: 'ore:ebony', chance: '0', started: null, climates: [] });
  assert.equal(resourceKey(wayrest.at(-1)), 'ore:ebony');
  assert.equal(resourceKey(newResource(/** @type {any} */ (rose))), 'plant 22');
  wayrest.at(-1).chance = '2.5';
  wayrest.at(-1).climates.push(MOUNTAIN);
  draftIn(draft, MORROWIND).length = 0;
  const made = /** @type {any} */ (tablesOfDraft(draft, SURVEYOR_MULT_MOST).tables);
  assert.deepEqual(heldIn(made, WAYREST).at(-1), { kind: 'vein', material: 'ore:ebony', chance: 0.025, climates: [MOUNTAIN] });
  assert.ok(!made.regions.some((/** @type {any} */ home) => home.region === MORROWIND), 'Morrowind holds nothing: left out');
  assert.ok(regionalTablesOf(made), 'tables the service takes');
});

test("a draft chance keeps its start's exact number until its text changes; a new one reads its text", () => {
  assert.equal(draftChance({ chance: percentText(1 / 6), started: 1 / 6 }), 1 / 6);
  assert.equal(draftChance({ chance: '16.667', started: 1 / 3 }), 0.16667, 'its text, once changed');
  assert.equal(draftChance({ chance: '5', started: null }), 0.05);
  assert.equal(draftChance({ chance: 'x', started: null }), null);
});

test("an edit's faults: a Surveyor's raise past 1 to the most, and once a region a chance that is no percent", () => {
  const draft = draftOf(REGIONAL_DEFAULTS);
  draft.surveyor = '5';
  draftIn(draft, WAYREST)[0].chance = '150';
  draftIn(draft, MORROWIND)[0].chance = 'x';
  draftIn(draft, MORROWIND)[1].chance = '';
  assert.deepEqual(tablesOfDraft(draft, SURVEYOR_MULT_MOST), {
    faults: [
      `The Surveyor's raise must be from 1 to ${SURVEYOR_MULT_MOST}.`,
      'Wayrest: each chance must be a percent from 0 to 100.',
      'Morrowind (past the Bay): each chance must be a percent from 0 to 100.',
    ],
  });
  for (const surveyor of ['', ' ', '0.5', 'two']) assert.ok(tablesOfDraft({ ...draftOf(REGIONAL_DEFAULTS), surveyor }, SURVEYOR_MULT_MOST).faults, JSON.stringify(surveyor));
  const fine = tablesOfDraft({ ...draftOf(REGIONAL_DEFAULTS), surveyor: ` ${SURVEYOR_MULT_MOST} ` }, SURVEYOR_MULT_MOST).tables;
  assert.equal(fine?.surveyor, SURVEYOR_MULT_MOST);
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

test('what an edit changes, one line a change in map order: the raise, a resource added, its chance and climates moved, one taken out, past the Bay too', () => {
  const before = asSaved(REGIONAL_DEFAULTS);
  const after = asSaved(REGIONAL_DEFAULTS);
  after.surveyor = 3;
  heldIn(after, WAYREST).push(oreAt('ore:ebony', 0.05, [MOUNTAIN, WOODLANDS]), woodAt('log:teak', 0, []));
  const ebony = heldIn(after, MORROWIND).find((/** @type {any} */ resource) => resource.material === 'ore:ebony');
  ebony.chance = 0.05;
  ebony.climates = [...ebony.climates.filter((/** @type {number} */ climate) => climate !== MOUNTAIN), WOODLANDS];
  after.regions.find((/** @type {any} */ home) => home.region === MORROWIND).resources = heldIn(after, MORROWIND).filter((/** @type {any} */ resource) => resource.kind !== 'herb');
  const rose = heldIn(before, MORROWIND).find((/** @type {any} */ resource) => resource.kind === 'herb');
  after.regions = after.regions.filter((/** @type {any} */ home) => home.region !== 0);
  const dropped = heldIn(before, 0);
  assert.deepEqual(tablesChanges(before, after, NAMES), [
    "The Surveyor's raise: x2 to x3.",
    ...dropped.map((/** @type {any} */ resource) => `${regionWords(0)}, ${resource.kind === 'herb' ? NAMES.herb(resource.herb) : NAMES.material(resource.material)}: taken out.`),
    'Wayrest, [ore:ebony]: added at 5% (1 in 20) on Mountain, Woodlands.',
    'Wayrest, [log:teak]: added at 0% on no climate.',
    'Morrowind (past the Bay), [ore:ebony]: chance 2.5% (1 in 40) to 5% (1 in 20); climates + Woodlands, - Mountain.',
    `Morrowind (past the Bay), [plant ${rose.herb}]: taken out.`,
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
  assert.ok(data.defaults.regions.some((/** @type {any} */ home) => home.region >= BAY_REGION_COUNT), 'a region past the Bay');
  assert.deepEqual(Object.keys(data.mainChances), ['4', '5', '6'], "each tier's chance at a main source");
  assert.deepEqual(logRows(data.log, data.nowMs, data.inForce, when).map((row) => row.state), ['waiting', 'in-force', 'earlier']);
  for (const choice of resourceChoices(data.choices)) {
    const resource = { ...newResource(choice), chance: 0 };
    assert.ok(regionalTablesOf({ surveyor: 2, regions: [{ region: WAYREST, resources: [resource] }] }), choice.key);
  }
  assert.ok(data.saveFrom > data.nowMs);
  const version = actionsMockAnswer('/v1/staff/gather-tables/version', { v: 2 }, NOW_MS).data;
  assert.equal(version.accepted, true);
  assert.notDeepEqual(tablesChanges(data.latest.tables, version.tables, NAMES), [], 'version 2 differs from the newest');
  assert.deepEqual(actionsMockAnswer('/v1/staff/gather-tables/save', { tables: data.defaults, note: 'x' }, NOW_MS).data, gatherTablesMockData('/v1/staff/gather-tables/save', {}, NOW_SECONDS));
  assert.equal(gatherTablesMockData('/v1/staff/bestiary', {}, NOW_SECONDS), null, 'another tab\'s route');
});
