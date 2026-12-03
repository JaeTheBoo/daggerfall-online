// @ts-check
// A journey as a page names it to its game server (`trip`): the line its body walks while an accelerated journey runs
// (systems/timeScale.js: Travel Options' autopilot, its ring walk and a town's streets, the travel view's keys, Come
// Sail Away's helm), as points in the cell's frame (the world's metres, x and z), and the near-enemies pace its
// player set (systems/travel/travelPace.js `foe`). A frame with no line ends the journey. The page names no pace: the
// server decides it from what it holds (game-server/src/seatTrip.js), and its body follows the line at that pace.
// Pure: the page and the server read one copy.
import { PACE_STEPS, OPEN_PACE_MAX } from '../systems/travel/travelPace.js';
import { JOURNEY_FOE_PACE } from '../systems/travel/travelThreat.js';

/** The most points one word names: a page says the next ones again as its walk passes them. */
export const TRIP_POINTS_MAX = 16;
/**
 * How far off its named line a body still walks its journey, in metres: the steering's way round what stands in front,
 * and the corner a pursuit cuts, looking up to a city block ahead (travelAutopilot.js LANE_LOOK_MAX).
 */
export const JOURNEY_LANE_M = 64;
/** How far a body's heading is named ahead of it where no autopilot names its way, in metres. */
export const TRIP_AHEAD_M = 2_000;
/** The farthest from the world's origin a named point may stand, in metres: the map past the Bay, and more. */
const POINT_MAX_M = 1e7;

const pointOk = (/** @type {unknown} */ p) =>
  Array.isArray(p) && p.length === 2 && p.every((v) => Number.isFinite(v) && Math.abs(v) <= POINT_MAX_M);

/**
 * A `trip` frame as the server takes it: `w` the line named, `f` the near-enemies pace (a step of the ladder,
 * JOURNEY_FOE_PACE where it is left out), or `w` null for a journey ended. Null for a frame of any other shape.
 * @param {any} frame @returns {{ w: number[][] | null, f: number } | null}
 */
export function readGsTrip(frame) {
  if (!frame || typeof frame !== 'object') return null;
  const f = frame.f === undefined ? JOURNEY_FOE_PACE : frame.f;
  if (!PACE_STEPS.includes(f)) return null;
  if (frame.w === undefined) return { w: null, f };
  const w = frame.w;
  if (!Array.isArray(w) || w.length < 1 || w.length > TRIP_POINTS_MAX || !w.every(pointOk)) return null;
  return { w: w.map((p) => [p[0], p[1]]), f };
}

/** The near-enemies pace a frame's `f` stands for off a road: the road's own step of the ladder is a road's alone. */
export const foeFloorOf = (/** @type {number} */ f, onRoad = false) => (onRoad ? f : Math.min(f, OPEN_PACE_MAX));

/**
 * How far the point `p` stands from the line through `line`'s points, across the ground, in metres. A line of one
 * point is that point. @param {ArrayLike<number>} p [x, z] @param {number[][]} line
 */
export function offLineM(p, line) {
  let best = Infinity;
  for (let i = 0; i < line.length; i++) {
    const a = line[i];
    const b = line[i + 1] ?? a;
    const dx = b[0] - a[0];
    const dz = b[1] - a[1];
    const len2 = dx * dx + dz * dz;
    const t = len2 > 0 ? Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / len2)) : 0;
    best = Math.min(best, Math.hypot(p[0] - (a[0] + t * dx), p[1] - (a[1] + t * dz)));
  }
  return best;
}

/**
 * The way the line goes at the point `p`: a unit [x, z] along its run nearest `p`, or null for a line with no length.
 * @param {ArrayLike<number>} p @param {number[][]} line
 */
export function lineHeading(p, line) {
  let best = Infinity;
  /** @type {number[] | null} */
  let way = null;
  for (let i = 0; i + 1 < line.length; i++) {
    const [a, b] = [line[i], line[i + 1]];
    const dx = b[0] - a[0];
    const dz = b[1] - a[1];
    const len = Math.hypot(dx, dz);
    if (!(len > 0)) continue;
    const t = Math.max(0, Math.min(1, ((p[0] - a[0]) * dx + (p[1] - a[1]) * dz) / (len * len)));
    const d = Math.hypot(p[0] - (a[0] + t * dx), p[1] - (a[1] + t * dz));
    if (d < best) [best, way] = [d, [dx / len, dz / len]];
  }
  return way;
}
