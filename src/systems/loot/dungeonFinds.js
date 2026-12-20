// @ts-check
// A dungeon pile's own finds, online: what its kind of dungeon holds and its ground's province keeps. Tombs hold
// Bonemeal and Gravedust. Daggerfall has no Dwemer ruin, so a Mine in Scrap Metal's homes stands for one, and a
// Ruined Castle in High Rock for Rivenspire's Ayleid ruins and their Crimson Moonflower. Each Grandmaster apparatus is
// found in its one province's dungeons. A pile rolls these after its own list, so the list rolls as before. Both the
// page and the game server roll a room's piles through scenes/roomBaseRoll.js.
import { atHome } from '../../net/ingredientHomes.js';
import { mixIngredientOf } from '../../net/mixLaw.js';
import { theatreOfRegion } from '../../formats/mapsTables.js';
import { templateGroups } from '../item/itemLaw.js';
import { setItemFields, mintCondition } from '../item/itemTemplates.js';
import { PART_CHANCE_BY_TIER } from './foeParts.js';

/** The dungeon kinds the finds name (DFRegion.DungeonTypes, formats/mapsFile.js DUNGEON_TYPES). */
export const FIND_DUNGEONS = Object.freeze({ Crypt: 0, Mine: 5, RuinedCastle: 11, Cemetery: 18 });
const TOMBS = Object.freeze([FIND_DUNGEONS.Crypt, FIND_DUNGEONS.Cemetery]);

/**
 * The ingredients a pile may hold by its dungeon's kind, each where it is at home (net/ingredientHomes.js): Bonemeal,
 * Gravedust, Scrap Metal and Crimson Moonflower.
 * @type {ReadonlyArray<{ template: number, dungeons: readonly number[] }>}
 */
export const PILE_INGREDIENTS = Object.freeze([
  Object.freeze({ template: 720, dungeons: TOMBS }),
  Object.freeze({ template: 727, dungeons: TOMBS }),
  Object.freeze({ template: 730, dungeons: Object.freeze([FIND_DUNGEONS.Mine]) }),
  Object.freeze({ template: 809, dungeons: Object.freeze([FIND_DUNGEONS.RuinedCastle]) }),
]);

/** Each Grandmaster apparatus by the province whose dungeons hold it, by theatre: the Mortar and Pestle in Morrowind,
 *  the Alembic in Summerset, the Retort in Cyrodiil, the Calcinator in Black Marsh. */
export const GRANDMASTER_HOMES = Object.freeze(new Map([[4, 703], [5, 707], [9, 711], [8, 715]]));
/** A pile's chance in 1,000 to hold its province's Grandmaster apparatus. */
export const GRANDMASTER_CHANCE = 5;

/** A pile's chance in 100 to hold an ingredient: a body's at the ingredient's rarity (foeParts.js). @param {number} template */
export const pileIngredientChance = (template) => PART_CHANCE_BY_TIER[(mixIngredientOf(template)?.tier ?? 0) - 1] ?? 0;

/**
 * The finds of one pile in a dungeon of `dungeonType` on ground of `region`, bare. One roll a find the place may hold.
 * @param {number} dungeonType @param {number | null} region @param {() => number} rolls
 * @returns {Array<{ group: string, templateIndex: number }>}
 */
export function rollDungeonFinds(dungeonType, region, rolls) {
  const finds = [];
  const find = (/** @type {number} */ templateIndex) => finds.push({ group: templateGroups(templateIndex)[0], templateIndex });
  for (const { template, dungeons } of PILE_INGREDIENTS) {
    if (!dungeons.includes(dungeonType) || !atHome(template, region)) continue;
    if (rolls() * 100 < pileIngredientChance(template)) find(template);
  }
  const apparatus = region === null ? undefined : GRANDMASTER_HOMES.get(theatreOfRegion(region));
  if (apparatus !== undefined && rolls() * 1000 < GRANDMASTER_CHANCE) find(apparatus);
  return finds;
}

/**
 * Adds a pile's finds to its items, minted. @param {any[]} items @param {number} dungeonType
 * @param {number | null} region @param {() => number} rolls
 */
export function carryDungeonFinds(items, dungeonType, region, rolls) {
  for (const find of rollDungeonFinds(dungeonType, region, rolls)) items.push(mintCondition(setItemFields(find)));
}
