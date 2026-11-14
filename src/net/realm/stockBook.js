// @ts-check
// A place's stock. What a shop's shelf or a house's container holds today is rolled by the game server, and each
// character has its own copy: a piece leaves that copy once. A page asks its home for the lists of the building it stands in. The home
// adds what only it knows (the seat, the character and its level) and asks the game server's stock
// (game-server/src/stock.js), which keeps each list and what was taken from it until its day ends. A piece that
// arrives in a pack is the character's once the stock gives it up (server/src/homeStock.js).
import { stacks, stackKeyOf, printOf, countOf } from './pieceBook.js';

/** The path the stock answers on, beside the judge's and under the judge's key (actKinds.js JUDGE_PATH). */
export const STOCK_PATH = '/v1/stock';
/** The kind a roll names on a judge's thread (game-server/src/stockRolls.js). */
export const STOCK_ROLL_KIND = 'stock';
/** The longest body the stock reads, and how long a home waits for its answer. */
export const STOCK_BODY_MAX = 8192;
export const STOCK_WAIT_MS = 4000;
/** The sources one frame may ask, and the most pieces one list holds. */
export const STOCK_ASKS_MAX = 24;
export const STOCK_LIST_MAX = 128;
/** The asks and the takes a home sends the stock in a minute for one character. */
export const STOCKS_PER_MINUTE = 240;
/** A building type as the game numbers them. */
const TYPE_MOST = 255;

/** Each kind of stock, and how many of it one building may hold. */
export const STOCK_KINDS = Object.freeze({
  shelf: Object.freeze({ most: 24 }),
  house: Object.freeze({ most: 96 }),
  // a guild's shelves: soul gems, potions, magic items, and magic items with soul gems. Each character has its own
  guild: Object.freeze({ most: 4, own: true }),
  // a town's yards: the stable and the wagon yard. They stand in the street, and never sell out
  yard: Object.freeze({ most: 2, town: true }),
  // what a search of a crate, a chest or a grave turns up: each character's own, new each SEARCH_PERIOD_MINUTES,
  // taken for nothing, and asked wherever the character stands (`wide`): a dungeon, a building, a town, the road
  search: Object.freeze({ most: 1000, own: true, free: true, wide: true }),
});
/** How long one search's find stands: the minutes a searched object rests (searchables.js SEARCH_COOLDOWN_MINUTES). */
export const SEARCH_PERIOD_MINUTES = 300;
/** A searched object's kind as the page names it (searchables.js SEARCH_KINDS): a plain word. */
const SEARCH_KIND_RE = /^[A-Za-z]{2,24}$/;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const whole = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;

/**
 * A source as a page names it: its kind `k`, its place among the building's own (`i`), the building's type (`bt`),
 * and no more. A shop's quality and a cupboard's loot table are never the page's to name: the stock picks them.
 * @param {any} s
 */
export function stockSourceOk(s) {
  if (!record(s) || typeof s.k !== 'string' || !Object.hasOwn(STOCK_KINDS, s.k)) return false;
  const kind = STOCK_KINDS[/** @type {keyof typeof STOCK_KINDS} */ (s.k)];
  if (!whole(s.i, 0, kind.most - 1)) return false;
  // a search names the kind of thing searched, and whether it lies in a graveyard; it stands in no building
  if (s.k === 'search') return typeof s.sk === 'string' && SEARCH_KIND_RE.test(s.sk) && (s.gy === undefined || s.gy === 1) && s.bt === undefined;
  if (!whole(s.bt, 0, TYPE_MOST)) return false;
  return s.ql === undefined && s.r === undefined;
}
/** Whether source `s` is a search's. @param {any} s */
export const searchSource = (s) => s?.k === 'search';

/** A page's frame that asks for stock: `{ t: 'roll', q, s: [source, ...], g? }`, `g` the character's gender. @param {any} m */
export const stockFrameOk = (m) =>
  m?.t === 'roll' &&
  Number.isSafeInteger(m.q) &&
  Array.isArray(m.s) &&
  m.s.length > 0 &&
  m.s.length <= STOCK_ASKS_MAX &&
  (m.g === undefined || m.g === 'male' || m.g === 'female') &&
  m.s.every(stockSourceOk) &&
  // a frame asks a building's lists or searches, never both: the two read different seats
  (m.s.every(searchSource) || !m.s.some(searchSource));

/** The name of one list: its kind and place at `seat`, on the stock's day `day`; a kind each character has its own
 *  of names the character too. @param {string} seat @param {number} day @param {any} s @param {string} [id] */
