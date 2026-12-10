// The stock of the realm's places (src/net/realm/stockBook.js), kept in memory on the judge's main thread. A list is
// rolled on a judge's thread (stockRolls.js) the first time a home asks for it, and stands until the sky's day ends.
// A shop's shelf and a stranger's cupboard are each character's own copy, as each page once stocked its own: one
// roll of the place at the character's level, and what one character takes leaves every other copy whole. A town's
// yards never sell out and are everyone's. With a folder to keep them in (stockKeep.js), a server that starts again
// stands each list as it was; with none, it stocks every place anew. A list that stands nowhere or fails is logged.
import { TextEncoder } from 'node:util';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { riteStands } from '../../src/net/gate/gateRite.js';
import { gateNumberOk } from '../../src/net/wire.js';
import { counterPriceOf } from '../../src/systems/counterPrice.js';
import { getHolidayId } from '../../src/systems/holidays.js';
import { openStockKeep } from './stockKeep.js';
import { judgeTheft } from './stockTheft.js';
import { shopQuality } from './stockRolls.js';
import { salePrices, haggleOk } from './stockSale.js';
import { stockSourceOk, stockAskOk, stockKey, stockEntry, stockShown, stockTaken, stockFloorOf, stockPieceOf, searchSource, stockPeriodOf, stockKindOf, stockAtAlone, yardAskOf, STOCK_ASKS_MAX, STOCK_ROLL_KIND, STOCK_KINDS } from '../../src/net/realm/stockBook.js';

/** The buildings whose lists are kept, the ones asked longest ago let go first. */
export const STOCK_SEATS_MAX = 4000;
const DAY_MINUTES = 1440;

/** The counter terms of the first shelf among lists `found`, for the page to price its trade window by. @param {any[]} found */
const termsOf = (found) => {
  const t = found.find((e) => Array.isArray(e?.terms))?.terms;
  return t ? { qy: t[0], pa: t[1] } : {};
};
/**
 * What a shelf's counter asks the character whose haggle `hg` names (`[mercantile, personality]`) for take `t`, at
 * the list's terms at sky minute `minutes`: 0 where either is missing or the list has no such piece left.
 * @param {any} e @param {any} t @param {unknown} hg @param {number} minutes
 */
function shelfPriceOf(e, t, hg, minutes) {
  if (!haggleOk(hg) || !Array.isArray(e.terms)) return 0;
  const it = stockPieceOf(e, t);
  if (!it) return 0;
  const [mercantile, personality] = /** @type {number[]} */ (hg);
  return counterPriceOf('Buy', it, { quality: e.terms[0], priceAdjustment: e.terms[1], mercantile, personality, ...holidayAt(e.terms, minutes) });
}
/** The roll's region and hall guild, kept beside its quality and index: `[rg, gf]`, each null where it named none. @param {any} b */
const holidayTerms = (b) => (Number.isSafeInteger(b.rg) ? [b.rg, Number.isSafeInteger(b.gf) ? b.gf : null] : []);
/**
 * What a purchase off a list with `terms` reads beside them at sky minute `minutes`, as the trade window reads it: the
 * holiday its region keeps that day (holidays.js getHolidayId) and the guild whose hall sells it.
 * @param {any[]} terms @param {number} minutes
 */
export function holidayAt(terms, minutes) {
  if (!Number.isSafeInteger(terms[2])) return {};
  return { holidayId: getHolidayId(Math.floor(minutes), terms[2]), guildFactionId: terms[3] ?? null };
}
/** A building's seat, or a town's, as the relay keys it (server/src/homeSeats.js). A search is asked at any place
 *  the character sits: a dungeon and a cell of the road too. */
const SEAT_RE = /^(interior|town):[\w.:~-]{1,160}$/;
const WIDE_SEAT_RE = /^(interior|town|dungeon|world):[\w.:,~-]{1,160}$/;
/** The most lists one seat keeps: past it the oldest go, as a seat's own do past STOCK_SEATS_MAX. A character's copy
 *  is only its counts beside the roll it copies, so a crowded shop's every shelf for every character fits. */
