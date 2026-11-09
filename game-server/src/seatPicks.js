// The locks each character picked in a room, kept on the room for its life, so a lock counts once whatever the seat
// that picked it: a second seat of the same character finds the lock already counted. Only the room's own relock
// lets a lock count again; a record that puts a lock back on is a seat's word. The picks that snapped on a lock
// count with it, but in the room's life no more than the most lockpicks the character's records held there.
import { lockpickCount } from '../../src/systems/lockpick/lockpickItem.js';
import { SKILLS } from '../../src/systems/skills.js';
import { pickLot } from './acts.js';
import { tallyUse, decline } from './seatEvents.js';

/** The key a character's picks are kept under: its account and its realm character. */
const lotKeyOf = (seat) => `${seat.account ?? ''}\n${seat.ci ?? ''}`;

/** The picks of `seat`'s character in `room`, made the first time it asks. */
export function picksOf(room, seat) {
  const key = lotKeyOf(seat);
  let lot = room.picks.get(key);
  if (!lot) room.picks.set(key, (lot = pickLot()));
  return lot;
}

/** How many of `snaps` snapped picks count, held to the most lockpicks a record of the character held in the room. */
export function snapsOwed(lot, sheet, snaps) {
  lot.most = Math.max(lot.most, lockpickCount(sheet?.items));
  const owed = Math.max(0, Math.min(Math.trunc(snaps) || 0, lot.most - lot.snapped));
  lot.snapped += owed;
  return owed;
}

/**
 * A seat's count of its picks, in a room whose foes the server runs: Lockpicking for each lock, and for each snap the
 * record's lockpicks allow. A lock counted before and snaps past the lockpicks earn nothing, declined and logged.
 */
export function pickCount(room, seat, lot) {
  return (/** @type {number} */ n, snaps = 0, again = 0) => {
    if (!room.foes || seat.unserved) return;
    if (again > 0) decline(seat, 'a lock it picked before');
    const owed = snapsOwed(lot, seat.sheet, snaps);
    if (owed < snaps) decline(seat, 'snaps past its lockpicks');
    if (n + owed > 0) tallyUse(seat, SKILLS.Lockpicking, n + owed);
  };
}

/** The room relocked the door `key` by its own action: each character may count a pick of it once more. */
export function relocked(room, key) {
  for (const lot of room.picks.values()) lot.locks.delete(key);
}
