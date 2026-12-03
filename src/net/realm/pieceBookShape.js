// @ts-check
// The shape of a home's piece book (pieceBook.js has its rules): what the held clock carries as `pb`. Kept apart so
// the clock reads it with no item code behind it.

/** A piece's id: 16 hex digits (item/itemLaw.js ITEM_UID_RE). */
export const PIECE_UID_RE = /^[0-9a-f]{16}$/;
/** The most arrivals one frame asks for, and the most a home holds accepted between two saves. */
export const ARRIVALS_MAX = 16;
export const ACCEPTED_MAX = 512;
/** The most pieces a home remembers as gone with no word. The oldest are let go. */
export const AWAY_MAX = 512;
/** The most stacking kinds a home keeps room for, and the most pieces it holds offered or given. */
export const STACK_ROOMS_MAX = 256;
export const OFFERED_MAX = 256;
/** The most pieces a home remembers the price of, bought at a counter. */
export const BOUGHT_MAX = 512;
/** The most pieces a home holds told wear for between two folds, and the most wear a piece is told to have. */
export const WORN_MAX = 128;
export const WEAR_MOST = 1e7;
/** The most pieces a home remembers it took in on the page's word alone (`un`): none of them is handed on. */
export const UNPROVED_MAX = 1024;
/** The most mends a home holds paid for and not yet risen. */
export const MENDS_PAID_MAX = 128;
/** A piece's wear as a frame or a book may say it: a number from nothing to WEAR_MOST. @param {unknown} c */
export const wearOk = (c) => typeof c === 'number' && Number.isFinite(c) && c >= 0 && c <= WEAR_MOST;
/** @typedef {{ wr?: [string, number, number][] }} Worn the wear told of a piece and not yet in the save: id, wear, the page's count of saves then */

/** @typedef {{ bt?: [string, number][], bk?: Record<string, [number, number]> }} Bought what was bought at a counter */
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/** The most stack records a home keeps as the server made them (`sr`), and the most marks of single pieces (`pm`). */
export const SERVED_KEPT_MAX = 256;
export const PIECE_MARKS_MAX = 1024;
/** Whose a served record is: a grant (`g`), what this character put down (`h`), or a receipt's slot (`s:` id `.` slot). */
export const SERVED_TAG_RE = /^(g|h|s:[0-9a-z]{1,11}\.\d{1,2})$/;
/**
 * What the server made that a save does not hold yet, kept where the books are so a restart loses none of it: `sr`
 * a stack's record and how many, `pm` a single piece's id (or none), print, whether it is known and its wear (-1 for
 * none). A record arrives as itself, and a piece with what is known of it and its wear (homeServedArrivals.js).
 * @typedef {{ sr?: [string, any, number][], pm?: [string, string, string, number, number][] }} Served
 */
const servedOf = (/** @type {Record<string, unknown>} */ o, /** @type {any} */ out) => {
  const sr = (Array.isArray(o.sr) ? o.sr : []).filter(
    (e) =>
      Array.isArray(e) &&
      e.length === 3 &&
      typeof e[0] === 'string' &&
      SERVED_TAG_RE.test(e[0]) &&
      record(e[1]) &&
      Number.isSafeInteger(e[2]) &&
      e[2] > 0,
  );
  if (sr.length) out.sr = sr.slice(-SERVED_KEPT_MAX).map((e) => [e[0], e[1], e[2]]);
  const mark = (/** @type {any} */ e) =>
    Array.isArray(e) &&
    e.length === 5 &&
    typeof e[0] === 'string' &&
    SERVED_TAG_RE.test(e[0]) &&
    typeof e[1] === 'string' &&
    (e[1] === '' || PIECE_UID_RE.test(e[1])) &&
    typeof e[2] === 'string' &&
    e[2].length <= 16 &&
    (e[3] === 0 || e[3] === 1) &&
    (e[4] === -1 || wearOk(e[4]));
  const pm = (Array.isArray(o.pm) ? o.pm : []).filter(mark);
  if (pm.length) out.pm = pm.slice(-PIECE_MARKS_MAX).map((e) => [e[0], e[1], e[2], e[3], e[4]]);
};

/**
 * The piece book on the held clock (`pb`): `ar` arrivals and `up` changes of power accepted since the save, `sk` each
 * stack kind's room, `aw` and `uk` pieces and counts gone from a save unsaid; `of`, `gv`, `os` and `on` what was put
 * down for others (offered, given, each kind's count); `un` and `uc` what came in on the page's word while watched.
 * @typedef {{ ar?: [string, string][], up?: [string, string][], aw?: [string, string][], sk?: Record<string, number>,
 *   uk?: Record<string, number>, of?: [string, string][], gv?: string[], os?: Record<string, number>, on?: Record<string, number>,
 *   un?: string[], uc?: Record<string, number> } & Bought & Worn & Served} PieceBook
 */
