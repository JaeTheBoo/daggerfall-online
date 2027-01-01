// @ts-check
// The Magic piece that enemies and treasure drop where Daggerfall's tables roll a ready-made magic item: a weapon, a
// piece of armour, a garment or an accessory with a Magic piece's own affixes, which can be salvaged as any Magic piece
// can. With loot rarity off, the ready-made item drops as it does in Daggerfall. Shops, guilds and quests make their
// ready-made items by loot.js themselves, and keep them.
import { mintCondition, setItemFields } from '../item/itemTemplates.js';
import {
  createRandomArmor,
  createRandomClothing,
  createRandomJewellery,
  createRandomWeapon,
  createRegularMagicItem,
} from './loot.js';
import {
  applyRarity,
  lastPass,
  lootRarityOn,
  moreSocketsPass,
  rarityEligible,
  socketPass,
  techniquePass,
} from './lootRarity.js';

/** Who the loot is rolled for. @typedef {{ level: number, gender: any }} LootRoller */

/** What a piece may be, each as likely as the others. */
const BASES = Object.freeze([
  (/** @type {LootRoller} */ who, /** @type {() => number} */ rolls) => createRandomWeapon(who.level, rolls),
  (/** @type {LootRoller} */ who, /** @type {() => number} */ rolls) => createRandomArmor(who.level, rolls),
  (/** @type {LootRoller} */ who, /** @type {() => number} */ rolls) => createRandomClothing(who.gender, rolls),
  (/** @type {LootRoller} */ _who, /** @type {() => number} */ rolls) => createRandomJewellery(rolls),
]);
/** How often a base that can hold no affix (an arrow, a wand) is drawn again before a suit of armour stands in for it. */
const BASE_DRAWS = 64;

/** A plain piece that can hold affixes. @param {LootRoller} who @param {() => number} rolls */
function drawBase(who, rolls) {
  for (let draw = 0; draw < BASE_DRAWS; draw++) {
    const piece = mintCondition(setItemFields(BASES[Math.floor(rolls() * BASES.length)](who, rolls)));
    if (rarityEligible(piece)) return piece;
  }
  return mintCondition(setItemFields(createRandomArmor(who.level, rolls)));
}

/** A Magic piece, with the affixes, technique and sockets a found one may have. @param {LootRoller} who @param {() => number} rolls */
function rollMagicPiece(who, rolls) {
  const piece = applyRarity(drawBase(who, rolls), 'magic', rolls);
  lastPass([piece], rolls);
  socketPass([piece], rolls);
  moreSocketsPass([piece], rolls);
  techniquePass([piece], rolls);
  return piece;
}

/**
 * What drops where a loot table rolls a magic item.
 * @param {readonly any[]} templates the ready-made items of MAGIC.DEF @param {LootRoller} who @param {() => number} rolls
 */
export const rollMagicDrop = (templates, who, rolls) =>
  lootRarityOn() ? rollMagicPiece(who, rolls) : createRegularMagicItem(templates, who.level, who.gender, rolls);