export const stockKey = (seat, day, s, id = '') =>
  `${s.k}|${seat}|${s.i}|${day}${/** @type {any} */ (STOCK_KINDS)[s.k]?.own ? `|${id}` : ''}`;

/**
 * A list as the stock keeps it: its pieces as rolled, how many of each are left, which never sell out, and each
 * piece's print or stack kind, by which a take finds it.
 * `floor` is the least one of a piece costs at a counter, 0 where nothing is paid.
 * @param {any[]} items @param {(it: any, i: number) => boolean} [endless] @param {(it: any, i: number) => number} [floor]
 */
export function stockEntry(items, endless = () => false, floor = () => 0) {
  const list = items.slice(0, STOCK_LIST_MAX);
  return {
    items: list,
    left: list.map(countOf),
    endless: list.map((it, i) => !!endless(it, i)),
    floors: list.map((it, i) => Math.max(0, Math.floor(Number(floor(it, i)) || 0))),
    prints: list.map((it) => (stacks(it) ? null : printOf(it))),
    kinds: list.map((it) => (stacks(it) ? stackKeyOf(it) : null)),
  };
}
/** @typedef {ReturnType<typeof stockEntry>} StockEntry */

/** What is left of a list, to show: each piece with the count it has left, a taken one left out. @param {StockEntry} e */
export function stockShown(e) {
  const out = [];
  for (const [i, it] of e.items.entries()) {
    if (e.left[i] <= 0) continue;
    out.push(e.kinds[i] !== null && e.left[i] !== countOf(it) ? { ...it, stackCount: e.left[i] } : it);
  }
  return out;
}

/**
 * What a home asks the stock to give up: a single piece by its print (`p`), or `n` of a stack kind (`s`).
 * @param {any} it the piece as it arrived @param {number} [n]
 */
export const stockAskOf = (it, n) => (stacks(it) ? { s: stackKeyOf(it), n: n ?? countOf(it) } : { p: printOf(it) });

/** The list a page says a piece came off, as it names its sources: `shelf:1`, `house:4`, `search:212`. */
export const STOCK_AT_RE = /^(?:(?:shelf|house|guild|yard):(?:0|[1-9][0-9]?)|search:(?:0|[1-9][0-9]{0,2}))$/;
/** Whether `a` is an ask a list can be searched for; `at` is the list to look in first. @param {any} a */
export const stockAskOk = (a) =>
  record(a) &&
  (a.at === undefined || (typeof a.at === 'string' && STOCK_AT_RE.test(a.at))) &&
  (a.pay === undefined || whole(a.pay, 1, 1_000_000_000)) &&
  (typeof a.p === 'string'
    ? a.s === undefined && a.n === undefined
    : typeof a.s === 'string' && whole(a.n, 1, 1_000_000));

/**
 * The least `ask` costs off this list, by its pieces' floors: -1 when the list cannot give it up.
 * @param {StockEntry} e @param {{ p?: string, s?: string, n?: number }} ask
 */
export function stockFloorOf(e, ask) {
  if (typeof ask.p === 'string') {
    const i = e.prints.findIndex((p, at) => p === ask.p && e.left[at] > 0);
    return i < 0 ? -1 : e.floors[i];
  }
  const at = e.kinds.flatMap((k, i) => (k === ask.s && e.left[i] > 0 ? [i] : []));
  const need = ask.n ?? 0;
  if (!(need > 0) || !at.length) return -1;
  if (!at.some((i) => e.endless[i]) && at.reduce((n, i) => n + e.left[i], 0) < need) return -1;
  return Math.max(...at.map((i) => e.floors[i])) * need;
}

/**
 * Takes `ask` out of the list, or answers false and takes nothing: a single piece that is left, or the whole count
 * of a stack kind over the pieces of it. A piece that never sells out stays as it was.
 * @param {StockEntry} e @param {{ p?: string, s?: string, n?: number }} ask
 */
export function stockTake(e, ask) {
  if (typeof ask.p === 'string') {
    const i = e.prints.findIndex((p, at) => p === ask.p && e.left[at] > 0);
    if (i < 0) return false;
    if (!e.endless[i]) e.left[i] = 0;
    return true;
  }
  const at = e.kinds.flatMap((k, i) => (k === ask.s && e.left[i] > 0 ? [i] : []));
  let need = ask.n ?? 0;
  if (!(need > 0) || !at.length) return false;
  if (at.some((i) => e.endless[i])) return true;
  if (at.reduce((n, i) => n + e.left[i], 0) < need) return false;
  for (const i of at) {
    const took = Math.min(need, e.left[i]);
    e.left[i] -= took;
    need -= took;
  }
  return true;
}