const pairs = (/** @type {unknown} */ v, /** @type {number} */ most) =>
  Array.isArray(v)
    ? /** @type {[string, string][]} */ (
        v
          .filter(
            (e) =>
              Array.isArray(e) &&
              e.length === 2 &&
              typeof e[0] === 'string' &&
              PIECE_UID_RE.test(e[0]) &&
              typeof e[1] === 'string' &&
              e[1].length <= 16,
          )
          .slice(-most)
          .map((e) => [e[0], e[1]])
      )
    : [];
const tally = (/** @type {unknown} */ v) =>
  record(v)
    ? Object.entries(/** @type {Record<string, unknown>} */ (v))
        .filter(([k, n]) => /^[0-9a-z]{1,11}$/.test(k) && Number.isSafeInteger(n) && /** @type {number} */ (n) > 0)
        .slice(-STACK_ROOMS_MAX)
    : [];

/** `v` as a piece book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {PieceBook | null} */
export function pieceBookOf(v) {
  if (!record(v)) return null;
  const o = /** @type {Record<string, unknown>} */ (v);
  /** @type {any} */
  const out = {};
  for (const [k, most] of /** @type {const} */ ([
    ['ar', ACCEPTED_MAX],
    ['up', ACCEPTED_MAX],
    ['aw', AWAY_MAX],
    ['of', OFFERED_MAX],
  ])) {
    const list = pairs(o[k], most);
    if (list.length) out[k] = list;
  }
  const gv = Array.isArray(o.gv)
    ? o.gv.filter((u) => typeof u === 'string' && PIECE_UID_RE.test(u)).slice(-OFFERED_MAX)
    : [];
  if (gv.length) out.gv = [...gv];
  const un = Array.isArray(o.un)
    ? [...new Set(o.un.filter((u) => typeof u === 'string' && PIECE_UID_RE.test(u)))].slice(-UNPROVED_MAX)
    : [];
  if (un.length) out.un = un;
  for (const k of ['sk', 'uk', 'os', 'on', 'uc']) {
    const t = tally(o[k]);
    if (t.length) out[k] = Object.fromEntries(t);
  }
  // a count put down with its record, by the stack's power (pieceBook.js stackPowerOf), until the save gives it up
  const ot = tally(o.ot);
  if (ot.length) out.ot = Object.fromEntries(ot);
  // what was bought at a counter: `bt` a piece's id and what it cost, `bk` a stacking kind's count and cost
  const whole = (/** @type {unknown} */ n) => Number.isSafeInteger(n) && /** @type {number} */ (n) >= 0;
  const bt = Array.isArray(o.bt)
    ? o.bt
        .filter(
          (e) =>
            Array.isArray(e) && e.length === 2 && typeof e[0] === 'string' && PIECE_UID_RE.test(e[0]) && whole(e[1]),
        )
        .slice(-BOUGHT_MAX)
    : [];
  if (bt.length) out.bt = bt.map((e) => [e[0], e[1]]);
  const bk = record(o.bk)
    ? Object.entries(/** @type {Record<string, unknown>} */ (o.bk))
        .filter(
          ([k, e]) =>
            /^[0-9a-z]{1,11}$/.test(k) && Array.isArray(e) && e.length === 2 && whole(e[0]) && e[0] > 0 && whole(e[1]),
        )
        .slice(-STACK_ROOMS_MAX)
    : [];
  if (bk.length)
    out.bk = Object.fromEntries(bk.map(([k, e]) => [k, [/** @type {any} */ (e)[0], /** @type {any} */ (e)[1]]]));
  // the wear told since the last fold: one entry a piece, the last told
  /** @type {Map<string, [string, number, number]>} */
  const wr = new Map();
  for (const e of Array.isArray(o.wr) ? o.wr : []) {
    if (
      !Array.isArray(e) ||
      e.length !== 3 ||
      typeof e[0] !== 'string' ||
      !PIECE_UID_RE.test(e[0]) ||
      !wearOk(e[1]) ||
      !whole(e[2])
    )
      continue;
    wr.delete(e[0]);
    wr.set(e[0], [e[0], e[1], e[2]]);
  }
  if (wr.size) out.wr = [...wr.values()].slice(-WORN_MAX);
  // the mends a repair act paid for (pieceBook.js mendsPaid): a piece's id and the wear it may rise to, once
  const rp = Array.isArray(o.rp)
    ? o.rp
        .filter(
          (e) =>
            Array.isArray(e) && e.length === 2 && typeof e[0] === 'string' && PIECE_UID_RE.test(e[0]) && wearOk(e[1]),
        )
        .slice(-MENDS_PAID_MAX)
    : [];
  if (rp.length) out.rp = rp.map((e) => [e[0], e[1]]);
  servedOf(o, out);
  return Object.keys(out).length ? out : null;
}
