// @ts-check
// How much a dungeon's treasure piles hold for its day: its roll says poor, normal or rich (dungeonDayRoll.js), and the
// one roll of a pile (scenes/roomBaseRoll.js rollPileLoot), the page's and the game server's alike, reads it here. It
// moves how many pieces a pile holds and its gold, never how rare a piece is, and no foe's body: a body's loot is its
// foe's own. A dungeon laid from no roll is normal, and so is every dungeon of the Bay's.
import { isGoldPieces } from '../../systems/inventory.js';
import { dayRollOf } from './dungeonDayRoll.js';

/** How much a pile of each richness holds beside a normal one. With as many poor dungeons as rich, a day's piles hold
 *  as much on the whole as if none were either. */
export const RICHNESS_LOOT = Object.freeze({ poor: 0.5, normal: 1, rich: 1.5 });

/**
 * How much a location's piles hold beside a normal dungeon's: its day's roll's richness, 1 with no roll.
 * @param {any} location a location as the world builds it
 * @returns {number}
 */
export const richnessOf = (location) =>
  RICHNESS_LOOT[/** @type {keyof typeof RICHNESS_LOOT} */ (dayRollOf(location)?.roll?.richness)] ?? 1;

/**
 * A pile's gold at a richness: each gold stack's count times `richness`, never under one piece; every other item as it
 * was.
 * @param {any[]} items @param {number} richness
 * @returns {any[]}
 */
export const richerGold = (items, richness) =>
  richness === 1
    ? items
    : items.map((item) =>
        isGoldPieces(item) ? { ...item, stackCount: Math.max(1, Math.round((item.stackCount ?? 1) * richness)) } : item,
      );
