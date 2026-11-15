// A journey's pace a seat's page tells (src/net/gsTripLaw.js `trip`), as the server lets it count for the body of a
// cell (fieldBody.js under GS_CELL_PACE=own). A journey runs where the server holds a room with no walls, for a seat
// it counts alive and no spell holds still, at no more than the room's most (paceLaw.js paceCapOf), while its page
// says it again within TRIP_HOLD_MS. It ends at the page's word, at the seat's death, and at the first blow, shot,
// cast or take the seat's page sends: a fight stops a journey, and the page starts another after it. A journey goes
// with its character over a cell's edge, on its carries (seatEvents.js carryOut).
import { readGsTrip, TRIP_HOLD_MS } from '../../src/net/gsTripLaw.js';
import { paceCapOf } from '../../src/net/realm/paceLaw.js';

/** The frames a page sends in a fight: each one ends the seat's journey. */
export const TRIP_ENDS = Object.freeze(['hit', 'swing', 'cast', 'shot', 'charge', 'fcast', 'ally', 'gift', 'claim']);

/** Where a seat's journey is kept: on its character's carries, or on the seat where it has none. @param {any} seat */
const holderOf = (seat) => seat.events?.carry ?? seat;

/**
 * Why a journey may not run for `seat` in `room` at `nowMs`, or null where it may: a room with walls, a dead
 * count, a body a spell holds. @param {any} room @param {any} seat @param {number} nowMs
 */
export function tripRefused(room, seat, nowMs) {
  if (!room?.level?.field) return 'room';
  if (seat.vitals?.dead === true) return 'dead';
  if (seat.shadow?.held?.(nowMs) === true) return 'held';
  return null;
}

/**
 * A `trip` frame from `seat`'s page: a journey begun or said again where one may run, any other ended. A refusal is
 * logged once a journey. Answers false for a frame that is no `trip`.
 * @param {any} rooms @param {any} seat @param {any} frame @param {number} nowMs
 */
export function tripFrame(rooms, seat, frame, nowMs) {
  const trip = readGsTrip(frame);
  if (!trip) return false;
  const h = holderOf(seat);
  const why = trip.r > 1 ? tripRefused(rooms.get(seat.roomKey), seat, nowMs) : null;
  if (why && h.walkNo !== why) (seat.log ?? console.log)(`trip: ${seat.name} in ${seat.roomKey} said a journey at x${trip.r}: refused, ${why}`);
  h.walkNo = why;
  h.walk = trip.r > 1 && !why ? { r: trip.r, until: nowMs + TRIP_HOLD_MS } : null;
  return true;
}

/** The pace a journey the server let go adds to `seat`'s body at `nowMs`: 1 where none runs. @param {any} seat @param {number} nowMs */
export function tripPace(seat, nowMs) {
  const w = holderOf(seat).walk;
  if (!w || !(w.until >= nowMs) || seat.vitals?.dead === true || seat.shadow?.held?.(nowMs) === true) return 1;
  return Math.max(1, Math.min(w.r, paceCapOf(seat.roomKey)));
}

/** The seat's page sent a frame of kind `kind`: one of a fight ends its journey. @param {any} seat @param {unknown} kind */
export function tripActed(seat, kind) {
  if (!TRIP_ENDS.includes(/** @type {string} */ (kind))) return;
  const h = holderOf(seat);
  if (h.walk) h.walk = null;
}
