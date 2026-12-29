// @ts-check
// The Magic piece that drops in the place of Daggerfall's ready-made magic items (src/systems/loot/magicPiece.js): a
// lawful Magic piece of four sorts, which can be salvaged and rolls no second rarity.
import '../../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { itemFindings } from '../../../src/systems/item/itemLaw.js';
import * as LR from '../../../src/systems/loot/lootRarity.js';
import { rollMagicDrop } from '../../../src/systems/loot/magicPiece.js';
import '../../../src/systems/loot/supportPowers.js';
import { salvageRefusal } from '../../../src/systems/reforge.js';
import { _resetForTests, setPref } from '../../../src/systems/uiPrefs.js';
import { seededRng } from '../../../src/systems/wind/wind.js';

const DROPS = 2000;
const WHO = Object.freeze({ level: 12, gender: 'male' });
/** One of MAGIC.DEF's ready-made items. */
const TEMPLATES = [
  {
    name: 'Ring of Testing',
    type: 0,
    group: 25,
    groupItems: 135,
    enchantments: [{ type: 10, param: 1 }],
    uses: 10,
    value: 100,
    material: 0,
  },
];
const drops = () => {
  const rolls = seededRng(77);
  return Array.from({ length: DROPS }, () => rollMagicDrop(TEMPLATES, WHO, rolls));
};

beforeEach(() => {
  _resetForTests();
  setPref('lootRarity', true);
});
afterEach(() => _resetForTests());

test('each is a lawful Magic piece with affixes and no ready-made enchantment', () => {
  for (const piece of drops()) {
    assert.equal(piece.rarity, 'magic');
    assert.ok(LR.ownAffixes(piece).length >= 1);
    assert.equal(piece.magic, undefined);
    assert.ok(!piece.enchantments?.length, JSON.stringify(piece));
    assert.deepEqual(itemFindings(piece), [], JSON.stringify(piece));
    assert.ok(piece.currentCondition > 0 && piece.currentCondition === piece.maxCondition);
  }
});

test('a weapon, armour, a garment and an accessory are equally likely', () => {
  const sorts = { Weapons: 0, Armor: 0, Clothing: 0, Jewellery: 0 };
  for (const piece of drops())
    sorts[/** @type {keyof typeof sorts} */ (LR.isGarment(piece) ? 'Clothing' : piece.group)]++;
  for (const [sort, count] of Object.entries(sorts))
    assert.ok(count > DROPS * 0.2 && count < DROPS * 0.3, `${sort}: ${count}`);
});

test('it can be salvaged as any Magic piece can, and it rolls no second rarity', () => {
  for (const piece of drops().slice(0, 200)) {
    assert.equal(salvageRefusal(piece), null, piece.name);
    assert.equal(LR.rarityEligible(piece), false);
    const [same] = LR.rollLootRarity([structuredClone(piece)], LR.pileSource(20, true), {
      rolls: () => 0,
      luck: 100,
      find: 1,
      level: 30,
    });
    assert.deepEqual(same, piece);
  }
});
