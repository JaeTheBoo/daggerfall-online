// @ts-check
// The relay's rooms tell a realm character's home where it sits: each seat and unseat in a place room (a town, a
// building, a dungeon), and the world cell its pose stands in on the road, as an internal ask with the vault's key, as
// the game server's events are. The home keeps the rooms and an act with a place (actKinds.js SEAT_OF) checks that the
// character sits there. Social and chat rooms are not told. A fall the Wild signs is told too, so the home files what
// the fallen held then (fallSnap.js). The map pixel a pose stands in is told as well, for its gathering nodes.
import { askHome, charHomesOn } from './characterHome.js';
import { inCover } from './cellNodes.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { cellRoomOfWire, isCellRoom, mapPixelOfWire, worldRoom } from '../../src/net/wire.js';
import { SEAT_OF } from '../../src/net/realm/actKinds.js';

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
 *  dungeon, a town, a building or the road's cell (a town's street is a cell), or any of them. */
const SEAT_KINDS = Object.freeze({
  town: /^(town|interior):/,
  building: /^interior:/,
  indoors: /^(interior|dungeon):/,
  street: /^(town|interior|world):/,
  any: /^(town|interior|dungeon|world):/,
});
/** The newest seat in `rooms` of the kind `want` names, or null: the room an act with a place reads its place from.
 *  @param {string[]} rooms @param {string} want */
export function seatFor(rooms, want) {
  const re = Object.hasOwn(SEAT_KINDS, want) ? SEAT_KINDS[/** @type {keyof typeof SEAT_KINDS} */ (want)] : null;
  for (let i = rooms.length - 1; re && i >= 0; i--) if (re.test(rooms[i])) return rooms[i];
  return null;
}
/** The fewest milliseconds between two cells told for one socket. A page that crosses cells fast tells its home at
 *  most this often, and the cell it stands in at the next pose after the wait is the one told: the last cell wins. */
export const SEAT_CELL_MS = 2_000;
/** The most cells a home keeps. A page holds its own cell's socket and its neighbours', and each is seated in the cell
 *  it told last, so the home holds a few. A cell whose leave the home never heard falls off behind the newest. */
export const SEAT_CELLS_MAX = 4;

/** The cell each socket last told, and when. @type {WeakMap<object, { cell: string, at: number }>} */
const cellsTold = new WeakMap();
/** The map pixel each socket last told, and when. @type {WeakMap<object, { x: number, y: number, at: number }>} */
const pixelsTold = new WeakMap();

/**
 * The seat of kind `want` an act the road's cell may seat is asked at (actKinds.js cellSeated): a journey's origin, or
 * where the watch stops the character. On the road it is the seated cell that holds the page's map pixel `o`, since
 * the home keeps the cell of each socket the page holds; else the newest seat of that kind.
 * @param {string[]} rooms @param {unknown} o @param {string} [want]
 */
export function seatHoldingPixel(rooms, o, want = 'any') {
  const at = seatFor(rooms, want);
  if (!at || !isCellRoom(at) || !Array.isArray(o) || !Number.isSafeInteger(o[0]) || !Number.isSafeInteger(o[1])) return at;
  const cell = worldRoom(o[0], o[1]);
  return rooms.includes(cell) ? cell : at;
}

/**
 * The seat act `k` is asked at, from the seats the home keeps (`rooms`) and the page's map pixel `o`: `{ at }` (null
 * for no place), `{ why: 'again' }` while no seat is told, or `{ why: 'seat' }` for the wrong kind. A station's act
 * reads the newest seat, as its fee does (homeStationSeat.js): a building's is its place, and a dungeon or a street
 * none. No seat, or a ship's cell at sea, is a station in a room the relay never seats.
 * @param {string} k @param {string[]} rooms @param {unknown} o
 * @returns {{ at: string | null } | { why: 'again' | 'seat' }}
 */
export function actSeatOf(k, rooms, o) {
  const want = Object.hasOwn(SEAT_OF, k) ? SEAT_OF[k] : null;
  if (!want) return { at: null };
  if (want === 'station') {
    const newest = seatFor(rooms, 'any');
    if (newest == null || isCellRoom(newest)) return { at: null };
    return newest.startsWith('interior:') ? { at: newest } : { why: 'seat' };
  }
  if (!rooms.length) return { why: 'again' };
  const at = k === 'journey' || want === 'street' ? seatHoldingPixel(rooms, o, want) : seatFor(rooms, want);
  return at ? { at } : { why: 'seat' };
}

