// The stock of the realm's places (src/net/realm/stockBook.js), kept in memory on the judge's main thread. A list is
// rolled once, on a judge's thread (stockRolls.js), the first time a home asks for it, and it is the same list for
// every character until the sky's day ends. A piece leaves a list once, whoever takes it. Nothing is written: a
// server that starts again stocks every place anew, as a new day does.
import { TextEncoder } from 'node:util';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { stockSourceOk, stockAskOk, stockKey, stockEntry, stockShown, stockTake, stockFloorOf, searchSource, STOCK_ASKS_MAX, STOCK_ROLL_KIND, STOCK_KINDS, SEARCH_PERIOD_MINUTES } from '../../src/net/realm/stockBook.js';

/** The buildings whose lists are kept, the ones asked longest ago let go first. */
export const STOCK_SEATS_MAX = 4000;
const DAY_MINUTES = 1440;
/** A building's seat, or a town's, as the relay keys it (server/src/homeSeats.js). A search is asked at any place
 *  the character sits: a dungeon and a cell of the road too. */
const SEAT_RE = /^(interior|town):[\w.:~-]{1,160}$/;
const WIDE_SEAT_RE = /^(interior|town|dungeon|world):[\w.:,~-]{1,160}$/;
/** The most lists one seat keeps: past it the oldest go, as a seat's own do past STOCK_SEATS_MAX. */
export const STOCK_LISTS_MAX = 4096;
/** A town's two yards, rolled when a piece of theirs is first asked for: the page never asks to see them. */
const YARDS = Object.freeze([Object.freeze({ k: 'yard', i: 0, bt: 0 }), Object.freeze({ k: 'yard', i: 1, bt: 0 })]);
const SHAPE = Object.freeze({ status: 400, body: Object.freeze({ ok: false, why: 'shape' }) });
const encoder = new TextEncoder();

/**
 * The stock over `run`, which answers a roll's body on a judge's thread (actPool.js run). `ask(m)` answers one
 * request of a home: `{ seat, lv, g, asks }` the lists it asks to see, or `{ seat, take, gold }` the pieces it asks
 * the building's lists to give up and the gold its character holds to pay for them.
 * @param {{ run: (bytes: Uint8Array) => Promise<any>, clock?: () => number, seatsMax?: number }} deps
 */