export const STOCK_LISTS_MAX = 16384;
/** The most towns' yards one ask rolls. */
export const YARD_TOWNS_MAX = 4;
/** The days a named town's yard is rolled for, against today: its page mints the yard as its counter opens. */
export const YARD_DAYS = Object.freeze([0, -1, 1]);
/** A town's two yards, rolled when a piece of theirs is first asked for: the page never asks to see them. */
const YARDS = Object.freeze([Object.freeze({ k: 'yard', i: 0, bt: 0 }), Object.freeze({ k: 'yard', i: 1, bt: 0 })]);
const SHAPE = Object.freeze({ status: 400, body: Object.freeze({ ok: false, why: 'shape' }) });
const encoder = new TextEncoder();
/** Where the lists of a kind that is one a period for each character are kept, whatever seat asked them (`lone`). */
export const LONE_SEAT = 'lone:';
/** How long after a breach's circle is gone its chest may still be asked for: the page's clock is not this one's. */
export const RITE_ASK_SLACK_MS = 60_000;
/**
 * Whether a rite's chest may be asked for breach `n` at `nowMs`. The page names the breach, so only a breach on a
 * lane that stands, whose circle stands now or went within RITE_ASK_SLACK_MS, is answered: none past or to come.
 * @param {number} n the breach's gate number @param {number} nowMs the clock, in milliseconds
 */
export const riteChestAskable = (n, nowMs) =>
  gateNumberOk(n) && (riteStands(n, nowMs) || riteStands(n, nowMs - RITE_ASK_SLACK_MS));
/** Whether `s` is a list each character has a copy of: neither one character's own roll nor the town's yards. @param {any} s */
export const copiedSource = (s) => {
  const kind = /** @type {any} */ (STOCK_KINDS)[s?.k];
  return !!kind && !kind.own && !kind.town;
};

/**
 * The stock over `run`, which answers a roll's body on a judge's thread (actPool.js run). `ask(m)` answers one
 * request of a home: `{ seat, lv, g, asks }` the lists it asks to see, `{ seat, take, gold }` the pieces it asks
 * the building's lists to give up and the gold its character holds to pay for them, or `{ seat, sell, hg }` the
 * pieces its character sold at the building's counter, to be priced.
 * With `keepDir` every list is kept on disk there and read back at the start (stockKeep.js).
 * @param {{ run: (bytes: Uint8Array) => Promise<any>, clock?: () => number, seatsMax?: number, keepDir?: string | null, log?: (line: string) => void }} deps
 */
