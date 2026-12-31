// @ts-check
// A crafted gathering tool with gems: the places its crafter's rank opens, the affixes each gem gives it, the strengths of
// the kinds with one Rare number, and the account service that decides the craft. Reads no game data.
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { T0 } from '../accountDb.mjs';
import { drawing, standJeweler } from '../jewelStand.mjs';
import { GATHERING_TOOL } from '../../src/characters/gatheringSlots.js';
import { affixRangeAt, craftGemsRefusal, gemOddsOn, rollGemCraft } from '../../src/net/gemCraftLaw.js';
import { masterRecipe } from '../../src/net/masterLaw.js';
import { setNewAffixBook } from '../../src/net/newAffixSwitch.js';
import { madeOfClaims, readProductRecord } from '../../src/net/productRecord.js';
import { xpForRank } from '../../src/net/professionLaw.js';
import { gemPlaces, pieceShapeOf, recipeById, RECIPES, takesGems } from '../../src/net/recipeLaw.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { gemListsFor, gemPlaceKey } from '../../src/systems/loot/gemAffixes.js';
import { GEM_GRADES, GEM_IDS, gemId } from '../../src/systems/loot/gemGrades.js';
import { gemRerollRows, kindGoesOn } from '../../src/systems/loot/lootRarity.js';
import { mintPiece } from '../../src/systems/smithItems.js';

const TOOLS = RECIPES.filter((recipe) => recipe.kind === 'tool' && takesGems(recipe));
const PICK_AXE = /** @type {import('../../src/net/recipeLaw.js').Recipe} */ (recipeById('pickaxe:iron'));
const SPADE = /** @type {import('../../src/net/recipeLaw.js').Recipe} */ (recipeById('spade:iron'));
const PERFECT = ['gem:perfect-emerald', 'gem:perfect-emerald', 'gem:perfect-amber'];
/** The quality dice at the middle: a Standard piece at an even margin. */
const MIDDLE = 0x80808080;

afterEach(() => setNewAffixBook(null));

test('six recipes make a tool that takes gems, and its crafter’s rank opens the places', () => {
  assert.deepEqual(TOOLS.map((recipe) => recipe.templateIndex).sort(), Object.values(GATHERING_TOOL).sort());
  for (const recipe of TOOLS) {
    assert.deepEqual(
      [0, 24, 25, 54, 55, 100].map((rank) => gemPlaces(recipe, rank)),
      [1, 1, 2, 2, 3, 3],
      recipe.id,
    );
    assert.equal(masterRecipe(recipe), false, 'no Master’s work');
  }
  assert.equal(craftGemsRefusal(PICK_AXE, PERFECT, 54), 'places');
  assert.equal(craftGemsRefusal(PICK_AXE, PERFECT, 55), null);
  assert.deepEqual([takesGems(SPADE), gemPlaces(SPADE, 100)], [false, 0], 'a Spade gathers nothing');
});

test('every gem gives a tool affixes its own kind can hold, and no gem a Prized affix or chaos', () => {
  for (const recipe of TOOLS) {
    const shape = pieceShapeOf(recipe);
    const lists = /** @type {NonNullable<ReturnType<typeof gemListsFor>>} */ (gemListsFor(shape));
    for (const gem of GEM_IDS) {
      assert.ok(lists[gem].common.length >= 1, `${recipe.id} ${gem}`);
      assert.equal(lists[gem].prized.length, 0);
      for (const row of lists[gem].common) assert.ok(kindGoesOn(row.id, shape), `${recipe.id} ${gem} ${row.id}`);
      for (const grade of GEM_GRADES) {
        const odds = gemOddsOn(gemId(gem, grade), shape);
        assert.deepEqual([odds.prized, odds.chaos, odds.minor + odds.good + odds.strong], [0, 0, 100]);
      }
    }
  }
});

test('a crafted tool has three affixes, none twice and one type find at most, whatever its gems', () => {
  for (const recipe of TOOLS)
    for (let seed = 1; seed <= 120; seed += 1) {
      const gems = seed % 2 ? PERFECT : ['gem:perfect-amber', 'gem:perfect-amber', 'gem:perfect-amber'];
      const made = rollGemCraft({ recipe, gems, quality: seed % 5, seed });
      assert.equal(made.affixes.length, 3);
      assert.equal(new Set(made.affixes.map(gemPlaceKey)).size, 3, JSON.stringify(made.affixes));
      assert.deepEqual(made.marks, []);
      assert.ok(made.affixes.every((affix) => affix.id !== 'technique' && affix.strength !== 'prized'));
    }
});

