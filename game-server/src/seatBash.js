// @ts-check
// A front door a seat bashed in the street (the `deed` frame's `bs`, src/net/gsBashLaw.js), rolled on the room's dice
// as PlayerActivate.ActivateStaticDoor rolls its two bash arms (gsBashLaw.js bashRolled, the page's own rule): a
// door not standing open gives on `FailedRoll(25 - lock)`, a failure noticed 10 in 100 as the attempt; a door that
// gave or stood open noticed 10 in 100 as the full breaking in, unless a shop's quality box defers the roll. The
// crime noticed is told to the character's home (seatCrimes.js), which keeps it where it holds the law. The door must
// be one the street's game files hold; its lock is theirs where they draw the town as the page does, else the page's.
// Whether the door stood open, and the box, are the page's word: either only makes a bash graver or as DFU rolls it.
import { bashRolled } from '../../src/net/gsBashLaw.js';
import { decline } from './seatEvents.js';
import { frontDoorHeld, frontDoorLock } from './frontDoors.js';
import { tellCrime } from './seatCrimes.js';

/**
 * A bash `d` (gsBashLaw.js readGsBash) by `seat` in `room`, answered on the seat's socket. Answers the rolls, or null
 * for a door the street does not hold. @param {any} room @param {any} seat
 * @param {{ q: number, m: string, o: number, lv: number, g: number }} d
 * @returns {{ open: boolean, crime: number } | null}
 */
export function seatBash(room, seat, d) {
  const held = !!room.level?.field && frontDoorHeld(room.level, d.m);
  if (!held) {
    decline(seat, room.level?.field ? 'a bash on a front door its street does not hold' : 'a bash away from the street');
    seat.send?.({ t: 'deed', k: 'bs', q: d.q, ok: 0, n: 0, no: 1 });
    return null;
  }
  const read = frontDoorLock(room.level, d.m);
  const lock = read ? read.lock : d.lv;
  const deferred = d.g === 1 && (read ? read.shop : true);
  const r = bashRolled(lock, d.o === 1, deferred, room.foes?.rolls ?? Math.random);
  seat.send?.({ t: 'deed', k: 'bs', q: d.q, ok: r.open ? 1 : 0, n: r.crime ? 1 : 0 });
  if (r.crime) tellCrime(seat, r.crime);
  return r;
}
