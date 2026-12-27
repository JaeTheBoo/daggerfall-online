// @ts-check
// What a seller's potion shelf holds online: the grade its building and its town earn, the staples a busy town stocks
// more of, and the potions its province's own ingredients make. The game server rolls the shelves
// (game-server/src/stockRolls.js) and systems/potionShelves.js mints them. Pure: no clock, no DOM, no network.
import { MIX_EFFECTS, MIX_INGREDIENTS } from './mixTables.js';
import { atHome, landsOfRegion } from './ingredientHomes.js';

/** The least score of each grade, Novice first, as potionGrades.js POTION_GRADES orders them. */
export const SELLER_GRADE_FROM = Object.freeze([0, 12, 20, 28]);
/** A town's blocks earn a point each this many, to at most SELLER_TOWN_MOST points. */
export const SELLER_BLOCKS_A_POINT = 4;
export const SELLER_TOWN_MOST = 16;
/** A building's quality, as the game's files hold it. */
export const SELLER_QUALITY_MOST = 20;
/** The scale of a town's Prosperity (net/townEconLaw.js). */
const PROSPERITY_MOST = 100;

/** The staples, as every seller of them stocks them. */
export const POTION_STAPLES = Object.freeze(['restoreHealth', 'restoreMagicka', 'restoreFatigue', 'curePoison', 'cureCommonDisease']);

/** `v` held to 0..most, a whole number; anything not a number is 0. @param {unknown} v @param {number} most */
const held = (v, most) => Math.max(0, Math.min(most, Math.floor(Number.isFinite(v) ? /** @type {number} */ (v) : 0)));

/**
 * A seller's score: its building's quality, plus a point for every SELLER_BLOCKS_A_POINT of its town's blocks.
 * @param {number} quality @param {number} blocks
 */
export const sellerScore = (quality, blocks) =>
  held(quality, SELLER_QUALITY_MOST) + Math.min(SELLER_TOWN_MOST, Math.floor(held(blocks, Infinity) / SELLER_BLOCKS_A_POINT));

/** The grade a score earns, its place in POTION_GRADES. @param {number} score */
export function gradeOfScore(score) {
  let grade = 0;
  SELLER_GRADE_FROM.forEach((from, i) => {
    if (score >= from) grade = i;
  });
  return grade;
}

/** The grade of a seller of `quality` in a town of `blocks`. @param {number} quality @param {number} blocks */
export const sellerGrade = (quality, blocks) => gradeOfScore(sellerScore(quality, blocks));

/**
 * The bottles of each staple at Prosperity `prosperity`: Restore Health 2 + Prosperity/20, Restore Magicka and Restore
 * Fatigue 1 + Prosperity/34, and one of each cure.
 * @param {number} prosperity @returns {ReadonlyArray<readonly [string, number]>}
 */
export function stapleBottles(prosperity) {
  const p = held(prosperity, PROSPERITY_MOST);
  const restore = 1 + Math.floor(p / 34);
  return Object.freeze([
    Object.freeze(/** @type {const} */ (['restoreHealth', 2 + Math.floor(p / 20)])),
    Object.freeze(/** @type {const} */ (['restoreMagicka', restore])),
    Object.freeze(/** @type {const} */ (['restoreFatigue', restore])),
    Object.freeze(/** @type {const} */ (['curePoison', 1])),
    Object.freeze(/** @type {const} */ (['cureCommonDisease', 1])),
  ]);
}

/** How many of its province's own an Alchemist stocks at Prosperity `prosperity`, one bottle each. @param {number} prosperity */
export const provinceOwnCount = (prosperity) => 2 + Math.floor(held(prosperity, PROSPERITY_MOST) / 34);

/** A general store's bottles of Restore Health at its building's quality. @param {number} quality */
export const storeHealthBottles = (quality) => 1 + Math.floor(held(quality, SELLER_QUALITY_MOST) / 10);

/** @type {Map<string, readonly string[]>} by the lands a region stands in */
const ownByLands = new Map();

/**
 * A province's own potions: every helpful effect but the staples that two or more ingredients at home in `region`
 * share, in the order a potion lists them. A Bay region's are its side's and the Bay's.
 * @param {number | null} region @returns {readonly string[]}
 */
export function provinceOwnEffects(region) {
  const lands = landsOfRegion(region).join('|');
  const kept = ownByLands.get(lands);
  if (kept) return kept;
  /** @type {Map<string, number>} */
  const sharing = new Map();
  for (const ingredient of MIX_INGREDIENTS)
    if (atHome(ingredient.template, region)) for (const id of new Set(ingredient.effects)) sharing.set(id, (sharing.get(id) ?? 0) + 1);
  const own = Object.freeze(
    MIX_EFFECTS.filter((e) => e.potion && !e.harmful && !POTION_STAPLES.includes(e.id) && (sharing.get(e.id) ?? 0) >= 2).map((e) => e.id),
  );
  ownByLands.set(lands, own);
  return own;
}
