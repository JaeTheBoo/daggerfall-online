// @ts-check
// The step law: how far a character may have moved between two poses a relay hears (server/src/stepWatch.js). A pose
// names what carries the body, and its page says two things beside it: a placement count (`jp`), which moves when the
// game itself put the body somewhere (a teleport, a door, a respawn), and the top pace of an accelerated journey
// (`tv`), which counts for no more than its room allows (paceLaw.js). The law keeps an allowance that fills at the
// ceiling of what carries the body, and each step spends its length. It only judges. Pure.

/** Metres a second, the most each carrier moves a body where the character's own pace is not known yet: a little
 *  past the game's top speeds. Flight and a boat have no pace of their own yet, so `wing` stands for every character. */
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
        up: /** @type {any} */ (pace.jump ?? 0) * STEP_HEADROOM,
      }
    : STEP_MPS;
/** Metres the allowance holds past two seconds' run, once: the lag between a page's clock and the relay's. It is no
 *  part of each step, or poses twenty a second would each run past the ceiling by it. */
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
/** @typedef {{ h: number, rise: number, dt: number, had: number, c: 'foot' | 'ride' | 'wing', pace: number }} Step a step as it is judged: its run and its rise in metres, its milliseconds, the allowance the body had, what carried it, the journey's pace as the pose said it */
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

/** How long a room holds a step past its allowance before it counts it, and the fewest milliseconds between two asks
 *  of the character's pace while it holds one: a buff or a piece put on reaches the pace in that time. */
export const STEP_GRACE_MS = 4_000;
export const STEP_REASK_MS = 2_000;
/** The most jumps a page may declare in STEP_TOLD_MS: one past it is judged as any other step. */
export const STEP_TOLD_MOST = 12;
export const STEP_TOLD_MS = 60_000;
/** How near the place it was put back to a pinned body's pose must stand to be taken, in metres, and the fewest
 *  milliseconds between two words that put it back. */
export const STEP_PIN_M = 6;
export const STEP_REPIN_MS = 1_000;

/**
 * How far the pose `p` stands from the place `at`, in metres across the ground. `native` says the room's x and z are
 * the map's units. @param {{ x: number, z: number }} p @param {{ x: number, z: number }} at @param {boolean} native
 */
export const stepApart = (p, at, native) => Math.hypot(p.x - at.x, p.z - at.z) / (native ? STEP_UNITS_PER_M : 1);

/**
 * A step measured against the ceilings `top`: its cost in metres (`len`), the allowance it may spend (`have`) and
 * how far past that it ran (`over`, above nought). The allowance fills at the ceiling and holds two seconds' run
 * and the slack, or the whole of a longer gap. A step costs its run across the ground or its rise, the greater: a
 * slope climbs as fast as the body runs, and a jump as fast as the character's own leaves the ground. The pace
 * the pose said counts up to `cap`, the most its room allows.
 * @param {Step} step @param {{ foot: number, ride: number, wing: number, up?: number }} top @param {number} [cap]
 */
export function stepOver(step, top, cap = STEP_PACE_MAX) {
  const pace = Math.min(step.pace, cap);
  const mps = top[step.c] * pace;
  const lift = Math.max(mps, (top.up ?? 0) * pace);
  const len = Math.max(step.h, (step.rise * mps) / lift);
  const most = (mps * Math.max(step.dt, STEP_SPARSE_MS)) / 1000 + STEP_SLACK_M;
  const have = Math.min(step.had + (mps * step.dt) / 1000, most);
  return { len, have, over: len - have };
}

/**
 * One pose judged against the state the last one left, under the ceilings `top` (stepCeilings); `native`: the room's
 * x and z are the map's units; `cap`: the most a journey's pace counts for there. Answers the state after and a
 * verdict `v`: `first` (no state, or a gap past STEP_GAP_MS), `told` (a jump the page declared, unless `heed` is
 * false), `ok`, or `fast` and `jump` with the metres over, the step's speed and the step, to judge again later. A
 * body aboard a boat is judged as one that flies; a word that it rides a moving piece frees it of nothing.
 * @param {StepState | null} last @param {any} p the pose @param {number} at @param {boolean} native @param {{ foot: number, ride: number, wing: number, up?: number }} [top] @param {boolean} [heed] @param {number} [cap] @returns {{ state: StepState, v: string, over?: number, mps?: number, step?: Step }}
 */
export function stepJudged(last, p, at, native, top = STEP_MPS, heed = true, cap = STEP_PACE_MAX) {
  const said = Number.isInteger(p.jp);
  const told = Number.isInteger(p.tv) ? Math.min(STEP_PACE_MAX, Math.max(1, p.tv)) : 1;
  const pace = Math.min(told, cap);
  const dt = last ? at - last.at : 0;
  // across a sparse gap the body may have ridden, whatever the pose at its end says
  const c = p.rd === WING || p.ab ? 'wing' : p.rd || dt > STEP_SPARSE_MS ? 'ride' : 'foot';
  const state = {
    x: p.x,
    y: p.y,
    z: p.z,
    at,
    have: (top[c] * pace * STEP_SPARSE_MS) / 1000 + STEP_SLACK_M,
    jp: said ? p.jp : (last?.jp ?? 0),
  };
  if (!last || dt < 0 || dt > STEP_GAP_MS) return { state, v: 'first' };
  if (heed && said && p.jp !== last.jp) return { state, v: 'told' };
  const k = native ? STEP_UNITS_PER_M : 1;
  /** @type {Step} */
  const step = {
    h: Math.hypot((p.x - last.x) / k, (p.z - last.z) / k),
    rise: Math.max(0, p.y - last.y),
    dt,
    had: last.have,
    c,
    pace: told,
  };
  const { len, have, over } = stepOver(step, top, cap);
  if (over <= 0) return { state: { ...state, have: Math.max(0, have - len) }, v: 'ok' };
  return {
    state: { ...state, have: 0 },
    v: over > STEP_JUMP_M ? 'jump' : 'fast',
    over,
    mps: len / (Math.max(dt, 50) / 1000),
    step,
  };
}