export function createStock({ run, clock = Date.now, seatsMax = STOCK_SEATS_MAX }) {
  /** seat -> its lists by name, each `{ day, entry }` once rolled and `{ day, rolling }` until then. @type {Map<string, Map<string, any>>} */
  const seats = new Map();
  const dayNow = () => Math.floor(skyClassicMinutes(clock()) / DAY_MINUTES);
  const periodNow = () => Math.floor(skyClassicMinutes(clock()) / SEARCH_PERIOD_MINUTES);

  /** The seat's lists, yesterday's and today's, the seat marked as the newest asked. */
  const listsOf = (/** @type {string} */ seat, /** @type {number} */ day) => {
    const lists = seats.get(seat) ?? new Map();
    seats.delete(seat);
    for (const [key, list] of lists) if (list.day < day - 1) lists.delete(key);
    while (lists.size > STOCK_LISTS_MAX) lists.delete(/** @type {string} */ (lists.keys().next().value));
    seats.set(seat, lists);
    while (seats.size > seatsMax) seats.delete(/** @type {string} */ (seats.keys().next().value));
    return lists;
  };

  /** The list `s` names at `seat` today, rolled if nobody asked for it yet; null when the roll failed. */
  const listOf = async (/** @type {any} */ m, /** @type {any} */ s, /** @type {number} */ day, /** @type {Map<string, any>} */ lists) => {
    const id = typeof m.id === 'string' ? m.id : '';
    // a search's find is named by the period it stands for, as a shelf's is by its day
    const key = stockKey(m.seat, searchSource(s) ? periodNow() : day, s, id);
    // a list that is one character's own is nobody else's to take from
    const owner = /** @type {any} */ (STOCK_KINDS)[s.k]?.own ? id : null;
    const had = lists.get(key);
    if (had) return had.entry ?? had.rolling;
    const rolling = run(encoder.encode(JSON.stringify({ k: STOCK_ROLL_KIND, key, seat: m.seat, day, s, lv: m.lv, g: m.g }))).then(
      (a) => {
        const entry = a?.body?.ok === true && Array.isArray(a.body.items) ? stockEntry(a.body.items, (_, i) => a.body.endless?.[i] === true, (_, i) => a.body.floors?.[i] ?? 0) : null;
        // what the search came to rides the list, for the page to act it out
        if (entry && typeof a.body.o === 'string') /** @type {any} */ (entry).o = a.body.o;
        if (entry) lists.set(key, { day, entry, owner, paid: s.k !== 'house' && !(/** @type {any} */ (STOCK_KINDS)[s.k]?.free) });
        else lists.delete(key);
        return entry;
      },
      () => {
        lists.delete(key);
        return null;
      },
    );
    lists.set(key, { day, rolling, owner });
    return rolling;
  };

  return {
    /** @param {any} m */
    async ask(m) {
      const wide = Array.isArray(m?.asks) ? m.asks.some(searchSource) : Array.isArray(m?.take) && m.take.some((/** @type {any} */ t) => typeof t?.at === 'string' && t.at.startsWith('search:'));
      if (typeof m?.seat !== 'string' || !(wide ? WIDE_SEAT_RE : SEAT_RE).test(m.seat)) return SHAPE;
      const day = dayNow();
      const lists = listsOf(m.seat, day);
      if (Array.isArray(m.take)) {
        if (!m.take.length || m.take.length > STOCK_ASKS_MAX || !m.take.every(stockAskOk)) return SHAPE;
        // the newest lists first: a piece bought as the day turned is still yesterday's
        if (m.seat.startsWith('town:')) await Promise.all(YARDS.map((s) => listOf(m, s, day, lists)));
        const mine = (/** @type {any} */ l) => l.entry && (l.owner == null || l.owner === m.id);
        const rolled = [...lists.entries()].filter(([, l]) => mine(l)).sort((a, b) => b[1].day - a[1].day);
        // the list the page says the piece came off is looked in first: two shelves of one shop hold pieces alike
        const named = (/** @type {any} */ t) => (typeof t.at === 'string' ? `${t.at.replace(':', `|${m.seat}|`)}|` : null);
        // a shelf's piece is paid for: the most of its floor and what the page paid, out of the gold the home holds
        let gold = Number.isSafeInteger(m.gold) && m.gold >= 0 ? m.gold : Infinity;
        /** @type {number[]} */
        const cost = [];
        const got = m.take.map((/** @type {any} */ t) => {
          const first = named(t);
          // a search's find is the searched thing's alone: no other list gives its piece up
          const rest = first && t.at.startsWith('search:') ? [] : rolled.filter(([k]) => !first || !k.startsWith(first));
          const order = first ? [...rolled.filter(([k]) => k.startsWith(first)), ...rest] : rolled;
          for (const [, l] of order) {
            const floor = stockFloorOf(l.entry, t);
            if (floor < 0) continue;
            // a cupboard's piece is taken for nothing; a counter's costs its floor at least, and what the page paid past it
            const due = l.paid ? Math.max(floor, t.pay ?? 0) : 0;
            cost.push(due);
            // short of gold: nothing is taken, and the cost says why
            if (due > gold || !stockTake(l.entry, t)) return false;
            gold -= due;
            return true;
          }
          cost.push(0);
          return false;
        });
        return { status: 200, body: { ok: true, got, cost } };
      }
      if (!Array.isArray(m.asks) || !m.asks.length || m.asks.length > STOCK_ASKS_MAX || !m.asks.every(stockSourceOk)) return SHAPE;
      const found = await Promise.all(m.asks.map((/** @type {any} */ s) => listOf(m, s, day, lists)));
      const outs = m.asks.some(searchSource) ? { outs: found.map((e) => /** @type {any} */ (e)?.o ?? null) } : {};
      return { status: 200, body: { ok: true, day, lists: found.map((e) => (e ? stockShown(e) : null)), ...outs } };
    },
    /** How many buildings and lists are kept, for the log. */
    size: () => ({ seats: seats.size, lists: [...seats.values()].reduce((n, l) => n + l.size, 0) }),
  };
}
