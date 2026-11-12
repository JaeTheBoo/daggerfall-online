// @ts-check
// The step law: how far a character may have moved between two poses a relay hears (server/src/stepWatch.js). A pose
// names what carries the body, and its page says two things beside it: a placement count (`jp`), which moves when the
// game itself put the body somewhere (a teleport, a door, a respawn), and the top pace of an accelerated journey
// (`tv`). The law keeps an allowance that fills at the ceiling of what carries the body, and each step spends its
// length. It only judges: what is done with a verdict is its caller's. Pure: the relay and the tests run it.

/** Metres a second, the most each carrier moves a body where the character's own pace is not known yet: a little
 *  past the game's top speeds. Flight has no pace of its own yet, so `wing` stands for every character. */
export const STEP_MPS = Object.freeze({ foot: 16, ride: 30, wing: 60 });
/** How far past its own top speed a character's ceiling stands: the grain of a pose's place and time. */
export const STEP_HEADROOM = 1.1;
/** The kind the judge is asked a character's pace by, beside its acts (game-server/src/actVerdict.js). */
export const PACE_KIND = 'pace';
/** How often a room asks a character's home for its pace, and the fewest milliseconds between a home's asks of the judge. */
export const STEP_PACE_MS = 30_000;
export const PACE_ASK_MS = 15_000;
const speed = (/** @type {unknown} */ n) => typeof n === 'number' && Number.isFinite(n) && n > 0 && n <= 500;
/**
 * Whether `p` is a pace: a character's top speeds in metres a second, on foot and riding, and the speed its jump
 * leaves the ground at where the judge says one. @param {any} p
 */
export const paceOk = (p) =>
  !!p && typeof p === 'object' && speed(p.foot) && speed(p.ride) && (p.jump === undefined || speed(p.jump));
/**
 * The ceilings a character is judged by: its own pace with the headroom, the game's top speeds where it has none.
 * The pace is the game's formulas on the server's copy of the character: its Speed, its Running and its Jumping,
 * mastered past 100 or not, what it wears, the effects on it and its sky. `up` is the most it rises by its jump.
 * @param {{ foot: number, ride: number, jump?: number } | null | undefined} pace
 * @returns {{ foot: number, ride: number, wing: number, up?: number }}
 */
export const stepCeilings = (pace) =>
  paceOk(pace)
    ? {
        foot: /** @type {any} */ (pace).foot * STEP_HEADROOM,
        ride: /** @type {any} */ (pace).ride * STEP_HEADROOM,
        wing: STEP_MPS.wing,
        up: /** @type {any} */ ((pace).jump ?? 0) * STEP_HEADROOM,
      }
    : STEP_MPS;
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
 * One pose judged against the state the last one left, under the ceilings `top` (stepCeilings). `native` says the
 * room's x and z are the map's units. Answers the state after and a verdict `v`: `first` (no state, or a gap past
 * STEP_GAP_MS), `told` (the placement count moved: a jump the page declared), `carried` (aboard a boat or on a moving
 * piece), `ok`, or `fast` and `jump` with the metres past the allowance (`over`) and the step's speed (`mps`).
 * @param {StepState | null} last @param {any} p the pose @param {number} at @param {boolean} native @param {{ foot: number, ride: number, wing: number, up?: number }} [top]
 * @returns {{ state: StepState, v: string, over?: number, mps?: number }}
 */
export function stepJudged(last, p, at, native, top = STEP_MPS) {
  const said = Number.isInteger(p.jp);
  const pace = Number.isInteger(p.tv) ? Math.min(STEP_PACE_MAX, Math.max(1, p.tv)) : 1;
  const dt = last ? at - last.at : 0;
  // across a sparse gap the body may have ridden, whatever the pose at its end says
  const sparse = dt > STEP_SPARSE_MS;
  const mps = (p.rd === WING ? top.wing : p.rd || sparse ? top.ride : top.foot) * pace;
  const state = { x: p.x, y: p.y, z: p.z, at, have: (mps * STEP_SPARSE_MS) / 1000, jp: said ? p.jp : (last?.jp ?? 0) };
  if (!last || dt < 0 || dt > STEP_GAP_MS) return { state, v: 'first' };
  if (said && p.jp !== last.jp) return { state, v: 'told' };
  if (p.ab || p.pl) return { state, v: 'carried' };
  const k = native ? STEP_UNITS_PER_M : 1;
  // a step costs its run across the ground or its rise, the greater: a slope climbs as fast as the body runs, and a
  // jump as fast as the character's own leaves the ground. A fall is gravity's and never judged
  const lift = Math.max(mps, (top.up ?? 0) * pace);
  const len = Math.max(Math.hypot((p.x - last.x) / k, (p.z - last.z) / k), (Math.max(0, p.y - last.y) * mps) / lift);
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
