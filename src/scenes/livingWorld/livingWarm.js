// @ts-check
// A town's roads' word readied before its first tick. That tick asks the trips of the town and of every town within
// its visitors' reach in one frame (forty towns about a city, some 27 ms each cold): half a second or more frozen as a
// town comes alive. As its build makes its people, the same asks are begun here a traveller a step, a little of each
// frame, into the trips' own book (scenes/livingWorld/livingBooks.js warmSteps), and the build waits on them a short
// while before it publishes. Nothing is planned otherwise: a tick that comes first makes what is left itself.
import { livingBooksNow } from './livingBooks.js';

/** The most of one turn the warm works, ms. */
export const LIVING_WARM_SLICE_MS = 2;
/** How long a build waits on its town's warm before it publishes, ms. */
export const LIVING_WARM_WAIT_MS = 2500;

const nextFrame = () =>
  new Promise((r) =>
    typeof requestAnimationFrame === 'function' ? requestAnimationFrame(() => r(undefined)) : setTimeout(r, 0),
  );
const clockNow = () => (typeof performance !== 'undefined' ? performance.now() : Date.now());

/**
 * Steps worked a slice a turn until they are done. Answers true; false when a step threw (said once).
 * @param {Iterator<any>} steps
 * @param {{ sliceMs?: number, now?: () => number, wait?: () => Promise<any>, log?: { warn: Function } }} [o]
 */
export async function runSliced(steps, { sliceMs = LIVING_WARM_SLICE_MS, now = clockNow, wait = nextFrame, log = console } = {}) {
  try {
    for (;;) {
      const t0 = now();
      do {
        if (steps.next().done) return true;
      } while (now() - t0 < sliceMs);
      await wait();
    }
  } catch (e) {
    log.warn('[living] a town warmed no further:', /** @type {any} */ (e)?.message ?? e);
    return false;
  }
}

/**
 * A town's warm begun: its trips of `day` and those of the towns about it asked a traveller a step. Answers a promise
 * that settles when they are asked or LIVING_WARM_WAIT_MS has gone, whichever is first (the warm works on after it);
 * settled at once where no books stand.
 * @param {any} town @param {number} day
 * @param {{ books?: () => any, run?: typeof runSliced, waitMs?: number,
 *   after?: (ms: number) => Promise<any> }} [o]
 * @returns {Promise<any>}
 */
export function warmLivingTown(town, day, { books = livingBooksNow, run = runSliced, waitMs = LIVING_WARM_WAIT_MS, after = (ms) => new Promise((r) => setTimeout(r, ms)) } = {}) {
  const steps = books()?.warmSteps?.(town, day);
  if (!steps) return Promise.resolve(false);
  return Promise.race([run(steps), after(waitMs).then(() => false)]);
}
