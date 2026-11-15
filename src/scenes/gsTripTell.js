// @ts-check
// A journey's pace told to the game server (`trip`, net/gsTripLaw.js). While the clock runs past 1 (systems/timeScale.js:
// a journey of Travel Options, the travel view's keys, Come Sail Away's helm) the page says the top pace it ran at, at
// once when it rises and again each TRIP_SAY_MS; the moment it runs at 1 again it says 1, and the journey is over.
// The server counts the pace for the body of a cell only while the journey it let go stands
// (game-server/src/seatTrip.js), so a page that never says one moves at its character's own pace there.
import { timeScale } from '../systems/timeScale.js';
import { TRIP_SAY_MS, tripPaceOf } from '../net/gsTripLaw.js';

/** `now` is the page's clock in milliseconds; `scale` the clock's rate. @param {{ now: () => number, scale?: () => number }} deps */
export function createTripTell({ now, scale = timeScale }) {
  let told = 1;
  let at = -Infinity;
  let top = 1;
  return {
    /** A new room's seat has heard nothing yet: a journey that runs is said again there. */
    welcome() {
      told = 1;
      at = -Infinity;
      top = 1;
    },
    /** Tells the pace when it is due, on the shadow host's socket. @param {(frame: object) => boolean} send */
    pump(send) {
      const r = tripPaceOf(scale());
      const t = now();
      top = Math.max(top, r);
      const over = t - at >= TRIP_SAY_MS;
      const ended = r === 1 && told > 1;
      if (!(r > told || ended || (over && told > 1))) return;
      // within the while the top pace of it is said, so a journey slowed a moment is never said under its pace
      const say = over || ended ? r : Math.max(r, top);
      if (!send({ t: 'trip', r: say })) return;
      told = say;
      at = t;
      top = r;
    },
  };
}
