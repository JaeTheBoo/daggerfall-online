// @ts-check
// The line a running journey walks, as the page names it to its game server (scenes/gsTripTell.js): Travel Options
// hands in its autopilot as it is made (travelOptions.js), whose way is a road's or a street's run of points, a ring
// walk's next corner or a place's middle. A journey no autopilot walks names its heading there instead.

/** @type {() => any} */
let autopilot = () => null;
/** Travel Options' word on its autopilot: `read` answers the one driving now, or null. @param {() => any} read */
export const setJourneyAutopilot = (read) => {
  autopilot = read;
};

/**
 * The way ahead of the autopilot driving now, as world natives [x, z], at most `max` points: the points of its run
 * past the one it walks from, or its destination's middle. Null while none drives. @param {number} max
 */
export function journeyLineNow(max) {
  let ap = null;
  try {
    ap = autopilot();
  } catch {
    return null;
  }
  if (!ap) return null;
  if (Array.isArray(ap.path) && ap.path.length >= 2) {
    const ahead = ap.path.slice((ap.seg ?? 0) + 1, (ap.seg ?? 0) + 1 + max);
    return ahead.length ? ahead.map((/** @type {number[]} */ q) => [q[0], q[1]]) : null;
  }
  const c = ap.destinationCentre;
  return c && Number.isFinite(c.x) && Number.isFinite(c.z) ? [[c.x, c.z]] : null;
}
