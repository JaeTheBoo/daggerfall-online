// @ts-check
// A part of the frame that need not run every frame asks a rate here whether it is due. A rate is in real time: a part
// runs as often at 60 frames a second as at 144, never more than once a frame, and its average holds when frames come
// unevenly. While the rates are off every ask is due, so a part behaves as it does when it runs every frame: that is
// how a tool and a test read it. The page turns them on at its start; `?rates=off` keeps them off, to compare.
import { pageParam } from './pageQuery.js';

/** The switch: off until the page turns it on. */
export const FRAME_RATES = { on: false };
/** How often each kept part runs, a second. */
export const RATE_HZ = Object.freeze({
  hover: 30,
  shelters: 5,
  lanternSigs: 20,
  grassLook: 4,
  hudStatus: 10,
  hudHands: 15,
  hudAdvance: 5,
});
/** A frame may come this long before a part is owed and still run it (ms): a frame's own jitter is not a missed turn. */
export const RATE_SLACK_MS = 1;

/** The page's word at its start: on, unless its address says `rates=off`.
 *  @param {string} [search] the page's query, the page's own when not handed */
export function startFrameRates(search) {
  FRAME_RATES.on = pageParam('rates', search) !== 'off';
  return FRAME_RATES.on;
}

/**
 * A rate of `hz` turns a second.
 * @param {number} hz
 * @param {() => number} [now] the clock, in ms
 */
export function createRate(hz, now = () => globalThis.performance?.now?.() ?? Date.now()) {
  const period = 1000 / hz;
  let owed = -Infinity;
  return {
    /** Is the part due? Always while the rates are off, and when `fresh` says its last answer no longer stands. */
    due(fresh = false) {
      if (!FRAME_RATES.on) return true;
      const t = now();
      if (!fresh && t < owed - RATE_SLACK_MS) return false;
      // counted from when it was owed, so the average holds; from now where it fell a whole turn behind
      owed = fresh || t - owed >= period ? t + period : owed + period;
      return true;
    },
  };
}
