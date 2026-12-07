// @ts-check
// A place's stock. What a shop's shelf or a house's container holds today is rolled by the game server, and each
// character has its own copy: a piece leaves that copy once. A page asks its home for the lists of the building it stands in. The home
// adds what only it knows (the seat, the character and its level) and asks the game server's stock
// (game-server/src/stock.js), which keeps each list and what was taken from it until its day ends. A piece that
// arrives in a pack is the character's once the stock gives it up (server/src/homeStock.js).
import { stacks, stackKeyOf, printOf, countOf } from './pieceBook.js';
import { GOLD_TEMPLATE } from '../../systems/inventory.js';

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

/** How long one search's find stands: the minutes a searched object rests (searchables.js SEARCH_COOLDOWN_MINUTES). */
export const SEARCH_PERIOD_MINUTES = 300;
/**
 * Each kind of stock, and how many of it one place may hold. `own`: each character's own roll; `town`: the town's,
 * never sold out; `free`: taken for nothing; `wide`: asked wherever the character sits, a dungeon and the road's cell
 * too; `alone`: its pieces come off its own list, never another's; `period`: the minutes one roll stands, a sky day
 * where none is named; `lone`: one list a period for each character, wherever it is asked; `breach`: its period is
 * the breach the source names (`n`, the gate's number), not a span of the sky's minutes.
 */
export const STOCK_KINDS = Object.freeze({
  shelf: Object.freeze({ most: 24 }),
  house: Object.freeze({ most: 96 }),
  // a guild's shelves: soul gems, potions, magic items, and magic items with soul gems. Each character has its own
  guild: Object.freeze({ most: 4, own: true }),
  // a town's yards: the stable and the wagon yard. They stand in the street, and never sell out
  yard: Object.freeze({ most: 2, town: true }),
  // what a search of a crate, a chest or a grave turns up: each character's own, new once the thing has rested
  search: Object.freeze({ most: 1000, own: true, free: true, wide: true, alone: true, period: SEARCH_PERIOD_MINUTES }),
  // the treasure piles a tavern, a thieves' hall or an assassins' hall stands at its markers
  treasure: Object.freeze({ most: 32, own: true, free: true, alone: true }),
  // a World of Daggerfall camp's pile on the road, named by its pixel in the cell and its marker
  camp: Object.freeze({ most: 4096, own: true, free: true, wide: true, alone: true }),
  // the chest a broken rite leaves its breaker: one a breach, wherever the circle stands
  rite: Object.freeze({ most: 1, own: true, free: true, wide: true, alone: true, lone: true, breach: true }),
});
/** A kind's rule by a source or a list's name. @param {unknown} k */
export const stockKindOf = (k) =>
  typeof k === 'string' && Object.hasOwn(STOCK_KINDS, k) ? /** @type {any} */ (STOCK_KINDS)[k] : null;
/** A searched object's kind as the page names it (searchables.js SEARCH_KINDS): a plain word. */
const SEARCH_KIND_RE = /^[A-Za-z]{2,24}$/;
/** A building type as the game numbers them, a location type (DFRegion.LocationTypes), and a faction's id. */
const LOCATION_TYPE_MOST = 18;
const FACTION_MOST = 1_000_000;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const whole = (/** @type {unknown} */ v, /** @type {number} */ lo, /** @type {number} */ hi) =>
  Number.isSafeInteger(v) && /** @type {number} */ (v) >= lo && /** @type {number} */ (v) <= hi;

/** Whether `s` holds only the fields `keys` names. @param {any} s @param {string[]} keys */
const only = (s, keys) => Object.keys(s).every((k) => keys.includes(k));

/**
 * A source as a page names it: its kind `k`, its place among the place's own (`i`), the building's type (`bt`),
 * and no more. A shop's quality and a cupboard's loot table are never the page's to name: the stock picks them.
 * A treasure pile may say the location's type (`lt`) and the hall's faction (`f`) where the files name neither, and
 * a camp whether a Bounty doubles it (`b`). A rite's chest names its breach by the gate's number (`n`).
 * @param {any} s
 */
