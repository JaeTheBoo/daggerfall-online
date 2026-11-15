// @ts-check
// The shape of a home's spoils book (spoilBook.js has its rules): what the held clock carries as `sb`. Kept apart so
// the clock reads it with no item code behind it.

/** The kind the game server rolls spoils by, beside its acts (game-server/src/spoilRolls.js). */
export const SPOIL_ROLL_KIND = 'spoilroll';
/** The pools whose receipts a home rolls. */
export const SPOIL_POOLS = Object.freeze(['gate', 'raid', 'staff', 'dragon', 'serpent', 'ketch', 'sd', 'star', 'bounty', 'mark', 'eg', 'tithe', 'delve']);
/** The pools whose word is the game server's own kills, not a relay's receipt: a board's bounty, a hunter's mark. */
export const SPOIL_EARNED = Object.freeze(['bounty', 'mark']);
/** The longest receipt a frame carries (the Elite Breach's, the longest, is 640). */
export const SPOIL_RECEIPT_MAX = 1024;
/** The most receipts the book holds open, the most it remembers spent, and the most things one roll holds. */
export const SPOIL_OPEN_MAX = 32;
export const SPOIL_DONE_MAX = 256;
export const SPOIL_SLOTS_MAX = 64;
/** The highest level a roll is made at. */
export const SPOIL_LEVEL_MOST = 999;
/** A kill row's flag: its kills were stood as a hunter's mark. */
export const SPOIL_KILL_MARK = 1;
/** The most kill rows the book keeps (spoilKills.js). Honest play stays far under it: a row is one kind's kills on one
 *  game day, a board posts under sixty kinds, a bounty's row lives five game days, and a mark's needs a mark the
 *  server stood. */
export const SPOIL_KILL_ROWS_MAX = 1024;

const ID_RE = /^[0-9a-z]{1,11}$/;
const SLOT_KEY_RE = /^(g|[ps]:[0-9a-z]{1,11})$/;
const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/**
 * A slot `[key, n]`: `g` coin, `p:<print>` a piece, `s:<stack key>` n of a stack; 0 spent. `tp`: Tribute unclaimed.
 * A receipt open: `[id, until (epoch s), level, slots]`; spent: `[id, until]`. Kills: `[kind, flags, game day, count]`.
 * @typedef {[string, number] | 0} SpoilSlot
 * @typedef {[number, number, number, number]} SpoilKill
 * @typedef {{ o?: [string, number, number, SpoilSlot[]][], d?: [string, number][], k?: SpoilKill[], tp?: number }} SpoilBook
 */

/** Whether `v` is a slot. @param {unknown} v */
const slotOk = (v) => v === 0 || (Array.isArray(v) && v.length === 2 && typeof v[0] === 'string' && SLOT_KEY_RE.test(v[0]) && count(v[1]) && v[1] > 0);

/** `v` as a spoils book, a fresh copy, or null when it holds nothing. @param {unknown} v @returns {SpoilBook | null} */
export function spoilBookOf(v) {
  if (!record(v)) return null;
  const o = /** @type {Record<string, unknown>} */ (v);
  /** @type {SpoilBook} */
  const out = {};
  const open = Array.isArray(o.o)
    ? o.o.filter((e) => Array.isArray(e) && e.length === 4 && typeof e[0] === 'string' && ID_RE.test(e[0]) && count(e[1]) && count(e[2]) && e[2] >= 1 && e[2] <= SPOIL_LEVEL_MOST && Array.isArray(e[3]) && e[3].length <= SPOIL_SLOTS_MAX && e[3].every(slotOk)).slice(-SPOIL_OPEN_MAX)
    : [];
  if (open.length) out.o = open.map((e) => [e[0], e[1], e[2], e[3].map((s) => (s === 0 ? 0 : [s[0], s[1]]))]);
  const done = Array.isArray(o.d) ? o.d.filter((e) => Array.isArray(e) && e.length === 2 && typeof e[0] === 'string' && ID_RE.test(e[0]) && count(e[1])).slice(-SPOIL_DONE_MAX) : [];
  if (done.length) out.d = done.map((e) => [e[0], e[1]]);
  const kills = Array.isArray(o.k) ? o.k.filter((e) => Array.isArray(e) && e.length === 4 && e.every(count) && e[1] <= 0xff && e[3] > 0).slice(-SPOIL_KILL_ROWS_MAX) : [];
  if (kills.length) out.k = kills.map((e) => [e[0], e[1], e[2], e[3]]);
  if (count(o.tp) && Number(o.tp) > 0) out.tp = Number(o.tp);
  return Object.keys(out).length ? out : null;
}
