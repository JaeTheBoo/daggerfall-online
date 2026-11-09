// @ts-check
// The home's held waits as the page last heard them: the real seconds of play before the home's held clock opens a
// night, a raise or a training session (net/realm/heldClock.js heldWaits). The home tells them with each answer to a
// checkpoint or an act, and they count down on this machine's clock in between, so the page picks a night the home
// will take without a frame each second. Nothing told is nothing to wait for: offline, every wait is 0.

/** @typedef {'night' | 'raise' | 'train'} HeldWait */
/** @type {readonly HeldWait[]} */
const WAITS = Object.freeze(['night', 'raise', 'train']);
/** The longest wait the home tells, in seconds: training's twelve held hours. */
const WAIT_MAX_S = 3_600;

const monotonicMs = () => (typeof globalThis.performance?.now === 'function' ? globalThis.performance.now() : Date.now());

/** The waits told, in seconds, and when. */
let told = { night: 0, raise: 0, train: 0, at: 0 };

/**
 * The waits the home told with an answer, `{ night, raise, train }` in real seconds: a wait left out is open, and
 * anything that is not a wait is none. @param {unknown} w @param {number} [now] the monotonic clock's ms
 */
export function tellHeldWaits(w, now = monotonicMs()) {
  const o = w && typeof w === 'object' && !Array.isArray(w) ? /** @type {Record<string, unknown>} */ (w) : {};
  const of = (/** @type {HeldWait} */ k) => {
    const v = o[k];
    return typeof v === 'number' && Number.isFinite(v) && v > 0 ? Math.min(v, WAIT_MAX_S) : 0;
  };
  told = { night: of('night'), raise: of('raise'), train: of('train'), at: now };
}

/** The milliseconds left of wait `which`, counted down since it was told. @param {HeldWait} which @param {number} [now] */
export function heldWaitMs(which, now = monotonicMs()) {
  if (!WAITS.includes(which)) return 0;
  return Math.max(0, told[which] * 1000 - Math.max(0, now - told.at));
}

/** Every wait open again: a new session, or one with no home. */
export function forgetHeldWaits() {
  told = { night: 0, raise: 0, train: 0, at: 0 };
}