export function stockSourceOk(s) {
  if (!record(s) || typeof s.k !== 'string' || !Object.hasOwn(STOCK_KINDS, s.k)) return false;
  const kind = STOCK_KINDS[/** @type {keyof typeof STOCK_KINDS} */ (s.k)];
  if (!whole(s.i, 0, kind.most - 1)) return false;
  // a search names the kind of thing searched, and whether it lies in a graveyard; it stands in no building
  if (s.k === 'search')
    return (
      typeof s.sk === 'string' && SEARCH_KIND_RE.test(s.sk) && (s.gy === undefined || s.gy === 1) && s.bt === undefined
    );
  if (s.k === 'treasure')
    return (
      only(s, ['k', 'i', 'bt', 'lt', 'f']) &&
      whole(s.bt, 0, TYPE_MOST) &&
      (s.lt === undefined || whole(s.lt, 0, LOCATION_TYPE_MOST)) &&
      (s.f === undefined || whole(s.f, 0, FACTION_MOST))
    );
  if (s.k === 'camp') return only(s, ['k', 'i', 'b']) && (s.b === undefined || s.b === 1);
  if (s.k === 'rite') return only(s, ['k', 'i', 'n']) && whole(s.n, 0, Number.MAX_SAFE_INTEGER);
  if (!whole(s.bt, 0, TYPE_MOST)) return false;
  return s.ql === undefined && s.r === undefined;
}
/** Whether source `s` is asked wherever the character sits, as a search's is (STOCK_KINDS `wide`). @param {any} s */
export const searchSource = (s) => stockKindOf(s?.k)?.wide === true;
/** The stock's period a roll of `s` stands for at sky minute `minutes`: the breach it names for a kind kept a breach,
 *  its kind's span of minutes, else the sky day.
 *  @param {any} s @param {number} minutes */
export const stockPeriodOf = (s, minutes) =>
  stockKindOf(s?.k)?.breach ? s.n : Math.floor(minutes / (stockKindOf(s?.k)?.period ?? 1440));

/** A page's frame that asks for stock: `{ t: 'roll', q, s: [source, ...], g? }`, `g` the character's gender. @param {any} m */
export const stockFrameOk = (m) =>
  m?.t === 'roll' &&
  Number.isSafeInteger(m.q) &&
  Array.isArray(m.s) &&
  m.s.length > 0 &&
  m.s.length <= STOCK_ASKS_MAX &&
  (m.g === undefined || m.g === 'male' || m.g === 'female') &&
  m.s.every(stockSourceOk) &&
  // a frame asks a building's lists or the lists asked anywhere, never both: the two read different seats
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

/** What a home asks a list to give up for `n` coin taken off it: that many of the gold pieces' stack kind. */
export const stockCoinAskOf = (/** @type {number} */ n, /** @type {string} */ at) => ({
  s: stackKeyOf({ group: 'Currency', templateIndex: GOLD_TEMPLATE }),
  n,
  at,
});

/** The list a page says a piece came off, as it names its sources: `shelf:1`, `house:4`, `search:212`. */
export const STOCK_AT_RE = new RegExp(`^(?:${Object.keys(STOCK_KINDS).join('|')}):(?:0|[1-9][0-9]{0,3})$`);
/** Whether `at` names a list a page could have taken from: a kind, and a place within the kind's most. @param {unknown} at */
export const stockAtOk = (at) => {
  if (typeof at !== 'string' || !STOCK_AT_RE.test(at)) return false;
  const [k, i] = at.split(':');
  return Number(i) < stockKindOf(k).most;
};
/** Whether the list `at` names gives its pieces up alone: no other list is looked in for them. @param {string} at */
export const stockAtAlone = (at) => stockKindOf(at.split(':')[0])?.alone === true;
/** Whether `tn` is a town's map id, as an arrival names the town of a yard's piece. @param {unknown} tn */
export const stockTownOk = (tn) =>
  Number.isSafeInteger(tn) && /** @type {number} */ (tn) >= 0 && /** @type {number} */ (tn) <= 0xffffffff;
/** The yard's index an ask names with its town (`at` `yard:0`, `tn`), or -1: the Stable 0, the Wagon Yard 1. @param {any} a */
export const yardAskOf = (a) =>
  typeof a?.at === 'string' && /^yard:[01]$/.test(a.at) && stockTownOk(a.tn) ? Number(a.at.slice(5)) : -1;
