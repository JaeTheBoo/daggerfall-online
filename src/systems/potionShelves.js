// @ts-check
// A seller's potions online, where the game server rolls its shelf (game-server/src/stockRolls.js). Each is brewed at
// the seller's grade (net/potionGrades.js), so it carries a mix's record and the grade's worth. An Alchemist sells the
// staples and a few of its province's own, a general store Restore Health, and a hall's Buy Potions the staples.
import { BUILDING_TYPES } from '../world/buildingNames.js';
import { gradedPotion } from '../net/potionGrades.js';
import { mixGoodOf } from '../net/mixLaw.js';
import { stapleBottles, provinceOwnCount, provinceOwnEffects, storeHealthBottles } from '../net/potionShelfLaw.js';
import { mixedPotionOf } from './alchemyItems.js';

/** A seller as its shelf reads it: its grade's place in POTION_GRADES, its building's quality, its town's Prosperity
 *  today, and its region 0..70, null for none. @typedef {{ grade: number, quality: number, prosperity: number, region: number | null }} PotionSeller */

/**
 * A stack of `count` bottles of one effect brewed at `grade`, or none where the grade brews it too weak to count.
 * @param {string} effectId @param {number} grade @param {number} count @returns {any[]}
 */
function bottles(effectId, grade, count) {
  const potion = count > 0 ? gradedPotion(effectId, grade) : null;
  const item = potion && mixedPotionOf(mixGoodOf(potion.record, 1, potion.value));
  return item ? [{ ...item, stackCount: count }] : [];
}

/** The staples at the seller's grade, as many as its town's Prosperity stocks. @param {PotionSeller} seller */
export const staplePotions = (seller) => stapleBottles(seller.prosperity).flatMap(([effectId, count]) => bottles(effectId, seller.grade, count));

/**
 * The day's few of the seller's province's own, one bottle each, drawn on the shelf's dice from those its grade brews.
 * @param {PotionSeller} seller @param {() => number} rolls
 */
export function provincePotions(seller, rolls) {
  const pool = provinceOwnEffects(seller.region).filter((effectId) => gradedPotion(effectId, seller.grade));
  const out = [];
  for (let n = provinceOwnCount(seller.prosperity); n > 0 && pool.length > 0; n--) {
    const [effectId] = pool.splice(Math.floor(rolls() * pool.length), 1);
    out.push(...bottles(effectId, seller.grade, 1));
  }
  return out;
}

/**
 * The potions on a shop's counter shelf: an Alchemist's staples and its province's own, a general store's Restore
 * Health, none at another shop.
 * @param {number} buildingType @param {PotionSeller} seller @param {() => number} rolls
 */
export function shopPotions(buildingType, seller, rolls) {
  if (buildingType === BUILDING_TYPES.Alchemist) return [...staplePotions(seller), ...provincePotions(seller, rolls)];
  if (buildingType === BUILDING_TYPES.GeneralStore) return bottles('restoreHealth', seller.grade, storeHealthBottles(seller.quality));
  return [];
}
