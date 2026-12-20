// @ts-check
// The Gathering tab's Every climate panel (staff/app/gatherCommonAcrossModel.js): one common entry across every
// climate's table of its kind - how the climates hold it, each that does with its weight and share, and its weight set,
// scaled, a herb's rarity set, added where missing and taken out. Each answers a new edit the service would take, and never
// changes the edit it was handed; a table keeps its only entry.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  climateCountWords, commonAcross, commonAcrossWords, commonHolders, commonAcrossWeight, commonAcrossScale, commonAcrossTier,
  commonAcrossAdd, commonAcrossTakeOut, commonDoneWords,
} from '../../staff/app/gatherCommonAcrossModel.js';
import { draftOf, tablesOfDraft, commonChoices, entryKey } from '../../staff/app/gatherTablesModel.js';
import { REGIONAL_DEFAULTS, SURVEYOR_MULT_MOST, regionalTablesOf } from '../../src/net/regionalNodes.js';
import { COMMON_WEIGHT_MOST } from '../../src/net/commonDraws.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';
import { gatherChoices } from '../../server-account/src/staffGatherTables.js';
import { asSaved } from '../regionalTables.mjs';

const GOLD = 'metal:gold';
const IRON = 'metal:iron';
const PINE = 'log:pine';
/** Root Bulb: a Common herb on the Mountain and in the Swamp. */
const ROOT_BULB = 'plant 13';
/** Nightshade: a Rare herb of the Swamp, the woods and the haunted woods. */
const NIGHTSHADE = 'plant 783';
const VEIN_TABLES = 9;
const TREE_TABLES = 7;

/** An edit of the code's own common tables, and no region's resource. */
const commonEdit = () => draftOf({ surveyor: 2, regions: [], common: asSaved(REGIONAL_DEFAULTS.common) });
/** The entry keyed `key` in the edit's table of `kind` on `climate`, if it holds it. @param {any} draft @param {string} kind @param {number} climate @param {string} key */
const entryIn = (draft, kind, climate, key) =>
  draft.common[kind].find((/** @type {any} */ table) => table.climate === climate)?.entries.find((/** @type {any} */ entry) => entryKey(entry) === key);
/** The climates whose table of `kind` holds `key`, in climate order. @param {any} draft @param {string} kind @param {string} key */
const holdersOf = (draft, kind, key) => commonHolders(draft, kind, key).map((holder) => holder.climate);
/** The tables an edit saves, which the service must take. @param {any} draft */
function savedTables(draft) {
  const made = tablesOfDraft(draft, SURVEYOR_MULT_MOST);
  assert.ok(made.tables, `the edit is whole: ${made.faults?.join(' ')}`);
  assert.ok(regionalTablesOf(made.tables), 'the service takes the tables');
  return /** @type {any} */ (made.tables);
}
/** `made`'s new edit, where it holds no fault. @param {any} made */
const editOf = (made) => {
  assert.equal(made.fault, undefined, made.fault);
  return made.draft;
};

test('one common entry across its kind: how many climates hold it of how many have a table of its kind, at which weights and rarities, in words', () => {
  const draft = commonEdit();
  assert.deepEqual(commonAcross(draft, 'vein', GOLD), { climates: 4, tables: VEIN_TABLES, weights: [{ value: '0.5', count: 4 }], tiers: [] });
  assert.equal(commonAcrossWords(commonAcross(draft, 'vein', GOLD)), 'In 4 of 9 climates, at weight x0.5 in 4.');
  assert.equal(commonAcrossWords(commonAcross(draft, 'vein', IRON)), 'In 9 of 9 climates, at weight x1 in 9.');
  assert.equal(commonAcrossWords(commonAcross(draft, 'herb', NIGHTSHADE)), 'In 4 of 9 climates, at weight x1 in 4. Rare in 4.');
  entryIn(draft, 'herb', CLIMATES.Swamp, ROOT_BULB).tier = 2;
  assert.deepEqual(commonAcross(draft, 'herb', ROOT_BULB).tiers, [{ value: 1, count: 1 }, { value: 2, count: 1 }]);
  assert.equal(commonAcrossWords(commonAcross(draft, 'herb', ROOT_BULB)), 'In 2 of 9 climates, at weight x1 in 2. Common in 1, Uncommon in 1.', 'the Mountain first');
  assert.equal(commonAcrossWords(commonAcross(draft, 'tree', 'log:ghostwood')), 'No climate holds it, of 7 climates with a table of its kind.');
  assert.deepEqual([0, 1, 12].map(climateCountWords), ['0 climates', '1 climate', '12 climates']);
});

