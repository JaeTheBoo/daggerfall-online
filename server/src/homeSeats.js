// @ts-check
// The relay's rooms tell a realm character's home where it sits: each seat and unseat in a place room (a town, a
// building, a dungeon), as an internal ask with the vault's key, as the game server's events are. The home keeps the
// rooms and an act with a place (actKinds.js SEATED_KINDS) checks that the character sits there. Social and chat rooms
// are not told. A fall the Wild signs is told too, so the home files what the fallen held then (fallSnap.js).
import { askHome, charHomesOn } from './characterHome.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';

/** The rooms a home keeps for its character, the newest: a page sits in one, and a moment in two. */
export const SEAT_ROOMS_MAX = 8;
/** A place room as roomKeyFor (src/net/online.js) keys one: a town, a building or a dungeon, past the Bay too. */
const PLACE_ROOM_RE = /^(town|interior|dungeon):[\w.:~-]{1,160}$/;
/** Whether `key` is a place room a home keeps. @param {unknown} key */
export const seatRoomOk = (key) => typeof key === 'string' && PLACE_ROOM_RE.test(key);
/** Whether a seat in `rooms` stands where a bank's or a shipyard's act asks: a town, or a building in one. @param {string[]} rooms */
export const seatedInTown = (rooms) => rooms.some((r) => r.startsWith('town:') || r.startsWith('interior:'));

/**
 * The room `room` tells the home of the realm character `a` names that it sat down (`on`) or left. Unawaited: a home
 * away loses the tell, and an act asks again once the next seat is told.
 * @param {any} room the relay's Room @param {any} a the socket's attachment @param {boolean} on
 */
export function tellSeat(room, a, on) {
  const env = room?.env;
  if (!charHomesOn(env) || !env.CHARACTERS || typeof a?.ci !== 'string' || !REALM_CHARACTER_RE.test(a.ci)) return;
  if (!seatRoomOk(a.key)) return;
  void askHome(env, a.ci, { t: 'seat', room: a.key, on }).catch(() => null);
}

/**
 * A fall the Wild signed, told to the fallen's home at the receipt's time `i` (seconds), so the home files what the
 * character held as it fell. @param {any} env @param {unknown} ci @param {number} i
 */
export function tellFall(env, ci, i) {
  if (!charHomesOn(env) || !env.CHARACTERS || typeof ci !== 'string' || !REALM_CHARACTER_RE.test(ci)) return;
  void askHome(env, ci, { t: 'fall', i }).catch(() => null);
}