/** Whether the list `at` names is asked wherever the character sits. @param {string} at */
export const stockAtWide = (at) => stockKindOf(at.split(':')[0])?.wide === true;
/** Whether `a` is an ask a list can be searched for; `at` is the list to look in first. @param {any} a */
export const stockAskOk = (a) =>
  record(a) &&
  (a.at === undefined || stockAtOk(a.at)) &&
  (a.tn === undefined || stockTownOk(a.tn)) &&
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

/** The most a skill or an attribute a home names for a counter's haggle reads. */
export const HAGGLE_MOST = 200;
/**
 * The piece `ask` would take out of the list, as a counter prices it: a single piece left, or the whole count of a
 * stack kind as one stack of its first piece. Null where the list has none.
 * @param {StockEntry} e @param {{ p?: string, s?: string, n?: number }} ask
 */
export function stockPieceOf(e, ask) {
  if (typeof ask.p === 'string') {
    const i = e.prints.findIndex((p, at) => p === ask.p && e.left[at] > 0);
    return i < 0 ? null : e.items[i];
  }
  const i = e.kinds.findIndex((k, at) => k === ask.s && e.left[at] > 0);
  return i < 0 || !((ask.n ?? 0) > 0) ? null : { ...e.items[i], stackCount: ask.n };
}

/**
 * Takes `ask` out of the list, or answers false and takes nothing: a single piece that is left, or the whole count
 * of a stack kind over the pieces of it. A piece that never sells out stays as it was.
 * @param {StockEntry} e @param {{ p?: string, s?: string, n?: number }} ask
 */
export function stockTake(e, ask) {
  return stockTaken(e, ask) !== null;
}
/**
 * Takes `ask` out of the list as stockTake does, and answers the records it gave up, each with how many of it
 * (`[record, n]`), or null where it took nothing: the piece or stack the home lays is the list's own, never the page's.
 * @param {StockEntry} e @param {{ p?: string, s?: string, n?: number }} ask @returns {[any, number][] | null}
 */
export function stockTaken(e, ask) {
  if (typeof ask.p === 'string') {
    const i = e.prints.findIndex((p, at) => p === ask.p && e.left[at] > 0);
    if (i < 0) return null;
    if (!e.endless[i]) e.left[i] = 0;
    return [[e.items[i], 1]];
  }
  const at = e.kinds.flatMap((k, i) => (k === ask.s && e.left[i] > 0 ? [i] : []));
  let need = ask.n ?? 0;
  if (!(need > 0) || !at.length) return null;
  const endless = at.find((i) => e.endless[i]);
  if (endless !== undefined) return [[e.items[endless], need]];
  if (at.reduce((n, i) => n + e.left[i], 0) < need) return null;
  /** @type {[any, number][]} */
  const out = [];
  for (const i of at) {
    const took = Math.min(need, e.left[i]);
    e.left[i] -= took;
    need -= took;
    if (took > 0) out.push([e.items[i], took]);
  }
  return out;
}

/**
 * The stock's law past what the stock itself proves, as the relay's `stockLaw` names it: words joined by commas, or
 * `all`. `takes`: coin a page takes off a container names the list it came off, or the home pays it nothing.
 * `sales`: a counter pays what the stock prices a sold piece at. `buys`: a shelf's piece costs what the stock prices
 * it at. `wagers` and `sea`: a game's winnings and a sea sale, which no server holds yet, pay nothing; the stake or
 * the goods paid for come back as the purse's own room. `prizes`: a sea fight's prize and a chart's cache, which no
 * server sees, pay nothing. Unset, none of them holds.
 */
export const STOCK_LAW_WORDS = Object.freeze(['takes', 'sales', 'buys', 'wagers', 'sea', 'prizes']);
/** The claim kinds each word refuses where no list or record proves them. */
export const STOCK_LAW_BARE = Object.freeze({
  takes: ['take'],
  wagers: ['wager'],
  sea: ['sea'],
  prizes: ['prize', 'cache'],
});
/** The words of the law `text` names. @param {unknown} text @returns {Set<string>} */
export function stockLawOf(text) {
  const words = String(text ?? '')
    .split(',')
    .map((w) => w.trim());
  return new Set(words.includes('all') ? STOCK_LAW_WORDS : STOCK_LAW_WORDS.filter((w) => words.includes(w)));
}
