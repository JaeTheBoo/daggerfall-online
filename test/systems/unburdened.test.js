// The Unburdened affix (src/systems/loot/lootRarity.js): on plate, chain and Mail alone. A found piece can roll it, the
// Enchanter's reroll can put it on one, a Jade gives it as a Prized affix, a Master can choose it, and the item law takes
// it on those pieces and no other. A piece crafted before gems mints from its record, and never comes back with it.
import { test, beforeEach, afterEach } from 'node:test';
import assert from 'node:assert/strict';

import { setArmourCostBook } from '../../src/net/armourCostSwitch.js';
import { setNewAffixBook } from '../../src/net/newAffixSwitch.js';
import { gemOddsOn, rollGemCraft } from '../../src/net/gemCraftLaw.js';
import { masterLineOf } from '../../src/net/masterLaw.js';
import { MINT_V_GEMCRAFT } from '../../src/net/productRecord.js';
import { MASTERWORK, RECIPES, groupOfRecipe, pieceShapeOf, recipeById, takesGems } from '../../src/net/recipeLaw.js';
import { armorOfMaterial } from '../../src/combat/enemyEquipment.js';
import { ARMOR_MATERIAL } from '../../src/systems/armorMaterials.js';
import { itemFindings } from '../../src/systems/item/itemLaw.js';
import { gemListsFor, isSpellAffix } from '../../src/systems/loot/gemAffixes.js';
import * as LR from '../../src/systems/loot/lootRarity.js';
import { mintPiece } from '../../src/systems/smithItems.js';
import { specialChoices, specialFits } from '../../src/systems/toybox/toyboxSpecial.js';
import { _resetForTests, setPref } from '../../src/systems/uiPrefs.js';
import { seededRng } from '../../src/systems/wind/wind.js';

const PROVENANCE = '0123456789abcdef';
const CUIRASS = 102;
const line = (/** @type {number} */ value) => ({ id: 'unburdened', value });
/** Leaves thorns and this affix alone in an armour's pool, as while the switch for the newer affixes is off. */
const withoutNewerAffixes = () => setNewAffixBook({ newAffixesOpen: () => false });
/** A found piece of a rarity, its number lines rolled on a seed, before a door's last pass. */
function found(
  /** @type {number} */ template,
  /** @type {number} */ material,
  /** @type {number} */ seed,
  rarity = 'rare',
) {
  const item = armorOfMaterial(template, material);
  LR.applyRarity(item, rarity, seededRng(seed));
  return item;
}

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
  setArmourCostBook({ spellCostOpen: () => true });
});
afterEach(() => {
  LR._setProcForTests(null);
  setArmourCostBook(null);
  setNewAffixBook(null);
  _resetForTests();
});

test('its three bands, its words on the card, and the note where armour adds nothing to take off', () => {
  assert.deepEqual(LR.AFFIX_RANGES.unburdened, { magic: [10, 15], rare: [15, 25], legendary: [25, 40] });
  assert.equal(LR.affixLabel(line(20)), "-20% of your armor's added spell cost");
  assert.equal(LR.affixesWorth([line(20)]), 400);
  assert.equal(LR.asleepNote(line(20)), '');
  setArmourCostBook(null);
  assert.equal(LR.asleepNote(line(20)), ' (armor adds none here)');
  assert.equal(LR.asleepNote({ id: 'thorns', value: 3 }), '');
  assert.deepEqual(
    [LR.validAffix(line(40)), LR.validAffix(line(41)), LR.validAffix({ ...line(20), param: 'fire' })],
    [true, false, false],
  );
});

test('it goes on plate and chain alone, never on leather, a shield, a weapon, a ring or a garment', () => {
  const goes = (/** @type {string} */ group, /** @type {number} */ templateIndex, /** @type {number} */ material) =>
    LR.kindGoesOn('unburdened', { group, templateIndex, material });
  assert.deepEqual(
    [goes('Armor', CUIRASS, ARMOR_MATERIAL.Iron), goes('Armor', CUIRASS, ARMOR_MATERIAL.Chain)],
    [true, true],
  );
  assert.deepEqual(
    [goes('Armor', CUIRASS, ARMOR_MATERIAL.Leather), goes('Armor', 111, ARMOR_MATERIAL.Iron)],
    [false, false],
  );
  assert.deepEqual(
    [goes('Weapons', 120, 2), goes('Jewellery', 135, 0), goes('MensClothing', 160, 0)],
    [false, false, false],
  );
  assert.equal(
    LR.kindGoesOn('thorns', { group: 'Armor', templateIndex: 111, material: 0 }),
    true,
    'a kind that asks no more takes its whole group',
  );
});