/** Whether the socket's attachment `a` names a realm character a home keeps. @param {any} env @param {any} a */
const homed = (env, a) => charHomesOn(env) && !!env.CHARACTERS && typeof a?.ci === 'string' && REALM_CHARACTER_RE.test(a.ci);

/**
 * Whether a write of a socket's attachment is the one that seats it: `a` names the socket's player, and what stood
 * before it (`was`) named none. A room takes a socket in before its hello says who it is, so the seat is the
 * hello's: the attachment a socket is taken in with names no character, and a home told then hears nothing.
 * @param {any} was @param {any} a
 */
export const seatSaid = (was, a) => typeof a?.id === 'string' && a.id.length > 0 && !was?.id;

/**
 * Whether a socket of `room` other than `except` seats the realm character `ci`: one past its hello, neither gone nor
 * dead. A leave asks it, for a page back on a new socket before its old one closed, and so does a caravan's station.
 * @param {any} room the relay's Room @param {string} ci @param {any} [except] the socket left out
 */
export function seatsCharacter(room, ci, except = null) {
  const all = typeof room?._all === 'function' ? room._all() : null;
  if (!all) return false;
  for (const [other, b] of all) if (other !== except && b?.id && b.ci === ci && !room._gone?.has(other) && !room._dead?.has(other)) return true;
  return false;
}

/**
 * The room `room` tells the home of the realm character `a` names that it sat down (`on`) or left. A cell's socket
 * tells nothing as it sits down: its pose names the cell (tellCell), and its leave unseats the cell it told. A leave
 * tells nothing while another socket of the character sits in the room. Unawaited: a home away loses the tell, and an
 * act asks again once the next seat is told.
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
  if (!on && seatsCharacter(room, a.ci, ws)) return;
  void askHome(env, a.ci, { t: 'seat', room: a.key, on }).catch(() => null);
}

/**
 * A pose in a world cell's room: the cell it stands in, told to the character's home when it changed, from the
 * socket whose cover holds it (a halo's socket never tells), at most once each SEAT_CELL_MS. The tell names the cell
 * the socket told before (`was`), which the home lets go. A change inside the wait is told by a later pose: a page
 * says its place before an act that reads it. One internal ask a change, off the room's tick.
 * @param {any} room @param {any} ws @param {any} a @param {{ x: number, z: number }} pose @param {number} now
 */
export function tellCell(room, ws, a, pose, now) {
  if (!isCellRoom(a?.key) || !Number.isFinite(pose?.x) || !Number.isFinite(pose?.z)) return;
  const cell = cellRoomOfWire(pose.x, pose.z);
  tellPixel(room, ws, a, pose, cell, now);
  const was = cellsTold.get(ws);
  if (was?.cell === cell || !inCover(a, cell) || (was && now - was.at < SEAT_CELL_MS)) return;
  const env = room?.env;
  if (!homed(env, a)) return;
  cellsTold.set(ws, { cell, at: now });
  void askHome(env, a.ci, { t: 'seat', room: cell, on: true, ...(was ? { was: was.cell } : {}) }).catch(() => null);
}

/**
 * A pose's map pixel, told to the character's home when it changed (homeSpawns.js), from the socket whose cover holds
 * the pose's cell `cell`, at most once each SEAT_CELL_MS: the pixel stood in at the next pose after the wait is told.
 * @param {any} room @param {any} ws @param {any} a @param {{ x: number, z: number }} pose @param {string} cell @param {number} now
 */
function tellPixel(room, ws, a, pose, cell, now) {
  if (!inCover(a, cell)) return;
  const at = mapPixelOfWire(pose.x, pose.z);
  const was = pixelsTold.get(ws);
  if (was && ((was.x === at[0] && was.y === at[1]) || now - was.at < SEAT_CELL_MS)) return;
  const env = room?.env;
  if (!homed(env, a)) return;
  pixelsTold.set(ws, { x: at[0], y: at[1], at: now });
  void askHome(env, a.ci, { t: 'stand', at }).catch(() => null);
}

/**
 * A fall the Wild signed, told to the fallen's home at the receipt's time `i` (seconds), so the home files what the
 * character held as it fell. @param {any} env @param {unknown} ci @param {number} i
 */
export function tellFall(env, ci, i) {
  if (!charHomesOn(env) || !env.CHARACTERS || typeof ci !== 'string' || !REALM_CHARACTER_RE.test(ci)) return;
  void askHome(env, ci, { t: 'fall', i }).catch(() => null);
}
