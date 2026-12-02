// @ts-check
// The made book: the goods of the account service's made words a character's home has spent (madeGrant.js). Each good
// is spent once: the potions of one brew, each material of one withdrawal or harvest, one crafted piece, one temper.
// It is the made prover's own book in the proof book (proofBook.js `pv`), so a good spent before a restart is still
// spent after it. It keeps the newest goods; one let go raises the floor to its word's time, and a word made before
// the floor is refused, so no spent good comes back. A word's time is its work's, the same on every repeat. Pure.

/** The most spent goods the book keeps: well inside the proof book's room for a prover's own book. */
export const MADE_SPENT_MAX = 96;
/** A spent good as the book keeps it: its word's id (16 hex), and after a dot the good's place in the word. */
export const MADE_ID_RE = /^[0-9a-f]{16}(\.[0-2])?$/;

/** @typedef {{ f?: number, s?: [string, number][] }} MadeBook `f` the floor (epoch seconds), `s` each good and its word's time */

const time = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const entry = (/** @type {unknown} */ e) =>
  Array.isArray(e) && e.length === 2 && typeof e[0] === 'string' && MADE_ID_RE.test(e[0]) && time(e[1]);

/** `v` as a made book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {MadeBook | null} */
export function madeBookOf(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const o = /** @type {Record<string, unknown>} */ (v);
  /** @type {MadeBook} */
  const out = {};
  if (time(o.f) && /** @type {number} */ (o.f) > 0) out.f = /** @type {number} */ (o.f);
  const s = (Array.isArray(o.s) ? o.s : []).filter(entry).slice(-MADE_SPENT_MAX);
  if (s.length) out.s = s.map((e) => /** @type {[string, number]} */ ([e[0], e[1]]));
  return Object.keys(out).length ? out : null;
}

/** Whether good `id` was spent from `book`. @param {MadeBook | null} book @param {string} id */
export const madeSpentIn = (book, id) => (book?.s ?? []).some(([u]) => u === id);
/** Whether a word made at `at` is older than the book's floor. @param {MadeBook | null} book @param {number} at */
export const madeUnderFloor = (book, at) => at < (book?.f ?? 0);

/**
 * `book` with good `id` of a word made at `at` spent. Past the most it keeps, the oldest go and the floor rises to the
 * newest time among them. @param {MadeBook | null} book @param {string} id @param {number} at @returns {MadeBook}
 */
export function madeSpent(book, id, at) {
  const b = madeBookOf(book) ?? {};
  const s = [...(b.s ?? []), /** @type {[string, number]} */ ([id, at])];
  const over = s.length - MADE_SPENT_MAX;
  let f = b.f ?? 0;
  if (over > 0) {
    // the oldest by time go; the floor keeps every one of them out
    s.sort((x, y) => x[1] - y[1]);
    for (const [, t] of s.splice(0, over)) f = Math.max(f, t + 1);
  }
  return { ...(f > 0 ? { f } : {}), s };
}
