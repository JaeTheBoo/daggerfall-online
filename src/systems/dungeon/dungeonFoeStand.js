// @ts-check
// What a foe wears for the dungeon it stands in, over its marks and its scaling: its pack's share of its rewards, an
// elite's or a champion's health for its player's level, and far from a city, what makes its kind tougher. The page's
// dungeon build and the game server's room build both call this one rule, so a foe is the same on every machine. Not a
// DFU member.
import { wearFarStats } from '../../characters/farFoeStats.js';
import { wearMarkedHealth } from '../harderFoes.js';
import { wearPackShare } from '../packGrowth.js';
import { madeLevelOf } from '../madeLevel.js';
import { isArenaFloor } from '../../world/arena/arenaFloor.js';

/**
 * Whether the foes of `location` can be raised for its distance: a dungeon's. A building's cannot, nor can those of the
 * arena's sand and of the levels made for a gate or a breach, which are measured for their own fights. Nor can those of
 * one of Cyrodiil's elite halls, whose tier sets their strength.
 * @param {any} location a location as the world builds it
 */
export const raisesFoesAt = (location) =>
  Number.isInteger(location?.mapTableData?.dungeonType) &&
  location.building !== true &&
  !location.wildHall &&
  madeLevelOf(location) === null &&
  !isArenaFloor(location);

/**
 * Stands `entity`, built from `record`, in the dungeon at `location`. A foe whose record names its level, and an ally
 * of the player's, keep their own strength, and an Abyss Dungeon's elites and champions have their own scale.
 * @param {any} entity @param {any} record its layout's record, or the one its page asked for it by
 * @param {any} location @param {number} farGrade how far from a city it stands @param {number} level its player's
 */
export function standInDungeon(entity, record, location, farGrade, level) {
  if (!entity) return;
  wearPackShare(entity, record);
  if (!raisesFoesAt(location)) return;
  if (record.level != null || record.allied || record.ally) return;
  if (!record.superTier) wearMarkedHealth(entity);
  wearFarStats(entity, record.mobileType, farGrade, level);
}
