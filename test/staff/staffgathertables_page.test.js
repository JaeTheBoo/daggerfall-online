// @ts-check
// The staff page's Gathering tab: its view models (staff/app/gatherTablesModel.js) - an edit of the regional tables and
// the tables it saves, the lines that say what it changes, the change log's rows and the version in force in words,
// regions in the Bay and past it - and its made-up answers (staff/app/gatherTablesMock.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  GATHER_TIERS, CLIMATE_CHOICES, REGION_CHOICES, regionWords, climateWords, percentText, chanceWords, chanceOfPercent,
  draftOf, tablesOfDraft, tablesChanges, logRows, forceWords, savedWords, gatherRefusalWords,
} from '../../staff/app/gatherTablesModel.js';
import { gatherTablesMockData } from '../../staff/app/gatherTablesMock.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { refusalWords } from '../../staff/app/actionsModel.js';
import { REGIONAL_DEFAULTS, SURVEYOR_MULT_MOST, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { CLIMATES, REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';

const NOW_SECONDS = 1_800_000_000;
const NOW_MS = NOW_SECONDS * 1000;
/** A time's words, plain enough to read in a test. @param {number} seconds */
const when = (seconds) => `t${seconds}`;
const WAYREST = 23;
const MORROWIND = 65;
const NAMES = Object.freeze({ material: (/** @type {string} */ key) => `[${key}]`, herb: (/** @type {number} */ herb) => `[plant ${herb}]` });

/** `tables` as JSON carries them, so an edit's lists may be changed. @param {unknown} tables */
const asSaved = (tables) => JSON.parse(JSON.stringify(tables));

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

test("an edit of the code's own tables saves them as they were, each chance's exact number kept; its lists are its own", () => {
  const draft = draftOf(REGIONAL_DEFAULTS);
  assert.deepEqual(draft.herbChance, percentText(REGIONAL_DEFAULTS.herbChance));
  const made = tablesOfDraft(draft, SURVEYOR_MULT_MOST);
  assert.equal(made.tables?.herbChance, REGIONAL_DEFAULTS.herbChance, 'a sixth stays a sixth');
  assert.deepEqual(regionalTablesOf(made.tables), REGIONAL_DEFAULTS, 'the same tables, each tier read off its material');
  assert.deepEqual(tablesChanges(REGIONAL_DEFAULTS, made.tables, NAMES), [], 'no change');
  draft.materials[0].full.push(MORROWIND + 1);
  draft.herbs[0].homes.length = 0;
  assert.ok(!REGIONAL_DEFAULTS.materials[0].full.includes(MORROWIND + 1) && REGIONAL_DEFAULTS.herbs[0].homes.length > 0, 'the start is untouched');
  const edited = tablesOfDraft(draft, SURVEYOR_MULT_MOST).tables;
  draft.materials[0].full.pop();
  assert.ok(edited?.materials[0].full.includes(MORROWIND + 1), 'the saved tables keep their own lists');
});

test("an edit's faults: a chance past 0 to 100, a Surveyor's raise past 1 to the most, a home herb's chance that is no number", () => {
  const draft = { ...draftOf(REGIONAL_DEFAULTS), chances: { 4: '150', 5: '5', 6: 'x' }, surveyor: '5', herbChance: '' };
  assert.deepEqual(tablesOfDraft(draft, SURVEYOR_MULT_MOST), {
    faults: [
      "Tier 4's chance must be a percent from 0 to 100.",
      "Tier 6's chance must be a percent from 0 to 100.",
      `The Surveyor's raise must be from 1 to ${SURVEYOR_MULT_MOST}.`,
      "The home herb's chance must be a percent from 0 to 100.",
    ],
  });
  for (const surveyor of ['', ' ', '0.5', 'two']) assert.ok(tablesOfDraft({ ...draftOf(REGIONAL_DEFAULTS), surveyor }, SURVEYOR_MULT_MOST).faults, JSON.stringify(surveyor));
  const fine = tablesOfDraft({ ...draftOf(REGIONAL_DEFAULTS), chances: { 4: '12.5', 5: '0', 6: '100' }, surveyor: ` ${SURVEYOR_MULT_MOST} ` }, SURVEYOR_MULT_MOST).tables;
  assert.deepEqual([fine?.chances, fine?.surveyor], [{ 4: 0.125, 5: 0, 6: 1 }, SURVEYOR_MULT_MOST]);
});

test('what an edit changes, one line a change: chances, the raise, materials and herbs added, taken out and moved, past the Bay too', () => {
  const before = asSaved(REGIONAL_DEFAULTS);
  const after = asSaved(REGIONAL_DEFAULTS);
  after.chances[6] = 0.05;
  after.surveyor = 3;
  after.herbChance = 0.25;
  const ebony = after.materials.find((/** @type {any} */ entry) => entry.material === 'ore:ebony');
  ebony.full = [...ebony.full.filter((/** @type {number} */ region) => region !== MORROWIND), WAYREST];
  ebony.climates = ebony.climates.filter((/** @type {number} */ climate) => climate !== CLIMATES.Mountain);
  after.materials = after.materials.filter((/** @type {any} */ entry) => entry.material !== 'log:ghostwood');
  after.materials.push({ material: 'log:teak', kind: 'tree', climates: [], full: [], half: [] });
  after.herbs[0].homes.push(MORROWIND);
  assert.deepEqual(tablesChanges(before, after, NAMES), [
    "Tier 6's chance: 2.5% (1 in 40) to 5% (1 in 20).",
    "The Surveyor's raise: x2 to x3.",
    `A home herb's chance: ${chanceWords(REGIONAL_DEFAULTS.herbChance)} to 25% (1 in 4).`,
    '[ore:ebony]: climates - Mountain; main sources + Wayrest, - Morrowind (past the Bay).',
    '[log:teak]: added.',
    '[log:ghostwood]: taken out.',
    `[plant ${REGIONAL_DEFAULTS.herbs[0].herb}]: homes + Morrowind (past the Bay).`,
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
  assert.ok(data.defaults.materials.some((/** @type {any} */ entry) => entry.full.some((/** @type {number} */ region) => region >= BAY_REGION_COUNT)), 'a home past the Bay');
  assert.deepEqual(logRows(data.log, data.nowMs, data.inForce, when).map((row) => row.state), ['waiting', 'in-force', 'earlier']);
  for (const entry of data.choices.materials) assert.ok(regionalTablesOf({ ...data.defaults, materials: [{ ...entry, climates: [], full: [], half: [] }] }), entry.material);
  assert.ok(data.saveFrom > data.nowMs);
  const version = actionsMockAnswer('/v1/staff/gather-tables/version', { v: 2 }, NOW_MS).data;
  assert.equal(version.accepted, true);
  assert.notDeepEqual(tablesChanges(data.latest.tables, version.tables, NAMES), [], 'version 2 differs from the newest');
  assert.deepEqual(actionsMockAnswer('/v1/staff/gather-tables/save', { tables: data.defaults, note: 'x' }, NOW_MS).data, gatherTablesMockData('/v1/staff/gather-tables/save', {}, NOW_SECONDS));
  assert.equal(gatherTablesMockData('/v1/staff/bestiary', {}, NOW_SECONDS), null, 'another tab\'s route');
  assert.deepEqual(GATHER_TIERS, [4, 5, 6]);
});
