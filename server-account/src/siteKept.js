// @ts-check
// A public read an isolate keeps for a while. However many ask at once while nothing is kept, the database is asked
// once: the rest wait on the read already begun and are handed its answer. A read that fails while an older answer is
// still held hands out the older one, so a page stays up through a database's bad minute.

/** How long an older answer is handed out after a read failed, before the read is tried again, seconds. */
export const KEPT_RETRY_S = 10;

/**
 * @template T
 * @typedef {{ until: number, body: T|undefined, flight: Promise<T>|null }} KeptSlot
 */

/** A slot that holds nothing yet. @returns {KeptSlot<any>} */
export const keptSlot = () => ({ until: 0, body: undefined, flight: null });

/**
 * What `slot` holds while it is fresh, else what `read` answers, kept for `life` seconds. One read runs at a time.
 * A failed read answers the older body where there is one, and throws where there is none.
 * @template T
 * @param {KeptSlot<T>} slot @param {number} nowS @param {number} life @param {() => Promise<T>} read
 * @returns {Promise<T>}
 */
export function keptRead(slot, nowS, life, read) {
  if (slot.body !== undefined && slot.until > nowS) return Promise.resolve(slot.body);
  if (slot.flight) return slot.flight;
  // The read begins a tick from now, so the slot holds its promise before anything the read does can end it.
  const flight = Promise.resolve()
    .then(read)
    .then(
      (body) => {
        slot.body = body;
        slot.until = nowS + life;
        return body;
      },
      (err) => {
        if (slot.body === undefined) throw err;
        console.warn('[site] a public read failed, and the answer held is handed out', /** @type {any} */ (err)?.message ?? err);
        slot.until = nowS + Math.min(life, KEPT_RETRY_S);
        return slot.body;
      },
    )
    .finally(() => {
      slot.flight = null;
    });
  slot.flight = flight;
  return flight;
}
