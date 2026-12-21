// @ts-check
// Which roll a dungeon room is laid from, read off its key, an instance's too. A rerolled dungeon's day room names its
// day, and the account service keeps that day's roll (dayRollReads.js). A spawn's room on its own roll names
// OWN_ROLL_DAY, and its roll is worked out here. Any other room names no day and stands on its map id's own layout.
import { dungeonRoomDayOf } from '../../src/net/instanceRoom.js';
import { isRerollingId } from '../../src/net/madeDungeonIds.js';
import { ownSpawnEntryOf, OWN_ROLL_DAY } from '../../src/world/dungeon/spawnOfDay.js';

const DUNGEON_MAP_ID = /^dungeon:m(\d{1,10})(?:\.|$)/;

/**
 * The map id a dungeon room's key names, an instance's too, or null for a key that names no dungeon.
 * @param {unknown} roomKey
 * @returns {?number}
 */
export function dungeonRoomIdOf(roomKey) {
  const match = typeof roomKey === 'string' ? DUNGEON_MAP_ID.exec(roomKey) : null;
  return match ? Number(match[1]) : null;
}

/**
 * The day's roll the account service must give before room `roomKey` can be laid: its dungeon's map id and the day,
 * or null for a room that names no day, a spawn's own roll, or a dungeon that never rerolls.
 * @param {unknown} roomKey
 * @returns {?{ id: number, day: number }}
 */
export function dayRollToRead(roomKey) {
  const id = dungeonRoomIdOf(roomKey);
  const day = dungeonRoomDayOf(roomKey);
  if (id === null || day === null || day === OWN_ROLL_DAY || !isRerollingId(id)) return null;
  return { id, day };
}

/**
 * The roll room `roomKey` is laid from (src/world/dungeon/dungeonDayRoll.js): null for its map id's own layout, a
 * spawn's own roll, or `readRoll` where it is the roll of the day the room names. Undefined where the room names a
 * day and no roll for it is in hand, so it cannot be laid.
 * @param {unknown} roomKey
 * @param {?{ day: number, roll: object }} [readRoll] the day's roll as the account service gave it
 * @returns {?{ day: number, roll: object } | undefined}
 */
export function roomLaidRoll(roomKey, readRoll = null) {
  const day = dungeonRoomDayOf(roomKey);
  if (day === null) return null;
  if (day === OWN_ROLL_DAY) return ownSpawnEntryOf(dungeonRoomIdOf(roomKey) ?? 0) ?? undefined;
  return readRoll?.day === day && readRoll.roll && typeof readRoll.roll === 'object' ? readRoll : undefined;
}
