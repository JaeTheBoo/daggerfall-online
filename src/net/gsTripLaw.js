// @ts-check
// A journey's pace as a page tells its game server (`trip`): the rate its clock runs at while an accelerated journey
// runs (systems/timeScale.js: Travel Options' walk and a town's streets, the travel view's keys, Come Sail Away's
// helm), said again while it runs and 1 once it stops. The server judges each word on what it holds itself
// (game-server/src/seatTrip.js) and counts the pace only while the journey it let go stands. Pure: the page and the
// server read one copy.
import { STEP_PACE_MAX } from './realm/stepLaw.js';

/** How often a page says a running journey's pace again, and how long the server holds one not said again. */
export const TRIP_SAY_MS = 5_000;
export const TRIP_HOLD_MS = 15_000;

/** The pace the clock's rate `scale` says: rounded up, 1 at the least and STEP_PACE_MAX at the most. @param {number} scale */
export const tripPaceOf = (scale) => (Number.isFinite(scale) && scale > 1 ? Math.min(STEP_PACE_MAX, Math.ceil(scale)) : 1);

/**
 * A `trip` frame as the server takes it: `r` a whole pace from 1 to STEP_PACE_MAX, 1 for a journey ended. Null for
 * anything else. @param {any} frame @returns {{ r: number } | null}
 */
export const readGsTrip = (frame) =>
  frame && Number.isInteger(frame.r) && frame.r >= 1 && frame.r <= STEP_PACE_MAX ? { r: frame.r } : null;
