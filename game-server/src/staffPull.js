// A staff pull as the server's own cause (server/src/staffTeleport.js routeStaffPull): an Admin or the Shadow Fang
// brings a player to where it stands. Its page tells its own seat whom it brings; the server, which knows the seat may
// pull by its signed token's glyphs, lets that player's body land on the staff member's body as the server believes it
// (placeCause.js grant), for as long as the pull's landing may take. The player may be in the room already or come into
// it to land. A pull from a seat that may not pull moves nobody.
import { staffPullAllowed, STAFF_PULL_TIMEOUT_MS } from '../../src/net/staffTeleport.js';

/** The pulls a room keeps at once; past it the oldest goes. */
export const PULLS_MAX = 16;

/** A name as the relay matches it: no case, no apostrophe, one space for each run of spaces and hyphens. */
const fold = (/** @type {unknown} */ s) => String(s).toLowerCase().replace(/['’]/g, '').replace(/[\s-]+/g, ' ').trim();

/** Whether `seat` is the player a pull names: by its relay id, its account, or its name as the relay folds it. */
export function pulledIs(/** @type {any} */ ask, /** @type {any} */ seat) {
  if (ask.id != null) return seat.rid === ask.id;
  if (ask.a != null) return seat.account === ask.a;
  return fold(seat.name ?? '').startsWith(fold(ask.nm));
}

const named = (/** @type {any} */ ask) => (ask.id != null ? `id ${ask.id}` : ask.a != null ? `account ${ask.a}` : `"${ask.nm}"`);

/**
 * A staff seat's pull (gsWire.js readGsPull) in its room, at `nowMs`. Each seat it names in the room may land on the
 * staff member's body; one that comes into the room inside the wait may too (pulledHere). Answers whether it stands.
 * @param {any} room @param {any} seat @param {{ id?: string, a?: string, nm?: string }} ask @param {number} nowMs
 */
export function staffPulls(room, seat, ask, nowMs) {
  const log = seat.log ?? console.log;
  if (!staffPullAllowed(seat.glyphs) || !seat.shadow?.anchored) {
    log(`staff: ${seat.name ?? '?'} in ${seat.roomKey} asked to pull ${named(ask)}: refused, ${seat.shadow?.anchored ? 'it may not pull' : 'its body is not told'}`);
    return false;
  }
  const pull = { ask, at: Array.from(seat.shadow.motor.pos), until: nowMs + STAFF_PULL_TIMEOUT_MS, by: seat };
  room.pulls = (room.pulls ?? []).filter((/** @type {any} */ p) => p.until >= nowMs && p.by !== seat);
  room.pulls.push(pull);
  if (room.pulls.length > PULLS_MAX) room.pulls.shift();
  for (const other of room.players?.values() ?? []) if (other !== seat && pulledIs(ask, other)) other.shadow?.causes?.grant(pull.at, nowMs, STAFF_PULL_TIMEOUT_MS);
  log(`staff: ${seat.name ?? '?'} in ${seat.roomKey} pulls ${named(ask)} to where it stands`);
  return true;
}

/** A seat that comes into a room whose staff member pulls it there: its body may land on that member's. */
export function pulledHere(/** @type {any} */ room, /** @type {any} */ seat, /** @type {number} */ nowMs) {
  for (const p of room.pulls ?? []) if (p.until >= nowMs && p.by !== seat && pulledIs(p.ask, seat)) seat.shadow?.causes?.grant(p.at, nowMs, p.until - nowMs);
}