test('each climate that holds an entry, as the edit stands: its name, and its weight, a herb\'s rarity and its share there for its hint', () => {
  const draft = commonEdit();
  assert.deepEqual(commonHolders(draft, 'vein', GOLD).map((holder) => holder.name), ['Desert', 'Desert 2', 'Mountain', 'Rainforest']);
  // the Mountain's ores: Iron at tier 1's 40, Silver at tier 3's 15, Gold at half tier 4's 10
  assert.equal(commonHolders(draft, 'vein', GOLD)[2].hint, 'Weight x0.5. 8.3% of ores there.');
  // the Swamp's herbs: five Commons at 40 each, and Nightshade, Rare, at 8 - one draw over all of them
  assert.equal(commonHolders(draft, 'herb', NIGHTSHADE)[0].hint, 'Rare, weight x1. 3.8% of herbs there.');
  assert.equal(commonHolders(draft, 'herb', ROOT_BULB)[1].hint, 'Common, weight x1. 19.2% of herbs there.');
  entryIn(draft, 'vein', CLIMATES.Mountain, GOLD).weight = 'lots';
  assert.equal(commonHolders(draft, 'vein', GOLD)[2].hint, 'Weight xlots. No share: its weight is no number yet.');
});

test("one entry's weight set or scaled in every climate that holds it: nothing else moved, the edit it started from untouched, a scale kept exact", () => {
  const draft = commonEdit();
  const before = JSON.stringify(draft);
  const set = commonAcrossWeight(draft, 'vein', GOLD, ' 2 ');
  assert.equal(set.count, 4);
  const doubled = editOf(set);
  assert.deepEqual(holdersOf(doubled, 'vein', GOLD).map((climate) => entryIn(doubled, 'vein', climate, GOLD).weight), ['2', '2', '2', '2']);
  assert.equal(entryIn(doubled, 'vein', CLIMATES.Mountain, IRON), entryIn(draft, 'vein', CLIMATES.Mountain, IRON), 'every other entry the edit\'s own');
  assert.equal(doubled.common.tree, draft.common.tree, 'every other kind the edit\'s own');
  assert.equal(JSON.stringify(draft), before, 'the edit it started from untouched');
  assert.deepEqual(savedTables(doubled).common.vein[CLIMATES.Desert].find((/** @type {any} */ entry) => entry.material === GOLD), { material: GOLD, weight: 2 });
  for (const weight of ['0', '-1', `${COMMON_WEIGHT_MOST + 1}`, 'heavy', '']) {
    assert.deepEqual(commonAcrossWeight(draft, 'vein', GOLD, weight), { fault: `The weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.` }, weight);
  }

  const scaled = commonAcrossScale(draft, 'vein', GOLD, '0.0125');
  assert.equal(scaled.count, 4);
  assert.equal(entryIn(editOf(scaled), 'vein', CLIMATES.Mountain, GOLD).weight, '0.006', 'the field shows three decimals');
  assert.equal(savedTables(editOf(scaled)).common.vein[CLIMATES.Mountain].find((/** @type {any} */ entry) => entry.material === GOLD).weight, 0.00625, 'saved exact');
  assert.deepEqual(commonAcrossScale(draft, 'vein', GOLD, '201'), { fault: `That puts it past x${COMMON_WEIGHT_MOST} in 4 climates.` });
  assert.ok(!('fault' in commonAcrossScale(draft, 'vein', GOLD, '200')), 'up to the most');
  for (const factor of ['0', '-2', '', 'twice']) assert.deepEqual(commonAcrossScale(draft, 'vein', GOLD, factor), { fault: 'Scale by a number above 0.' }, factor);
  entryIn(draft, 'vein', CLIMATES.Rainforest, GOLD).weight = 'lots';
  assert.deepEqual(commonAcrossScale(draft, 'vein', GOLD, '2'), { fault: 'A climate holds it at a weight that is no number. Fix that climate first.' });
});

