// @ts-check
// The shape of a home's piece book (pieceBook.js has its rules): what the held clock carries as `pb`. Kept apart so
// the clock reads it with no item code behind it.

/** A piece's id: 16 hex digits (item/itemLaw.js ITEM_UID_RE). */
export const PIECE_UID_RE = /^[0-9a-f]{16}$/;
/** The most arrivals one frame asks for, and the most a home holds accepted between two saves. */
export const ARRIVALS_MAX = 16;
export const ACCEPTED_MAX = 512;
/** The most pieces a home remembers as away: put down, on a shelf, sold. The oldest are let go. */
export const AWAY_MAX = 512;
/** The most stacking kinds a home keeps room for. */
export const STACK_ROOMS_MAX = 256;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/**
 * The home's piece book, beside the claim book on the held clock (`pb`): `ar` the arrivals accepted since the last
 * save (id and print), `up` the changes of power accepted (id and print), `aw` the pieces away (id and print), and
 * `sk` the room each stacking kind has to rise.
 * @typedef {{ ar?: [string, string][], up?: [string, string][], aw?: [string, string][], sk?: Record<string, number> }} PieceBook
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
/** `v` as a piece book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {PieceBook | null} */
export function pieceBookOf(v) {
  if (!record(v)) return null;
  const o = /** @type {Record<string, unknown>} */ (v);
  /** @type {PieceBook} */
  const out = {};
  const ar = pairs(o.ar, ACCEPTED_MAX);
  if (ar.length) out.ar = ar;
  const up = pairs(o.up, ACCEPTED_MAX);
  if (up.length) out.up = up;
  const aw = pairs(o.aw, AWAY_MAX);
  if (aw.length) out.aw = aw;
  const sk = record(o.sk)
    ? Object.entries(/** @type {Record<string, unknown>} */ (o.sk))
        .filter(([k, n]) => /^[0-9a-z]{1,11}$/.test(k) && Number.isSafeInteger(n) && /** @type {number} */ (n) > 0)
        .slice(-STACK_ROOMS_MAX)
    : [];
  if (sk.length) out.sk = /** @type {Record<string, number>} */ (Object.fromEntries(sk));
  return Object.keys(out).length ? out : null;
}
