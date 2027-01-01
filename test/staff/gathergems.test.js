// @ts-check
// The Gathering tab's gem table (staff/app/gatherGemModel.js): an edit of how many gem veins a square of each climate
// stands, a dungeon's chance of its own vein, each region's gems and its Amber Trees; the table it saves, held to the
// law's own bounds (src/net/gemTables.js gemTablesOf); the lines that say what it changes; and a region's gems as the
// world map lists them (gatherMapModel.js), in the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  amberShareWords,
  draftGemsOf,
  freeGems,
  gemChanges,
  gemRegionWords,
  gemShareWords,
  gemsOfDraft,
  gemsOfTables,
  newAmber,
  newGem,
} from '../../staff/app/gatherGemModel.js';
import { draftGems, gemTableRows } from '../../staff/app/gatherMapModel.js';
import { draftOf, tablesChanges, tablesOfDraft } from '../../staff/app/gatherTablesModel.js';
import { gatherTablesMockData } from '../../staff/app/gatherTablesMock.js';
import { CLIMATES, REGION_NAMES } from '../../src/formats/mapsTables.js';
import {
  GEM_CLIMATES,
  GEM_COUNT_MOST,
  GEM_DEFAULTS,
  GEM_WEIGHT_MOST,
  VEIN_GEM_KINDS,
  gemTablesOf,
} from '../../src/net/gemTables.js';
import { REGIONAL_DEFAULTS, SURVEYOR_MULT_MOST, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { asSaved } from '../regionalTables.mjs';

const WAYREST = REGION_NAMES.indexOf('Wayrest');
const MORROWIND = 65;
const { Mountain: MOUNTAIN, Woodlands: WOODLANDS, Desert: DESERT } = CLIMATES;
const NAMES = Object.freeze({ material: String, herb: String });

/** Ruby and Diamond in Morrowind, and Amber Trees in Wayrest. */
const TABLE = Object.freeze({
  counts: Object.fromEntries(GEM_CLIMATES.map((climate) => [climate, climate === MOUNTAIN ? 1.5 : 0.5])),
  dungeon: 0.0625,
  regions: [
    { region: WAYREST, gems: [], amber: { share: 0.125, climates: [WOODLANDS] } },
    {
      region: MORROWIND,
      gems: [
        { gem: 'ruby', weight: 1 / 3, climates: [MOUNTAIN, DESERT] },
        { gem: 'diamond', weight: 1, climates: [MOUNTAIN] },
      ],
      amber: null,
    },
  ],
});
/** The section an edit holds for `region`. @param {any} draft @param {number} region */
const sectionOf = (draft, region) => draft.regions.find((/** @type {any} */ home) => home.region === region);

test('an edit with nothing changed saves the gem table it started from, to the last digit, and says no change', () => {
  for (const gems of [TABLE, asSaved(GEM_DEFAULTS)]) {
    const { gems: saved, faults } = gemsOfDraft(draftGemsOf(gems));
    assert.deepEqual(faults, []);
    assert.deepEqual(asSaved(gemTablesOf(saved)), asSaved(gemTablesOf(gems)), 'a weight of a third stays a third');
    assert.deepEqual(gemChanges(gems, saved), []);
  }
  const draft = draftGemsOf(TABLE);
  assert.equal(draft.regions.length, REGION_NAMES.length, 'a section for every region, one with no gem too');
  sectionOf(draft, MORROWIND).gems[0].climates.push(WOODLANDS);
  assert.deepEqual(TABLE.regions[1].gems[0].climates, [MOUNTAIN, DESERT], 'the table it started from is untouched');
});

test("a version saved before gems had a table edits and compares by the code's own", () => {
  const old = asSaved({ surveyor: 2, regions: [], common: REGIONAL_DEFAULTS.common });
  assert.equal(gemsOfTables(old), GEM_DEFAULTS);
  assert.equal(gemsOfTables({ gems: TABLE }), TABLE);
  const { tables, faults } = tablesOfDraft(draftOf(old), SURVEYOR_MULT_MOST);
  assert.equal(faults, undefined);
  assert.deepEqual(asSaved(regionalTablesOf(tables)?.gems), asSaved(GEM_DEFAULTS));
  assert.deepEqual(tablesChanges(old, tables, NAMES), []);
});

test('the whole edit carries its gems: a change to them is saved, said, and a fault in them holds the save', () => {
  const start = asSaved({ surveyor: 2, regions: [], common: REGIONAL_DEFAULTS.common, gems: TABLE });
  const draft = draftOf(start);
  draft.gems.dungeon.text = '50';
  const { tables } = tablesOfDraft(draft, SURVEYOR_MULT_MOST);
  assert.equal(tables.gems.dungeon, 0.5);
  assert.deepEqual(tablesChanges(start, tables, NAMES), ["A dungeon's gem vein: 6.25% (1 in 16) to 50% (1 in 2)."]);
  draft.gems.dungeon.text = '150';
  const held = tablesOfDraft(draft, SURVEYOR_MULT_MOST);
  assert.equal(held.tables, undefined);
  assert.deepEqual(held.faults, ["A dungeon's chance of a gem vein must be a percent from 0 to 100."]);
});

test("each field out of its bounds is a fault that names its region, and the bounds are the law's", () => {
  const draft = draftGemsOf(TABLE);
  draft.counts[0].count.text = String(GEM_COUNT_MOST + 1);
  sectionOf(draft, MORROWIND).gems[0].weight.text = '0';
  sectionOf(draft, WAYREST).amber.share.text = 'x';
  assert.deepEqual(gemsOfDraft(draft).faults, [
    `Each climate's gem veins must be a number from 0 to ${GEM_COUNT_MOST}.`,
    "Wayrest: its Amber Trees' share must be a percent from 0 to 100.",
    `Morrowind (past the Bay): each gem's weight must be a number above 0, up to ${GEM_WEIGHT_MOST}.`,
  ]);
  draft.counts[0].count.text = String(GEM_COUNT_MOST);
  sectionOf(draft, MORROWIND).gems[0].weight.text = String(GEM_WEIGHT_MOST);
  sectionOf(draft, WAYREST).amber.share.text = '100';
  const { gems, faults } = gemsOfDraft(draft);
  assert.deepEqual(faults, []);
  assert.ok(gemTablesOf(gems), 'the most of each is a table the law takes');
  draft.counts[0].count.text = '0';
  assert.equal(gemsOfDraft(draft).gems.counts[draft.counts[0].climate], 0, 'a climate may stand none');
});

test('gems and Amber Trees added and taken out, each change in a line of its own', () => {
  const draft = draftGemsOf(TABLE);
  const wayrest = sectionOf(draft, WAYREST);
  const morrowind = sectionOf(draft, MORROWIND);
  assert.deepEqual(freeGems(wayrest), VEIN_GEM_KINDS, 'Amber is no gem of a vein');
  assert.ok(!freeGems(morrowind).includes('ruby'));
  wayrest.gems.push({ ...newGem('jade'), climates: [WOODLANDS] });
  wayrest.amber = null;
  morrowind.gems[0].weight.text = '3';
  morrowind.gems[0].climates = [MOUNTAIN, WOODLANDS];
  morrowind.gems.splice(1, 1);
  morrowind.amber = { ...newAmber(), climates: [WOODLANDS] };
  draft.counts.find((row) => row.climate === MOUNTAIN).count.text = '2';
  const { gems, faults } = gemsOfDraft(draft);
  assert.deepEqual(faults, []);
  assert.ok(gemTablesOf(gems));
  assert.deepEqual(gemChanges(TABLE, gems), [
    'Mountain: gem veins a square 1.5 to 2.',
    'Wayrest, Jade veins: added at weight 1 on Woodlands.',
    'Wayrest, Amber Trees: taken out.',
    'Morrowind (past the Bay), Ruby veins: weight 0.333 to 3; climates + Woodlands, - Desert.',
    'Morrowind (past the Bay), Diamond veins: taken out.',
    'Morrowind (past the Bay), Amber Trees: added at none of its trees on Woodlands.',
  ]);
});

test("an Amber Tree's share and climates changed are said, and a region left with nothing is not saved", () => {
  const draft = draftGemsOf(TABLE);
  sectionOf(draft, WAYREST).amber.share.text = '25';
  sectionOf(draft, WAYREST).amber.climates = [MOUNTAIN];
  sectionOf(draft, MORROWIND).gems = [];
  const { gems } = gemsOfDraft(draft);
  assert.deepEqual(
    gems.regions.map((/** @type {any} */ home) => home.region),
    [WAYREST],
  );
  assert.equal(
    gemChanges(TABLE, gems)[0],
    'Wayrest, Amber Trees: share 12.5% (1 in 8) to 25% (1 in 4); climates + Mountain, - Woodlands.',
  );
});

test('what a region holds, and how often its veins are of one gem on each climate, in words', () => {
  const draft = draftGemsOf(TABLE);
  const morrowind = sectionOf(draft, MORROWIND);
  assert.equal(gemRegionWords(morrowind), 'Ruby, Diamond');
  assert.equal(gemRegionWords(sectionOf(draft, WAYREST)), 'Amber Trees');
  assert.equal(gemRegionWords(sectionOf(draft, 0)), 'None');
  assert.equal(gemShareWords(morrowind, morrowind.gems[0]), '25% on Mountain, 100% on Desert');
  morrowind.gems[1].weight.text = 'x';
  assert.equal(gemShareWords(morrowind, morrowind.gems[1]), '', 'a weight that is no number yet has no share');
  assert.equal(gemShareWords(morrowind, morrowind.gems[0]), '100% on Mountain, 100% on Desert');
  assert.equal(amberShareWords(0.125), '12.5% (1 in 8) of its trees');
});

test("a region's gems as the world map lists them, saved or as the edit stands", () => {
  assert.deepEqual(gemTableRows(TABLE, MORROWIND), [
    { name: 'Ruby veins', amount: 'Weight 0.333', climates: 'Mountain, Desert' },
    { name: 'Diamond veins', amount: 'Weight 1', climates: 'Mountain' },
  ]);
  assert.deepEqual(gemTableRows(TABLE, WAYREST), [
    { name: 'Amber Trees', amount: '12.5% (1 in 8) of its trees', climates: 'Woodlands' },
  ]);
  assert.deepEqual(gemTableRows(TABLE, 0), [], 'a region with neither');
  const draft = { gems: draftGemsOf(TABLE) };
  sectionOf(draft.gems, MORROWIND).gems[1].weight.text = 'x';
  sectionOf(draft.gems, WAYREST).amber.share.text = '';
  assert.equal(gemTableRows(draftGems(draft), MORROWIND)[1].amount, 'Not a number yet');
  assert.equal(gemTableRows(draftGems(draft), WAYREST)[0].amount, 'Not a percent yet');
});

test('the made-up answers hold a gem table the law takes, and version 2 differs from the newest in it', () => {
  const { data } = /** @type {any} */ ({ data: gatherTablesMockData('/v1/staff/gather-tables', {}, 1_800_000_000) });
  assert.ok(gemTablesOf(data.defaults.gems));
  const version = /** @type {any} */ (gatherTablesMockData('/v1/staff/gather-tables/version', { v: 2 }, 1_800_000_000));
  assert.ok(gemTablesOf(version.tables.gems));
  assert.deepEqual(gemChanges(data.latest.tables.gems, version.tables.gems), [
    "A dungeon's gem vein: 6.25% (1 in 16) to 12.5% (1 in 8).",
  ]);
});
