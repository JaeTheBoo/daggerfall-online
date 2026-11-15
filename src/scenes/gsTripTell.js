// @ts-check
// A journey named to the game server (`trip`, net/gsTripLaw.js). While the clock runs past 1 (systems/timeScale.js) in
// a cell, the page names the line its body walks: the autopilot's way ahead (systems/travel/journeyLine.js: a road's
// or a street's run, a ring walk's corner, a place's middle) or, where no autopilot drives (the travel view's keys,
// Come Sail Away's helm), the heading its body moves along, TRIP_AHEAD_M ahead. It names it again when the way changes,
// the heading turns or its end nears, and on a new room's seat; once the clock runs at 1 it says the journey is over.
// The page names no pace: the server decides it (game-server/src/seatTrip.js).
import { timeScale } from '../systems/timeScale.js';
import { paceNow } from '../systems/travel/travelPace.js';
import { journeyLineNow } from '../systems/travel/journeyLine.js';
import { TRIP_POINTS_MAX, TRIP_AHEAD_M } from '../net/gsTripLaw.js';
import { STEP_UNITS_PER_M } from '../net/realm/stepLaw.js';

/** How far the body moves before its heading is read, in metres, and how far a heading turns before it is named again. */
export const TRIP_HEADING_M = 2;
export const TRIP_TURN_COS = Math.cos((10 * Math.PI) / 180);

const tenth = (/** @type {number} */ v) => Math.round(v * 10) / 10;

/**
 * `at` answers where the body stands in the cell's frame ([x, y, z], metres), or null outside a cell; `scale` the
 * clock's rate; `line` the autopilot's way ahead in world natives; `foe` the near-enemies pace its player set.
 * @param {{ at: () => ArrayLike<number> | null, scale?: () => number, line?: (max: number) => number[][] | null, foe?: () => number }} deps
 */
export function createTripTell({ at, scale = timeScale, line = journeyLineNow, foe = () => paceNow('foe') }) {
  /** @type {string | null} the frame's line and pace last said, or null while no journey is said */
  let told = null;
  /** @type {{ from: number[], way: number[], w: number[][] } | null} a heading said */
  let ahead = null;
  /** @type {number[] | null} where the body stood when its heading was last read */
  let last = null;
  /** The heading the body moves along from `here`, as a line of one point ahead, or null before it has moved. */
  const headed = (/** @type {number[]} */ here) => {
    if (!last) last = here;
    const d = Math.hypot(here[0] - last[0], here[1] - last[1]);
    if (d < TRIP_HEADING_M) return ahead?.w ?? null;
    const way = [(here[0] - last[0]) / d, (here[1] - last[1]) / d];
    last = here;
    if (ahead) {
      const end = [ahead.from[0] + ahead.way[0] * TRIP_AHEAD_M, ahead.from[1] + ahead.way[1] * TRIP_AHEAD_M];
      const turned = way[0] * ahead.way[0] + way[1] * ahead.way[1] < TRIP_TURN_COS;
      if (!turned && Math.hypot(end[0] - here[0], end[1] - here[1]) > TRIP_AHEAD_M / 2) return ahead.w;
    }
    ahead = { from: here, way, w: [[tenth(here[0] + way[0] * TRIP_AHEAD_M), tenth(here[1] + way[1] * TRIP_AHEAD_M)]] };
    return ahead.w;
  };
  return {
    /** A new room's seat has heard nothing yet: a journey that runs is named again there. */
    welcome() {
      told = null;
      ahead = null;
    },
    /** Names the journey when it is due, on the shadow host's socket. @param {(frame: object) => boolean} send */
    pump(send) {
      const p = at();
      if (!p || !(scale() > 1)) {
        last = p ? [p[0], p[2]] : null;
        ahead = null;
        if (told !== null && send({ t: 'trip' })) told = null;
        return;
      }
      const way = line(TRIP_POINTS_MAX);
      const w = way ? way.map((q) => [tenth(q[0] / STEP_UNITS_PER_M), tenth(q[1] / STEP_UNITS_PER_M)]) : headed([p[0], p[2]]);
      if (way) ahead = null;
      if (!w) return;
      const f = foe();
      const key = JSON.stringify([w, f]);
      if (key !== told && send({ t: 'trip', w, f })) told = key;
    },
  };
}
