// @ts-check
// The book the server keeps of a character's paid services: `n` the counts each service's seed reads (so each paid ask
// rolls anew), `k` the keys it opened, each with the event minute it opened at, and `a` each service's last answer,
// which the page reads its words from. Only acts write it. A leaf: the save, the field table and the rules read it.

/** The most counts, keys and answers one book holds: room for every service the server pays for. */
const COUNTS_MOST = 64;
const KEYS_MOST = 512;
const ANSWERS_MOST = 32;
/** A key's name: a short word the act that wrote it names. */
const KEY_RE = /^[a-z][a-z0-9:._-]{0,47}$/;
/** The book's parts. */
const PARTS = Object.freeze(['n', 'k', 'a']);
/** The most an answer's list holds, and the largest number in one. */
const ANSWER_LIST_MOST = 8;
const ANSWER_MOST = 1_000_000_000;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
/** A part of `most` entries at most, each named by KEY_RE and holding a value `ok` takes. */
const part = (/** @type {unknown} */ v, /** @type {number} */ most, /** @type {(x: unknown) => boolean} */ ok) =>
  record(v) &&
  Object.keys(/** @type {object} */ (v)).length <= most &&
  Object.entries(/** @type {object} */ (v)).every(([k, x]) => KEY_RE.test(k) && ok(x));
/** One service's last answer: a whole number, or a short list of them. @param {unknown} v */
const answer = (v) =>
  (whole(v) && /** @type {number} */ (v) <= ANSWER_MOST) ||
  (Array.isArray(v) && v.length <= ANSWER_LIST_MOST && v.every((x) => whole(x) && x <= ANSWER_MOST));

/** Whether `v` is a book as the acts write it. @param {unknown} v */
export function rewardBookOk(v) {
  if (!record(v)) return false;
  const b = /** @type {Record<string, unknown>} */ (v);
  return (
    Object.keys(b).every((k) => PARTS.includes(k)) &&
    (b.n === undefined || part(b.n, COUNTS_MOST, whole)) &&
    (b.k === undefined || part(b.k, KEYS_MOST, whole)) &&
    (b.a === undefined || part(b.a, ANSWERS_MOST, answer))
  );
}

/** Whether a book holds nothing: none, or no part with an entry. @param {unknown} v */
export const rewardBookEmpty = (v) =>
  v == null ||
  (record(v) && Object.values(/** @type {object} */ (v)).every((p) => !record(p) || !Object.keys(p).length));

/** `v` as a fresh book the acts can write, or an empty one when it is none. @param {unknown} v */
export function rewardBookOf(v) {
  if (!rewardBookOk(v)) return { n: {}, k: {}, a: {} };
  const b = /** @type {any} */ (v);
  const a = Object.fromEntries(Object.entries(b.a ?? {}).map(([k, x]) => [k, Array.isArray(x) ? [...x] : x]));
  return { n: { ...(b.n ?? {}) }, k: { ...(b.k ?? {}) }, a };
}

/** A book as the save writes it: its parts with entries, or null when it holds none. @param {unknown} v */
export function storedRewardBook(v) {
  if (!rewardBookOk(v) || rewardBookEmpty(v)) return null;
  const b = rewardBookOf(v);
  /** @type {Record<string, unknown>} */
  const out = {};
  for (const k of PARTS)
    if (Object.keys(b[/** @type {'n' | 'k' | 'a'} */ (k)]).length) out[k] = b[/** @type {'n' | 'k' | 'a'} */ (k)];
  return out;
}
