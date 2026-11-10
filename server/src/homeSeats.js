// @ts-check
// The relay's rooms tell a realm character's home where it sits: each seat and unseat in a place room (a town, a
// building, a dungeon), and the world cell its pose stands in on the road, as an internal ask with the vault's key, as
// the game server's events are. The home keeps the rooms and an act with a place (actKinds.js SEAT_OF) checks that the
// character sits there. Social and chat rooms are not told. A fall the Wild signs is told too, so the home files what
// the fallen held then (fallSnap.js).
import { askHome, charHomesOn } from './characterHome.js';
import { inCover } from './cellNodes.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { cellRoomOfWire, isCellRoom } from '../../src/net/wire.js';

/** The rooms a home keeps for its character, the newest: a page sits in one, and a moment in two. */
export const SEAT_ROOMS_MAX = 8;
/** A place room as roomKeyFor (src/net/online.js) keys one: a town, a building or a dungeon, past the Bay too. */
const PLACE_ROOM_RE = /^(town|interior|dungeon):[\w.:~-]{1,160}$/;
/** Whether `key` is a world cell's room (wire.js worldRoom): past the Bay a cell keys the same way, west and north of
 *  it with a negative cell. @param {unknown} key */
export const cellSeatOk = (key) => typeof key === 'string' && isCellRoom(key);
/** Whether `key` is a seat a home keeps: a place room, or a world cell. @param {unknown} key */
export const seatRoomOk = (key) => typeof key === 'string' && (PLACE_ROOM_RE.test(key) || isCellRoom(key));
/** The seats each kind of place takes (actKinds.js SEAT_OF): a town or a building in one, a building, a building or a
 *  dungeon, or any of them or the road's cell. */
const SEAT_KINDS = Object.freeze({
  town: /^(town|interior):/,
  building: /^interior:/,
  indoors: /^(interior|dungeon):/,
  any: /^(town|interior|dungeon|world):/,
});
/** The newest seat in `rooms` of the kind `want` names, or null: the room an act with a place reads its place from.
 *  @param {string[]} rooms @param {string} want */
export function seatFor(rooms, want) {
  const re = Object.hasOwn(SEAT_KINDS, want) ? SEAT_KINDS[/** @type {keyof typeof SEAT_KINDS} */ (want)] : null;
  for (let i = rooms.length - 1; re && i >= 0; i--) if (re.test(rooms[i])) return rooms[i];
  return null;
}
/** Whether a seat in `rooms` stands where a bank's or a shipyard's act asks: a town, or a building in one. @param {string[]} rooms */
export const seatedInTown = (rooms) => seatFor(rooms, 'town') !== null;
/** The fewest milliseconds between two cells told for one socket. A page that crosses cells fast tells its home at
 *  most this often, and the cell it stands in at the next pose after the wait is the one told: the last cell wins. */
export const SEAT_CELL_MS = 2_000;

/**
 * The cell each socket last told, and when. `stale` once a pose fell outside its cover: the home may hold another
 * socket's cell since, so the next pose inside tells again. `due` a cell the wait held back.
 * @type {WeakMap<object, { cell: string, at: number, stale: boolean, due: string | null }>}
 */
const cellsTold = new WeakMap();

/** Whether the socket's attachment `a` names a realm character a home keeps. @param {any} env @param {any} a */
const homed = (env, a) => charHomesOn(env) && !!env.CHARACTERS && typeof a?.ci === 'string' && REALM_CHARACTER_RE.test(a.ci);

/**
 * The room `room` tells the home of the realm character `a` names that it sat down (`on`) or left. A cell's socket
 * tells nothing as it sits down: its pose names the cell (tellCell), and its leave unseats the cell it told. Unawaited:
 * a home away loses the tell, and an act asks again once the next seat is told.
 * @param {any} room the relay's Room @param {any} a the socket's attachment @param {boolean} on @param {any} [ws] the socket
 */
export function tellSeat(room, a, on, ws = null) {
  const env = room?.env;
  if (!homed(env, a)) return;
  const cell = !on && ws ? cellsTold.get(ws) : null;
  if (cell) {
    cellsTold.delete(ws);
    void askHome(env, a.ci, { t: 'seat', room: cell.cell, on: false }).catch(() => null);
    return;
  }
  if (!seatRoomOk(a.key) || isCellRoom(a.key)) return;
  void askHome(env, a.ci, { t: 'seat', room: a.key, on }).catch(() => null);
}

/**
 * A pose in a world cell's room: the cell it stands in, told to the character's home when it changed, from the
 * socket whose cover holds it (a halo's socket never tells), at most once each SEAT_CELL_MS. A pose outside the cover
 * marks the told cell stale, and a change inside the wait waits for the socket's next frame. One internal ask a
 * change, off the room's tick. @param {any} room @param {any} ws @param {any} a @param {{ x: number, z: number }} pose @param {number} now
 */
export function tellCell(room, ws, a, pose, now) {
  if (!isCellRoom(a?.key) || !Number.isFinite(pose?.x) || !Number.isFinite(pose?.z)) return;
  const cell = cellRoomOfWire(pose.x, pose.z);
  const was = cellsTold.get(ws);
  if (!inCover(a, cell)) {
    if (was) Object.assign(was, { stale: true, due: null });
    return;
  }
  if (was?.cell === cell && !was.stale) {
    was.due = null;
    return;
  }
  if (was && now - was.at < SEAT_CELL_MS) {
    was.due = cell;
    return;
  }
  told(room, ws, a, cell, now);
}

/**
 * A cell the wait held back, told on the socket's next frame past the wait: a page standing still may send no pose.
 * @param {any} room @param {any} ws @param {any} a @param {number} now
 */
export function tellCellDue(room, ws, a, now) {
  const was = cellsTold.get(ws);
  if (!was?.due || now - was.at < SEAT_CELL_MS || !isCellRoom(a?.key)) return;
  told(room, ws, a, was.due, now);
}

/** Cell `cell` told to the home as the socket's seat. @param {any} room @param {any} ws @param {any} a @param {string} cell @param {number} now */
function told(room, ws, a, cell, now) {
  const env = room?.env;
  if (!homed(env, a)) return;
  cellsTold.set(ws, { cell, at: now, stale: false, due: null });
  void askHome(env, a.ci, { t: 'seat', room: cell, on: true }).catch(() => null);
}

/**
 * A fall the Wild signed, told to the fallen's home at the receipt's time `i` (seconds), so the home files what the
 * character held as it fell. @param {any} env @param {unknown} ci @param {number} i
 */
export function tellFall(env, ci, i) {
  if (!charHomesOn(env) || !env.CHARACTERS || typeof ci !== 'string' || !REALM_CHARACTER_RE.test(ci)) return;
  void askHome(env, ci, { t: 'fall', i }).catch(() => null);
}
