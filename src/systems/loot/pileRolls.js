// @ts-check
// The lists a page lays as a scene's own container, rolled by one copy of the game's chain: a tavern's or a hall's
// treasure pile and a World of Daggerfall camp's pile. Each page roll and the stock's (game-server/src/stockRolls.js)
// call these, so the server's list is the one the page would have rolled on the same dice.
import { generateItems as generateLootItems, addPileLootExtras, DUNGEON_LOOT_KEYS } from './loot.js';
import { rollLootRarity, pileSource, INTERIOR_RARITY_TIER, stampWonWeapons, dungeonRarityTier } from './lootRarity.js';
import { BUILDING_TYPES } from '../../world/buildingNames.js';
import { THIEVES_GUILD_FACTION_ID, DARK_BROTHERHOOD_FACTION_ID } from '../crimeGuilds.js';
import { WOD_LOOT_LOCATION_INDEX as CAMP_LOOT_LOCATION_INDEX } from '../../world/worldOfDaggerfall/wodSpawner.js';

/** Whether a building stands treasure piles at its markers: a Tavern, or a hall of the Thieves Guild or the Dark
 *  Brotherhood. @param {number | null | undefined} type @param {number | null | undefined} factionId */
export const treasureHall = (type, factionId) =>
  type === BUILDING_TYPES.Tavern || factionId === THIEVES_GUILD_FACTION_ID || factionId === DARK_BROTHERHOOD_FACTION_ID;

/**
 * A treasure pile at a location of `locationType`, as a marker stands it: the matrix, its map, potion and recipe
 * tail, then the rarity and the sigils. A type off the table stands an empty pile.
 * @param {number} locationType @param {{ level: number, gender: string, luck?: number, rolls?: () => number }} who
 */
export function treasurePileItems(locationType, { level, gender, luck = 50, rolls = Math.random }) {
  const lootKey = DUNGEON_LOOT_KEYS[locationType] ?? '-';
  const items = addPileLootExtras(generateLootItems(lootKey, { level, gender }, rolls), lootKey, rolls, { locationIndex: locationType, luck, level });
  rollLootRarity(items, pileSource(INTERIOR_RARITY_TIER), { rolls, luck, level });
  stampWonWeapons(items, 1, { rolls });
  return items;
}

/**
 * A camp's pile as the mod's spawner stands it, twice the matrix where a Bounty stands over the camp.
 * @param {{ level: number, gender: string, luck?: number, bounty?: boolean, rolls?: () => number }} who
 */
export function campPileItems({ level, gender, luck = 50, bounty = false, rolls = Math.random }) {
  const lootKey = DUNGEON_LOOT_KEYS[CAMP_LOOT_LOCATION_INDEX];
  const items = generateLootItems(lootKey, { level, gender }, rolls);
  if (bounty) items.push(...generateLootItems(lootKey, { level, gender }, rolls));
  addPileLootExtras(items, lootKey, rolls, { locationIndex: CAMP_LOOT_LOCATION_INDEX, luck, level });
  rollLootRarity(items, pileSource(dungeonRarityTier(CAMP_LOOT_LOCATION_INDEX)), { rolls, luck, level });
  stampWonWeapons(items, 1, { rolls });
  return items;
}