test('found plate and chain roll it as often as thorns, and leather and shields never', () => {
  LR._setProcForTests({ magic: 1000, rare: 1000 });
  const rolledOn = (/** @type {number} */ template, /** @type {number} */ material, rarity = 'rare') => {
    /** @type {Record<string, number>} */
    const count = {};
    for (let seed = 1; seed <= 400; seed++) {
      const item = found(template, material, seed, rarity);
      LR.lastPass([item], seededRng(seed + 9000));
      const special = item.affixes.filter(LR.isProcAffix);
      assert.equal(special.length, 1, 'one special affix');
      const [low, high] = LR.AFFIX_RANGES[special[0].id][rarity];
      assert.ok(special[0].value >= low && special[0].value <= high);
      assert.deepEqual(itemFindings(item), [], JSON.stringify(item.affixes));
      count[special[0].id] = (count[special[0].id] ?? 0) + 1;
    }
    return count;
  };
  assert.ok(rolledOn(CUIRASS, ARMOR_MATERIAL.Steel).unburdened > 20, 'beside the newer affixes too');
  for (const [template, material] of [
    [CUIRASS, ARMOR_MATERIAL.Leather],
    [111, ARMOR_MATERIAL.Steel],
  ])
    assert.equal(rolledOn(template, material).unburdened, undefined);
  withoutNewerAffixes();
  for (const material of [ARMOR_MATERIAL.Steel, ARMOR_MATERIAL.Chain]) {
    const count = rolledOn(CUIRASS, material);
    assert.ok(count.unburdened > 160 && count.unburdened < 240, JSON.stringify(count));
    assert.equal(count.unburdened + count.thorns, 400);
  }
  assert.ok(rolledOn(CUIRASS, ARMOR_MATERIAL.Steel, 'magic').unburdened > 160);
  assert.deepEqual(rolledOn(CUIRASS, ARMOR_MATERIAL.Leather), { thorns: 400 });
  assert.deepEqual(rolledOn(111, ARMOR_MATERIAL.Steel), { thorns: 400 });
});

test('the item law refuses it on leather, on Brigandine and on a shield', () => {
  const laid = (/** @type {any} */ item) => {
    LR.applyRarity(item, 'magic', seededRng(3));
    item.affixes = [...item.affixes, line(12)];
    item.value += LR.affixesWorth([line(12)]);
    return itemFindings(item);
  };
  assert.deepEqual(laid(armorOfMaterial(CUIRASS, ARMOR_MATERIAL.Steel)), []);
  assert.ok(laid(armorOfMaterial(CUIRASS, ARMOR_MATERIAL.Leather)).includes('affixes'));
  assert.ok(laid(armorOfMaterial(111, ARMOR_MATERIAL.Steel)).includes('affixes'));
  assert.ok(laid(armorOfMaterial(520, ARMOR_MATERIAL.Iron)).includes('affixes'), 'a jerkin of iron is Brigandine');
});

test("the Enchanter's reroll turns thorns into it on plate, where leather's thorns have nothing to become", () => {
  withoutNewerAffixes();
  const withThorns = (/** @type {number} */ material) => {
    const item = found(CUIRASS, material, 5);
    item.affixes = [...item.affixes, { id: 'thorns', value: 4 }];
    return item;
  };
  const plate = withThorns(ARMOR_MATERIAL.Steel);
  const at = plate.affixes.length - 1;
  const rerolled = LR.reforgeAffix(plate, at, seededRng(1));
  assert.equal(rerolled?.id, 'unburdened');
  assert.ok(rerolled.value >= 15 && rerolled.value <= 25);
  const leather = withThorns(ARMOR_MATERIAL.Leather);
  assert.ok(!LR.reforgeableLines(leather).includes(at));
});