export function createStock({ run, clock = Date.now, seatsMax = STOCK_SEATS_MAX, keepDir = null, log = console.log }) {
  /** seat -> its lists by name, each `{ day, entry }` once rolled and `{ day, rolling }` until then. @type {Map<string, Map<string, any>>} */
  const seats = new Map();
  const dayNow = () => Math.floor(skyClassicMinutes(clock()) / DAY_MINUTES);
  // the lists the last run kept stand again, each in its seat
  const keep = keepDir ? openStockKeep(keepDir, { day: dayNow, log }) : null;
  for (const [seat, lists] of keep?.lists ?? []) seats.set(seat, lists);
  for (const l of seats.get(LONE_SEAT)?.values() ?? []) l.seat = LONE_SEAT;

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

  /** The roll `key` names, kept at `at` with `kept`'s marks: rolled if nobody asked for it yet; null when it failed. */
  const rolledAt = (/** @type {string} */ at, /** @type {string} */ key, /** @type {any} */ m, /** @type {any} */ s, /** @type {number} */ day, /** @type {Map<string, any>} */ lists, /** @type {any} */ kept) => {
    const had = lists.get(at);
    if (had) return had.entry ?? had.rolling;
    const said = `stock: ${s.k}:${s.i} at ${m.seat} for ${typeof m.id === 'string' ? m.id : '-'}`;
    const rolling = run(encoder.encode(JSON.stringify({ k: STOCK_ROLL_KIND, key, seat: m.seat, day, s, lv: m.lv, g: m.g }))).then(
      (a) => {
        const entry = a?.body?.ok === true && Array.isArray(a.body.items) ? stockEntry(a.body.items, (_, i) => a.body.endless?.[i] === true, (_, i) => a.body.floors?.[i] ?? 0) : null;
        // a list that stands nowhere is kept empty all day, and a failed one shows the page nothing: both are said
        if (entry && typeof a.body.no === 'string') log(`${said}: nowhere, ${a.body.no} (page type ${s.bt ?? '-'}, files ${a.body.ft ?? '-'})`);
        if (!entry) log(`${said}: not rolled, ${a?.body?.why ?? '?'}${a?.note ? ` (${a.note})` : ''}`);
        // what the search came to rides the list, for the page to act it out
        if (entry && typeof a.body.o === 'string') /** @type {any} */ (entry).o = a.body.o;
        // a shelf's counter terms ride it too: its pieces are priced at them (counterPrice.js)
        if (entry && Number.isSafeInteger(a.body.qy) && Number.isSafeInteger(a.body.pa)) /** @type {any} */ (entry).terms = [a.body.qy, a.body.pa, ...holidayTerms(a.body)];
        if (entry) lists.set(at, { day, entry, ...kept });
        if (entry) keep?.put(kept.seat ?? m.seat, at, lists.get(at));
        else lists.delete(at);
        return entry;
      },
      (e) => {
        log(`${said}: not rolled, ${String(e?.message ?? e).slice(0, 200)}`);
        lists.delete(at);
        return null;
      },
    );
    lists.set(at, { day, rolling, ...kept });
    return rolling;
  };

  /** The list `s` names at `seat` today, rolled if nobody asked for it yet; null when the roll failed. `off` names
   *  the same list a period earlier or later, with `day` its own day. */
  const listOf = async (/** @type {any} */ m, /** @type {any} */ s, /** @type {number} */ day, /** @type {Map<string, any>} */ lists, off = 0) => {
    const id = typeof m.id === 'string' ? m.id : '';
    // a rite's chest is its breach's, and is rolled only while that breach's circle stands
    if (stockKindOf(s.k)?.breach && !riteChestAskable(s.n, clock())) return null;
    // a search's find is named by the period it stands for, as a shelf's is by its day; a lone kind by no seat
    const seat = stockKindOf(s.k)?.lone ? LONE_SEAT : m.seat;
    const key = stockKey(seat, stockPeriodOf(s, skyClassicMinutes(clock())) + off, s, id);
    const paid = s.k !== 'house' && !(/** @type {any} */ (STOCK_KINDS)[s.k]?.free);
    // a list that is one character's own is nobody else's to take from
    if (seat === LONE_SEAT) return rolledAt(key, key, m, s, day, listsOf(LONE_SEAT, day), { owner: id, paid, seat });
    if (!copiedSource(s)) return rolledAt(key, key, m, s, day, lists, { owner: /** @type {any} */ (STOCK_KINDS)[s.k]?.own ? id : null, paid });
    const own = `${key}|@${id}`;
    const had = lists.get(own);
    if (had) return had.entry;
    // the place's roll on its own dice, at this character's level and gender: alike for each character alike
    const lv = Number.isSafeInteger(m.lv) && m.lv >= 1 ? m.lv : 1;
    const g = m.g === 'female' ? 'female' : 'male';
    const entry = await rolledAt(`${key}|${lv}|${g}`, key, { ...m, lv, g }, s, day, lists, { owner: null, shared: true, paid });
    if (!entry) return null;
    const twice = lists.get(own);
    if (twice) return twice.entry;
    // the character's copy: the roll's pieces, and its own counts of what is left of them
    const copy = { ...entry, left: [...entry.left] };
    lists.set(own, { day, entry: copy, owner: id, paid });
    // kept as its counts beside the roll it copies
    keep?.put(m.seat, own, Object.assign(lists.get(own), { ref: `${key}|${lv}|${g}` }));
    return copy;
  };

  return {
    /** @param {any} m */
    async ask(m) {
      // a search is asked at any seat, and so is a take the home says may be a search's find (`wide`)
      const wide = Array.isArray(m?.asks) ? m.asks.some(searchSource) : m?.wide === true;
      if (typeof m?.seat !== 'string' || !(wide ? WIDE_SEAT_RE : SEAT_RE).test(m.seat)) return SHAPE;
      const day = dayNow();
      const lists = listsOf(m.seat, day);
      // a theft the home asks judged, on the character's own copies and the shop's quality today (stockTheft.js)
      if (m.theft !== undefined) return judgeTheft(m, lists, { quality: shopQuality(m.seat, day), put: (l, key) => keep?.put(m.seat, key, l) });
      // what the building's counter pays for the pieces a character sold there (stockSale.js)
      if (m.sell !== undefined) {
        const sp = salePrices(m, lists);
        return sp ? { status: 200, body: { ok: true, sp } } : SHAPE;
      }
      if (Array.isArray(m.take)) {
        if (!m.take.length || m.take.length > STOCK_ASKS_MAX || !m.take.every(stockAskOk)) return SHAPE;
        // the newest lists first: a piece bought as the day turned is still yesterday's
        if (m.seat.startsWith('town:')) await Promise.all(YARDS.map((s) => listOf(m, s, day, lists)));
        // a yard's piece named with its town: that town's yard is rolled for it, wherever its buyer sits. A town's
        // streets are cells of the open country, so a buyer at a yard sits in no town's room
        const yards = new Map(m.take.flatMap((/** @type {any} */ t) => (yardAskOf(t) >= 0 ? [[`${t.tn}|${yardAskOf(t)}`, t]] : [])));
        // and for the day on either side: its page mints the yard as its counter opens, and the day may turn
        // before the purchase is told
        const yardDays = [...yards.values()].slice(0, YARD_TOWNS_MAX).flatMap((t) => YARD_DAYS.map((off) => /** @type {[any, number]} */ ([t, off])));
        await Promise.all(yardDays.map(([t, off]) => listOf({ ...m, seat: `town:m${t.tn}` }, YARDS[yardAskOf(t)], day + off, lists, off)));
        // a roll a character copies is taken from by nobody: each takes from its own copy
        const id = typeof m.id === 'string' ? m.id : '';
        const mine = (/** @type {any} */ l) => l.entry && !l.shared && (l.owner == null || l.owner === id);
        // a lone kind's list is the character's wherever it takes from it
        const lone = m.take.some((/** @type {any} */ t) => typeof t.at === 'string' && stockKindOf(t.at.split(':')[0])?.lone) ? [...listsOf(LONE_SEAT, day).entries()] : [];
        const rolled = [...lists.entries(), ...lone].filter(([, l]) => mine(l)).sort((a, b) => b[1].day - a[1].day);
        const keyOf = new Map(rolled.map(([k, l]) => [l, k]));
        // the list the page says the piece came off is looked in first: two shelves of one shop hold pieces alike
        const named = (/** @type {any} */ t) =>
          typeof t.at === 'string' ? `${t.at.replace(':', `|${stockKindOf(t.at.split(':')[0])?.lone ? LONE_SEAT : m.seat}|`)}|` : null;
        // a shelf's piece is paid for: the most of its floor and what the page paid, out of the gold the home holds
        let gold = Number.isSafeInteger(m.gold) && m.gold >= 0 ? m.gold : Infinity;
        /** @type {number[]} */
        const cost = [];
        /** @type {([any, number][] | null)[]} the records each take gave up, for the home to lay as the list's own */
        const ps = [];
        const got = m.take.map((/** @type {any} */ t) => {
          const first = named(t);
          // a search's find is the searched thing's alone, as a treasure pile's and a camp's are: no other list gives it up
          const rest = first && stockAtAlone(t.at) ? [] : rolled.filter(([k]) => !first || !k.startsWith(first));
          const order = first ? [...rolled.filter(([k]) => k.startsWith(first)), ...rest] : rolled;
          for (const [, l] of order) {
            const floor = stockFloorOf(l.entry, t);
            if (floor < 0) continue;
            // a cupboard's piece is taken for nothing; a counter's costs its floor at least, and what the page paid past it
            // or, where the home names the character's haggle, what the counter asks this character
            const due = l.paid ? Math.max(floor, t.pay ?? 0, shelfPriceOf(l.entry, t, m.hg, skyClassicMinutes(clock()))) : 0;
            cost.push(due);
            // short of gold: nothing is taken, and the cost says why
            const taken = due > gold ? null : stockTaken(l.entry, t);
            ps.push(taken);
            if (!taken) return false;
            gold -= due;
            // what the list gave up is kept, so a restart does not give it again
            keep?.put(l.seat ?? m.seat, keyOf.get(l), l);
            return true;
          }
          cost.push(0);
          ps.push(null);
          return false;
        });
        return { status: 200, body: { ok: true, got, cost, ps } };
      }
      if (!Array.isArray(m.asks) || !m.asks.length || m.asks.length > STOCK_ASKS_MAX || !m.asks.every(stockSourceOk)) return SHAPE;
      const found = await Promise.all(m.asks.map((/** @type {any} */ s) => listOf(m, s, day, lists)));
      const outs = m.asks.some(searchSource) ? { outs: found.map((e) => /** @type {any} */ (e)?.o ?? null) } : {};
      return { status: 200, body: { ok: true, day, lists: found.map((e) => (e ? stockShown(e) : null)), ...outs, ...termsOf(found) } };
    },
    /** How many buildings and lists are kept, for the log. */
    size: () => ({ seats: seats.size, lists: [...seats.values()].reduce((n, l) => n + l.size, 0) }),
    /** What waits to be kept, written as the server stops. */
    close: () => keep?.close(),
  };
}