test("a herb's rarity set in every climate that holds it: Common to Fabled", () => {
  const draft = commonEdit();
  const moved = commonAcrossTier(draft, ROOT_BULB, 2);
  assert.equal(moved.count, 2);
  assert.deepEqual(holdersOf(editOf(moved), 'herb', ROOT_BULB).map((climate) => entryIn(editOf(moved), 'herb', climate, ROOT_BULB).tier), [2, 2]);
  assert.equal(savedTables(editOf(moved)).common.herb[CLIMATES.Swamp].find((/** @type {any} */ entry) => entry.herb === 13).tier, 2);
  assert.ok(!('fault' in commonAcrossTier(draft, ROOT_BULB, 5)), 'Fabled');
  for (const tier of [0, 6, 1.5]) assert.deepEqual(commonAcrossTier(draft, ROOT_BULB, tier), { fault: 'A herb\'s rarity is Common to Fabled.' }, String(tier));
});

test('an entry added where missing: every other climate with a table of its kind, at the weight given and a herb at its rarity; the tables saved are ones the service takes', () => {
  const draft = commonEdit();
  const choices = gatherChoices();
  const gold = /** @type {any} */ (commonChoices(choices, 'vein').find((choice) => choice.key === GOLD));
  const added = commonAcrossAdd(draft, gold, '1', 1);
  assert.equal(added.count, VEIN_TABLES - 4);
  const everywhere = editOf(added);
  assert.equal(holdersOf(everywhere, 'vein', GOLD).length, VEIN_TABLES);
  assert.deepEqual(entryIn(everywhere, 'vein', CLIMATES.Swamp, GOLD), { material: GOLD, tier: 4, weight: '1', started: null }, 'at its own tier');
  assert.equal(entryIn(everywhere, 'vein', CLIMATES.Desert, GOLD).weight, '0.5', 'where held, as it was');
  savedTables(everywhere);

  const whiteRose = /** @type {any} */ (commonChoices(choices, 'herb').find((choice) => choice.herb === 22));
  const roses = editOf(commonAcrossAdd(draft, whiteRose, '0.5', 2));
  assert.deepEqual(entryIn(roses, 'herb', CLIMATES.Woodlands, 'plant 22'), { herb: 22, tier: 2, weight: '0.5', started: null });
  assert.equal(holdersOf(roses, 'herb', 'plant 22').length, 9);
  savedTables(roses);

  const iron = /** @type {any} */ (commonChoices(choices, 'vein').find((choice) => choice.key === IRON));
  assert.equal(commonAcrossAdd(draft, iron, '1', 1).count, 0, 'every climate holds it already');
  assert.deepEqual(commonAcrossAdd(draft, gold, '0', 1), { fault: `The weight must be a number above 0, up to ${COMMON_WEIGHT_MOST}.` });
  assert.deepEqual(commonAcrossAdd(draft, whiteRose, '1', 6), { fault: 'A herb\'s rarity is Common to Fabled.' });
  assert.ok(!('fault' in commonAcrossAdd(draft, gold, '1', 3)), "a material's tier is its own");
});

test('an entry taken out everywhere but where it is its table\'s only one, and what each change says', () => {
  const draft = commonEdit();
  const pine = commonAcrossTakeOut(draft, 'tree', PINE);
  assert.deepEqual([pine.count, pine.kept], [1, [CLIMATES.Mountain]], 'the Mountain grows Pine alone');
  assert.deepEqual(holdersOf(pine.draft, 'tree', PINE), [CLIMATES.Mountain]);
  assert.equal(pine.draft.common.tree.length, TREE_TABLES);
  savedTables(pine.draft);
  assert.equal(commonDoneWords('Taken out of', pine.count, 'No climate holds it.', 'tree', pine.kept), 'Taken out of 1 climate. Save to keep it. Kept in Mountain: a table keeps one of its trees at least.');

  const iron = commonAcrossTakeOut(draft, 'vein', IRON);
  assert.deepEqual([iron.count, iron.kept], [VEIN_TABLES, []]);
  assert.deepEqual(holdersOf(iron.draft, 'vein', IRON), []);
  savedTables(iron.draft);
  assert.equal(commonDoneWords('Taken out of', iron.count, 'No climate holds it.', 'vein', iron.kept), 'Taken out of 9 climates. Save to keep it.');
  assert.equal(commonDoneWords('Taken out of', 0, 'No climate holds it.', 'vein'), 'No climate holds it.');
  assert.equal(commonAcrossTakeOut(draft, 'tree', 'log:ghostwood').count, 0);
});
