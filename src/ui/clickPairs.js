// @ts-check
// A double click, paired by hand. Most lists draw themselves again on the first click, so the thing under the pointer is
// a new node by the second, and the browser's own dblclick never comes.

/** How long after a first click a second still makes a pair, in milliseconds. */
export const DOUBLE_CLICK_MS = 500;

/** No first click is waiting for its second. */
const NONE = Object.freeze({ key: null, item: null, at: -Infinity });

/** The clicks of one list. */
export function createClickPairs() {
  /** @type {{ key: any, item: any, at: number }} */
  let first = NONE;
  /** Whether the first click is still near enough to pair with this one. @param {any} event */
  const isInTime = (event) => Number.isFinite(event?.timeStamp) && event.timeStamp - first.at <= DOUBLE_CLICK_MS;
  return {
    /**
     * What the first click stood for, when this one is the second of a pair on `key`. Else null, and this click waits as
     * a first. The browser must count it a second click too (`detail` 2): clicks on other things between the two make no
     * pair. A click with no pointer behind it (`detail` 0: a key, a pad) never pairs.
     * @param {any} key @param {any} item what this click stands for @param {any} event the click
     */
    second(key, item, event) {
      if (!Number.isFinite(event?.timeStamp) || !event.detail) {
        first = NONE;
        return null;
      }
      const paired = first.key === key && isInTime(event) && event.detail >= 2 ? first.item : null;
      first = paired ? NONE : { key, item, at: event.timeStamp };
      return paired;
    },
    /** What the waiting first click stood for, whatever this click is on, or null. No first click waits after. @param {any} event */
    takeFirst(event) {
      const waiting = isInTime(event) ? first.item : null;
      first = NONE;
      return waiting;
    },
    /** Forgets the first click. */
    clear() {
      first = NONE;
    },
  };
}
