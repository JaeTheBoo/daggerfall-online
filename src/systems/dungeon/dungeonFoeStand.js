// @ts-check
// What a foe wears for the dungeon it stands in, over its marks and its scaling: the limit on its hits, in every
// dungeon, and far from a city what makes its kind tougher. The page's dungeon build and the game server's room build
// both call this one rule, so a foe is the same on every machine. Not a DFU member.
import { limitBlowsOf } from '../../combat/foeBlowLimit.js';
import { wearFarStats } from '../../characters/farFoeStats.js';
import { madeLevelOf } from '../madeLevel.js';
import { isArenaFloor } from '../../world/arena/arenaFloor.js';

/**
 * Whether the foes of `location` have their hits limited: a dungeon's. A building's do not, nor do those of the arena's
 * sand and of the levels made for a gate or a breach, which are measured for their own fights. Nor do those of one of
 * Cyrodiil's elite halls, whose tier makes them deadly on purpose.
 * @param {any} location a location as the world builds it
 */
export const limitsBlowsAt = (location) =>
  Number.isInteger(location?.mapTableData?.dungeonType) &&
  location.building !== true &&
  !location.wildHall &&
  madeLevelOf(location) === null &&
  !isArenaFloor(location);

/**
 * Stands `entity`, built from `record`, in the dungeon at `location`. A foe whose record names its level, and an ally
 * of the player's, keep their own strength.
 * @param {any} entity @param {any} record its layout's record, or the one its page asked for it by
 * @param {any} location @param {number} farGrade how far from a city it stands @param {number} level its player's
 * @param {number} [roomLevel] the level the dungeon's own foes stand at, where a page asked for this one by its own
 */
export function standInDungeon(entity, record, location, farGrade, level, roomLevel = level) {
  if (!entity || !limitsBlowsAt(location)) return;
  limitBlowsOf(entity, roomLevel);
  if (record.level != null || record.allied || record.ally) return;
  wearFarStats(entity, record.mobileType, farGrade, level);
}
