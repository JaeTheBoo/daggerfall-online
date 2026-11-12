// @ts-check
// The step law: how far a character may have moved between two poses a relay hears (server/src/stepWatch.js). A pose
// names what carries the body, and its page says two things beside it: a placement count (`jp`), which moves when the
// game itself put the body somewhere (a teleport, a door, a respawn), and the top pace of an accelerated journey
// (`tv`). The law keeps an allowance that fills at the ceiling of what carries the body, and each step spends its
// length. It only judges: what is done with a verdict is its caller's. Pure: the relay and the tests run it.

/** Metres a second, the most each carrier moves a body: first measures, a little past the game's own top speeds. */
export const STEP_MPS = Object.freeze({ foot: 16, ride: 30, wing: 60 });
/** Metres a step may run past its allowance: the lag between a page's clock and the relay's. */
export const STEP_SLACK_M = 3;
/** A gap longer than this between two poses starts afresh: a page with nobody near says a pose a minute. */
export const STEP_GAP_MS = 90_000;
/** Poses further apart than this are sparse: what carried the body between them is not the last pose's to say. */
export const STEP_SPARSE_MS = 2_000;
/** A step this far past its allowance is a jump, not a run. */
export const STEP_JUMP_M = 100;
/** The top pace a journey runs at (systems/timeScale.js MAX_TIME_SCALE). */
export const STEP_PACE_MAX = 100;
/** How many of a native room's units make a metre: its x and z are the map's own units (wire.js nativePoseRoom). */
export const STEP_UNITS_PER_M = 40;
/** The most a placement count says, and how long a page goes on saying a placement or a pace. */
export const STEP_PLACED_MAX = 255;
export const STEP_SAY_MS = 65_000;
/** The pose's ride that flies (wire.js POSE_RIDE.Dragon). */
const WING = 3;

/** @typedef {{ x: number, y: number, z: number, at: number, have: number, jp: number }} StepState where the last pose stood and when, the allowance left in metres, the last placement count heard */
/**
 * The pose's two words as the wire keeps them: `jp` from 1 to STEP_PLACED_MAX, `tv` from 2 to STEP_PACE_MAX. Each is
 * left out otherwise, so a pose that says neither keeps its bytes. @param {unknown} jp @param {unknown} tv
 */
export const stepSaidOf = (jp, tv) => ({
  ...(Number.isInteger(jp) && /** @type {number} */ (jp) >= 1 && /** @type {number} */ (jp) <= STEP_PLACED_MAX
    ? { jp }
    : {}),
  ...(Number.isInteger(tv) && /** @type {number} */ (tv) >= 2 && /** @type {number} */ (tv) <= STEP_PACE_MAX
    ? { tv }
    : {}),
});

/**
 * One pose judged against the state the last one left. `native` says the room's x and z are the map's units. Answers
 * the state after and a verdict `v`: `first` (no state, or a gap past STEP_GAP_MS), `told` (the placement count
 * moved: a jump the page declared), `carried` (aboard a boat or on a moving piece, whose frame is not the ground's),
 * `ok`, or `fast` and `jump` with the metres past the allowance (`over`) and the speed the step ran at (`mps`).
 * @param {StepState | null} last @param {any} p the pose @param {number} at @param {boolean} native
 * @returns {{ state: StepState, v: string, over?: number, mps?: number }}
 */
export function stepJudged(last, p, at, native) {
  const said = Number.isInteger(p.jp);
  const pace = Number.isInteger(p.tv) ? Math.min(STEP_PACE_MAX, Math.max(1, p.tv)) : 1;
  const dt = last ? at - last.at : 0;
  // across a sparse gap the body may have ridden, whatever the pose at its end says
  const sparse = dt > STEP_SPARSE_MS;
  const mps = (p.rd === WING ? STEP_MPS.wing : p.rd || sparse ? STEP_MPS.ride : STEP_MPS.foot) * pace;
  const state = { x: p.x, y: p.y, z: p.z, at, have: (mps * STEP_SPARSE_MS) / 1000, jp: said ? p.jp : (last?.jp ?? 0) };
  if (!last || dt < 0 || dt > STEP_GAP_MS) return { state, v: 'first' };
  if (said && p.jp !== last.jp) return { state, v: 'told' };
  if (p.ab || p.pl) return { state, v: 'carried' };
  const k = native ? STEP_UNITS_PER_M : 1;
  // a climb counts with the run; a fall is gravity's and never judged
  const len = Math.hypot((p.x - last.x) / k, (p.z - last.z) / k, Math.max(0, p.y - last.y));
  const have = Math.min(last.have + (mps * dt) / 1000, (mps * Math.max(dt, STEP_SPARSE_MS)) / 1000);
  const over = len - have - STEP_SLACK_M;
  if (over <= 0) return { state: { ...state, have: Math.max(0, have - len) }, v: 'ok' };
  return {
    state: { ...state, have: 0 },
    v: over > STEP_JUMP_M ? 'jump' : 'fast',
    over,
    mps: len / (Math.max(dt, 50) / 1000),
  };
}
