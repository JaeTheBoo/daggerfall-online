// @ts-check
// The shape of a home's spoils book (spoilBook.js has its rules): what the held clock carries as `sb`. Kept apart so
// the clock reads it with no item code behind it.

/** The kind the game server rolls spoils by, beside its acts (game-server/src/spoilRolls.js). */
export const SPOIL_ROLL_KIND = 'spoilroll';
/** The pools whose receipts a home rolls. */
export const SPOIL_POOLS = Object.freeze(['gate', 'raid', 'staff', 'dragon', 'serpent', 'ketch', 'sd', 'star', 'bounty', 'mark']);
/** The pools whose word is the game server's own kills, not a relay's receipt: a board's bounty, a hunter's mark. */
export const SPOIL_EARNED = Object.freeze(['bounty', 'mark']);
/** How many times a page asks a receipt's spoils when no answer came (src/systems/spoilHome.js). */
export const SPOIL_TRIES = 4;
/** The longest receipt a frame carries (the Elite Breach's, the longest, is 640). */
export const SPOIL_RECEIPT_MAX = 1024;
/** The most receipts the book holds open, the most it remembers spent, and the most things one roll holds. */
export const SPOIL_OPEN_MAX = 32;
export const SPOIL_DONE_MAX = 256;
export const SPOIL_SLOTS_MAX = 64;
/** The highest level a roll is made at. */
export const SPOIL_LEVEL_MOST = 999;
/** The most kills the book keeps, as the game server told them, and how many seconds one is kept. */
export const SPOIL_KILLS_MAX = 64;
export const SPOIL_KILL_LIFE_S = 6 * 3600;
/** A kill's flag: the foe was a hunter's mark. */
export const SPOIL_KILL_MARK = 1;
/** The most Tribute gold the book holds told and not yet claimed. */
export const SPOIL_TRIBUTE_MOST = 1_000_000;

const ID_RE = /^[0-9a-z]{1,11}$/;
const SLOT_KEY_RE = /^(g|[ps]:[0-9a-z]{1,11})$/;
const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/**
 * A slot: `[key, n]` where key is `g` (coin, n its amount), `p:<print>` (a piece) or `s:<stack key>` (n of a stacking
 * kind), or 0 once spent. An open receipt: `[id, until (epoch seconds), level, slots]`. A spent one: `[id, until]`.
 * A kill the game server told and no reward spent yet: `[kind, level, flags, epoch second]`. `tp`: the gold the
 * game server told the kills' worn Tributes paid, not yet claimed.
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
  const kills = Array.isArray(o.k) ? o.k.filter((e) => Array.isArray(e) && e.length === 4 && e.every(count) && e[1] <= SPOIL_LEVEL_MOST && e[2] <= 0xff).slice(-SPOIL_KILLS_MAX) : [];
  if (kills.length) out.k = kills.map((e) => [e[0], e[1], e[2], e[3]]);
  const tp = Number(o.tp);
  if (count(o.tp) && tp > 0) out.tp = Math.min(tp, SPOIL_TRIBUTE_MOST);
  return Object.keys(out).length ? out : null;
}