test('a Legendary can gain it on plate as its affixes are filled, and never on leather', () => {
  const filledOn = (/** @type {number} */ material) => {
    const kinds = new Set();
    for (let seed = 1; seed <= 600; seed++) {
      for (const affix of found(CUIRASS, material, seed, 'legendary').affixes) kinds.add(affix.id);
    }
    return kinds.has('unburdened');
  };
  assert.equal(filledOn(ARMOR_MATERIAL.Steel), true);
  assert.equal(filledOn(ARMOR_MATERIAL.Leather), false);
});

test("Jade's Prized list holds it on plate and Mail, and is empty on Brigandine, leather and shields", () => {
  for (const recipe of RECIPES.filter((entry) => takesGems(entry) && groupOfRecipe(entry) === 'Armor')) {
    const heavy = !/^(leather|brigandine)-|shield|buckler/.test(recipe.id);
    const shape = pieceShapeOf(recipe);
    assert.deepEqual(
      gemListsFor(shape)?.jade.prized.map((row) => row.id),
      heavy ? ['unburdened'] : [],
      recipe.id,
    );
    assert.equal(gemOddsOn('perfect-jade', shape).prized > 0, heavy, recipe.id);
  }
  assert.equal(isSpellAffix(line(20)), false, "it is not the piece's one spell affix");
});

test('a craft with a Jade gives it at the Rare values, a Master at the Legendary ones, and the item law takes the piece', () => {
  const recipe = /** @type {any} */ (recipeById('cuirass:ebony'));
  let given = 0;
  for (let seed = 1; seed <= 300; seed++) {
    const craft = rollGemCraft({
      recipe,
      gems: ['gem:perfect-jade', 'gem:perfect-jade', 'gem:perfect-jade'],
      quality: 2,
      seed,
    });
    const mine = craft.affixes.filter((affix) => affix.id === 'unburdened');
    assert.ok(mine.length <= 1);
    if (!mine.length) continue;
    given += 1;
    assert.ok(mine[0].gemTable === 'jade' && mine[0].value >= 15 && mine[0].value <= 25);
    const piece = mintPiece(
      {
        recipe: recipe.id,
        quality: 2,
        seed,
        version: MINT_V_GEMCRAFT,
        gemCraft: { affixes: craft.affixes, marks: craft.marks, curse: craft.curse },
      },
      PROVENANCE,
    );
    assert.deepEqual(itemFindings(piece), []);
  }
  assert.ok(given > 30, `${given} of 300`);
  assert.equal(masterLineOf(recipe, 'gem:perfect-jade', 'unburdened')?.id, 'unburdened');
  assert.equal(masterLineOf(recipeById('brigandine-jerkin:ebony'), 'gem:perfect-jade', 'unburdened'), null);
});

test('a piece crafted before gems mints from its record as it did: thorns, and never Unburdened', () => {
  const specialOf = (/** @type {number} */ seed) =>
    mintPiece(
      { recipe: 'cuirass:steel', quality: MASTERWORK, seed, version: MINT_V_GEMCRAFT - 2 },
      PROVENANCE,
    )?.affixes.find(LR.isProcAffix);
  assert.deepEqual(
    [5, 6, 7, 9].map((seed) => specialOf(seed)),
    [4, 4, 6, 4].map((value) => ({ id: 'thorns', value })),
  );
  for (let seed = 1; seed <= 200; seed++) assert.notEqual(specialOf(seed)?.id, 'unburdened');
});

test("the staff's item maker offers it by the piece's material, and drops it when the material changes to one it does not fit", () => {
  const offers = (/** @type {number} */ material) =>
    specialChoices({ group: 'Armor', templateIndex: CUIRASS, material }, []).some(
      (choice) => choice.id === 'unburdened',
    );
  assert.deepEqual([offers(ARMOR_MATERIAL.Steel), offers(ARMOR_MATERIAL.Leather)], [true, false]);
  const entry = { kind: 'line', id: 'unburdened', value: 20 };
  assert.equal(specialFits({ group: 'Armor', templateIndex: CUIRASS, material: ARMOR_MATERIAL.Chain }, entry), true);
  assert.equal(specialFits({ group: 'Armor', templateIndex: CUIRASS, material: ARMOR_MATERIAL.Leather }, entry), false);
});
