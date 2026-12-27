// @ts-check
// An Alchemist's stock by place, online, where the game server rolls a shelf and names its region
// (game-server/src/stockRolls.js). An ingredient is stocked at its homes by Daggerfall's stock law, and away from them
// at a share of its chance and dearer (net/ingredientHomes.js). Its dice are the same either way, so every other piece
// on the shelf rolls as it did. The Alchemist also sells Alchemy's own goods: the three ingredients only an Alchemist
// sells, on each shelf, and the Apprentice apparatus on its counter. Offline, and with no region, the shelf is DFU's.
import { BUILDING_TYPES } from '../world/buildingNames.js';
import { dice100 } from '../combat/formulas.js';
import { atHome } from '../net/ingredientHomes.js';
import { MIX_APPARATUS } from '../net/mixTables.js';
import { isOnlinePage } from './online/onlineLane.js';
import { templateByIndex } from './item/itemTemplates.js';

/** Away from its homes an ingredient is stocked at this share of its chance, at this many times its price. */
export const FAR_STOCK_SHARE = 0.25;
export const FAR_PRICE_MULT = 2;
/** The ingredients an Alchemist alone sells: Sload Soap, Powdered Mother of Pearl and Jarrin Root. */
export const ALCHEMIST_OWN = Object.freeze([733, 780, 804]);
/** Their stock chance, as a group's in Daggerfall's pair tables: the Alchemist's Miscellaneous Ingredients 2. */
export const ALCHEMIST_OWN_CHANCE = 0x1e;
/** The group Alchemy's own templates stand in, as item/itemLaw.js templateGroups names a custom row's. */
export const ALCHEMY_GROUP = 'UselessItems2';
/** The apparatus every Alchemist's counter holds: the Apprentice set. */
export const APPRENTICE_APPARATUS = Object.freeze(MIX_APPARATUS.filter((tool) => tool.tier === 'apprentice').map((tool) => tool.template));
/** The better sets, each on the counter of an Alchemist of at least its grade (net/potionGrades.js POTION_GRADES). */
export const GRADED_APPARATUS = Object.freeze([
  Object.freeze({ tier: 'journeyman', grade: 2 }),
  Object.freeze({ tier: 'master', grade: 3 }),
]);

/** The apparatus on the counter of an Alchemist of `grade`: the Apprentice set, and each better set its grade reaches. @param {number} grade */
export const counterApparatus = (grade) => [
  ...APPRENTICE_APPARATUS,
  ...GRADED_APPARATUS.filter((set) => grade >= set.grade).flatMap((set) => MIX_APPARATUS.filter((tool) => tool.tier === set.tier).map((tool) => tool.template)),
];

/**
 * The region an Alchemist's shelf is stocked by place in, or null where it is not: another shop, offline, or no region.
 * @param {number} buildingType @param {number | null | undefined} region
 */
export const alchemistRegion = (buildingType, region) =>
  buildingType === BUILDING_TYPES.Alchemist && Number.isInteger(region) && isOnlinePage() ? /** @type {number} */ (region) : null;

/**
 * A piece's stock chance on a shelf stocked by place in `region`: its own at its homes, a share of it away from them.
 * @param {number} chance @param {number} templateIndex @param {number | null} region
 */
export const placeStockChance = (chance, templateIndex, region) =>
  region === null || atHome(templateIndex, region) ? chance : Math.trunc(chance * FAR_STOCK_SHARE);

/**
 * Alchemy's own goods for one shelf in `region`: each of the Alchemist's own ingredients on its stock roll, by the
 * shelf's quality, and on the counter the apparatus its grade sells, from no roll. One roll an ingredient whose rarity
 * the quality reaches. Bare pieces, `{ group, templateIndex }`, for the shelf to mint.
 * @param {number} region @param {number} quality @param {number} shelfIndex @param {() => number} rolls @param {number} [grade]
 * @returns {Array<{ group: string, templateIndex: number }>}
 */
export function alchemistOwnStock(region, quality, shelfIndex, rolls, grade = 0) {
  const piece = (/** @type {number} */ templateIndex) => ({ group: ALCHEMY_GROUP, templateIndex });
  const out = [];
  for (const templateIndex of ALCHEMIST_OWN) {
    const rarity = templateByIndex(templateIndex)?.rarity ?? Infinity;
    if (rarity > quality) continue;
    const chance = placeStockChance(Math.trunc((ALCHEMIST_OWN_CHANCE * 5 * (21 - rarity)) / 100), templateIndex, region);
    if (dice100(chance, rolls())) out.push(piece(templateIndex));
  }
  if (shelfIndex === 0) out.push(...counterApparatus(grade).map(piece));
  return out;
}

/**
 * Prices a shelf's pieces away from their homes in `region` at FAR_PRICE_MULT times their value.
 * @param {Array<{ templateIndex: number, value?: number }>} items @param {number} region
 */
export function priceAwayFromHome(items, region) {
  for (const it of items) if (Number.isFinite(it.value) && !atHome(it.templateIndex, region)) it.value = /** @type {number} */ (it.value) * FAR_PRICE_MULT;
}