test('a kind whose Rare range is one number has a Good value between the Magic and the Rare one', () => {
  const at = (/** @type {string} */ id) =>
    /** @type {const} */ (['minor', 'good', 'strong']).map((strength) => affixRangeAt({ id }, strength));
  assert.deepEqual(at('longWear'), [
    [25, 25],
    [35, 35],
    [50, 50],
  ]);
  assert.deepEqual(at('keenEye'), [
    [50, 50],
    [75, 75],
    [100, 100],
  ]);
  assert.deepEqual(at('toolYield'), [
    [3, 6],
    [6, 9],
    [10, 12],
  ]);
});

test('a reroll of a crafted tool stays in its gem’s own list, which can have nothing else to give', () => {
  const affix = (/** @type {string} */ id, /** @type {string} */ gemTable) => ({
    id,
    value: 10,
    gemTable,
    strength: 'good',
  });
  const tool = {
    group: 'UselessItems2',
    templateIndex: GATHERING_TOOL.PickAxe,
    affixes: [affix('oreYield', 'malachite'), affix('gemYield', 'emerald'), affix('unknownGemFind', 'amber')],
  };
  setNewAffixBook({ newAffixesOpen: () => true, toolAffixesOpen: () => true });
  assert.deepEqual(gemRerollRows(tool, 0).map(gemPlaceKey), ['deepVeins']);
  assert.deepEqual(gemRerollRows(tool, 1), []);
  assert.deepEqual(new Set(gemRerollRows(tool, 2).map(gemPlaceKey)), new Set(['toolSpawns', 'gemTypeFind']));
});

/** A smith of a rank with the goods of one craft and three gems. @param {string} recipe @param {number} rank */
async function smithWith(recipe, rank) {
  const service = await standJeweler();
  const smith = await service.seated('Mac');
  service.setXp(smith, xpForRank(rank), { profession: 'smithing' });
  service.stock(smith, recipe);
  service.give(smith, 'gem:perfect-emerald', 'own', 2);
  service.give(smith, 'gem:perfect-amber', 'own', 1);
  return { service, smith };
}

test('the service sets a tool’s gems by the smith’s rank, and the tool its record mints is lawful', async () => {
  const early = await smithWith('pickaxe:iron', 25);
  const refused = await early.service.craft(early.smith, 'pickaxe:iron', { gems: PERFECT });
  assert.deepEqual([refused.status, refused.body], [400, { error: 'prof-gems' }], 'its third place is not open');
  const two = await early.service.craft(early.smith, 'pickaxe:iron', { gems: PERFECT.slice(0, 2) });
  assert.equal(two.status, 200, JSON.stringify(two.body));

  const { service, smith } = await smithWith('pickaxe:iron', 55);
  const made = await service.craft(smith, 'pickaxe:iron', { gems: PERFECT });
  assert.equal(made.status, 200, JSON.stringify(made.body));
  assert.deepEqual(service.stores(smith, 'gem:perfect-amber'), [], 'its gems are spent');
  const [{ provenance, record }] = made.body.pieces;
  const tool = mintPiece({ ...madeOfClaims(readProductRecord(record)), marked: false }, provenance);
  assert.equal(tool.templateIndex, GATHERING_TOOL.PickAxe);
  assert.equal(tool.affixes.length, 3);
  assert.ok(['magic', 'rare'].includes(tool.rarity));
  assert.deepEqual(itemFindings(tool), []);
});

test('a tool made with no gem has three Minor affixes, as other gear has', async () => {
  const { service, smith } = await smithWith('pickaxe:iron', 0);
  const made = await service.craft(smith, 'pickaxe:iron');
  assert.equal(made.status, 200, JSON.stringify(made.body));
  const [{ provenance, record }] = made.body.pieces;
  const tool = mintPiece({ ...madeOfClaims(readProductRecord(record)), marked: false }, provenance);
  assert.deepEqual([tool.rarity, tool.affixes.map((affix) => affix.strength)], ['magic', ['minor', 'minor', 'minor']]);
  assert.deepEqual(itemFindings(tool), []);
});

test('while the tools’ affixes are closed a tool is made plain and takes no gem', async () => {
  const { service, smith } = await smithWith('pickaxe:iron', 55);
  service.setPart('toolAffixes', 'off');
  const refused = await service.craft(smith, 'pickaxe:iron', { gems: PERFECT });
  assert.deepEqual([refused.status, refused.body], [403, { error: 'prof-gems-closed' }]);
  const plain = await drawing([MIDDLE, 1], () => service.craft(smith, 'pickaxe:iron'));
  assert.equal(plain.status, 200, JSON.stringify(plain.body));
  const claims = readProductRecord(plain.body.pieces[0].record);
  assert.equal(claims.g, undefined, 'no affix is signed');
  const tool = mintPiece({ ...madeOfClaims(claims), marked: false }, plain.body.pieces[0].provenance);
  assert.deepEqual([tool.affixes ?? null, tool.rarity ?? null], [null, null]);
});
