// @ts-check
// A public read an isolate keeps for a while. However many ask at once while nothing is kept, the database is asked
// once: the rest wait on the read already begun and are handed its answer. A read that fails while an older answer is
// still held hands out the older one, so a page stays up through a database's bad minute. Neither lasts for ever: a
// read that does not end is waited on a short while, and an older answer is handed out a bounded time past its own.

/** How long an older answer is handed out after a read failed, before the read is tried again, seconds. */
export const KEPT_RETRY_S = 10;
/** How long a read is waited on, seconds. A caller that finds one older begins another. */
export const KEPT_FLIGHT_S = 10;
/** How long past its own time an answer is still handed out while its source fails, seconds. */
export const KEPT_STALE_S = 600;

/**
 * `until` is when the body stops being handed out unread, `good` when its own time ends, `began` when the read in
 * `flight` began.
 * @template T
 * @typedef {{ until: number, good: number, body: T|undefined, flight: Promise<T>|null, began: number }} KeptSlot
 */

/** A slot that holds nothing yet. @returns {KeptSlot<any>} */
export const keptSlot = () => ({ until: 0, good: 0, body: undefined, flight: null, began: 0 });

/**
 * What `slot` holds while it is fresh, else what `read` answers, kept for `life` seconds. One read runs at a time,
 * unless the one running began KEPT_FLIGHT_S ago or more: the request that began it may have been cut off, and its
 * read with it. A failed read answers the older body until KEPT_STALE_S past that body's time, and throws after
 * that or where there is none. `later` is the Worker's own wait: handed the read, it lets the read end after the
 * request that began it.
 * @template T
 * @param {KeptSlot<T>} slot @param {number} nowS @param {number} life @param {() => Promise<T>} read
 * @param {((work: Promise<any>) => void)|null} [later]
 * @returns {Promise<T>}
 */
export function keptRead(slot, nowS, life, read, later = null) {
  if (slot.body !== undefined && slot.until > nowS) return Promise.resolve(slot.body);
  if (slot.flight && nowS - slot.began < KEPT_FLIGHT_S) return slot.flight;
  // The read begins a tick from now, so the slot holds its promise before anything the read does can end it.
  /** @type {Promise<T>} */
  const flight = Promise.resolve()
    .then(read)
    .then(
      (body) => {
        // a read that another outran keeps its answer for its own callers: the slot holds the newer one
        if (slot.body === undefined || nowS + life >= slot.good) {
          slot.body = body;
          slot.good = nowS + life;
          slot.until = slot.good;
        }
        return body;
      },
      (err) => {
        const held = slot.body;
        if (held === undefined || nowS >= slot.good + KEPT_STALE_S) {
          slot.body = undefined;
          throw err;
        }
        console.warn('[site] a public read failed, and the answer held is handed out', /** @type {any} */ (err)?.message ?? err);
        if (slot.flight === flight) slot.until = Math.min(nowS + Math.min(life, KEPT_RETRY_S), slot.good + KEPT_STALE_S);
        return held;
      },
    )
    .finally(() => {
      if (slot.flight === flight) slot.flight = null;
    });
  slot.flight = flight;
  slot.began = nowS;
  if (later) later(flight.catch(() => {}));
  return flight;
}
