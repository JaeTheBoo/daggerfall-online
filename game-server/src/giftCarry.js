// @ts-check
// A judged act's gift (actVerdict.js sessionMinutes) that came while its character held no live seat, kept on the
// character's carries for its next join (judgedGifts.js takeGifts), and the gifts its count took, so a gift answered
// twice is taken once: a page that asks again after a lost answer asks on the same session, whose seed names the gift.
// It stands apart, with nothing imported, so the main thread that keeps the carries between workers (pool.js) reads no
// room's machinery to note one.

/** How many gifts a character's carries keep as taken, and how many wait there for its next join. */
export const GIFTS_TAKEN_KEPT = 32;
export const GIFTS_WAITING_MAX = 8;

/** The pools a gift fills whole: `fill` names them, `h`, `m` and `f` (curseCatch.js curseFillOf). @param {any} gift */
export const fillOf = (gift) => (typeof gift?.fill === 'string' && /^[hmf]{1,3}$/.test(gift.fill) ? gift.fill : '');
/** Whether a gift gives anything: minutes of rounds, or pools filled. @param {any} gift */
export const giftGives = (gift) => (Number.isSafeInteger(gift?.minutes) && gift.minutes > 0) || fillOf(gift) !== '';

/** Whether gift `id` was taken on carries `carry`, or waits there already. @param {any} carry @param {unknown} id */
export const giftKnown = (carry, id) =>
  typeof id === 'string' && (((carry?.giftsTaken ?? []).includes(id)) || (carry?.gifts ?? []).some((/** @type {any} */ g) => g?.id === id));

/**
 * Notes on `carry` gift `gift` for its next join: one with no id or nothing to give, or one known, is not. Answers
 * whether it was. @param {any} carry @param {{ minutes?: unknown, fill?: unknown, id?: unknown }} gift
 */
export function giftWaits(carry, gift) {
  if (!carry || typeof gift?.id !== 'string' || !giftGives(gift) || giftKnown(carry, gift.id)) return false;
  const fill = fillOf(gift);
  carry.gifts = [...(carry.gifts ?? []), { ...(gift.minutes > 0 ? { minutes: gift.minutes } : {}), ...(fill ? { fill } : {}), id: gift.id }].slice(-GIFTS_WAITING_MAX);
  return true;
}

/** Notes gift `id` taken on `carry`, the oldest let go past GIFTS_TAKEN_KEPT. @param {any} carry @param {unknown} id */
export function giftTaken(carry, id) {
  if (!carry || typeof id !== 'string') return;
  carry.giftsTaken = [...(carry.giftsTaken ?? []).filter((/** @type {string} */ x) => x !== id), id].slice(-GIFTS_TAKEN_KEPT);
}
