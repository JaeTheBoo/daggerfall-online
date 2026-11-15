// @ts-check
// Coin taken off one of the server's lists (a search's find, a treasure pile, a camp's pile, a rite's chest): the page
// claims it by the list it came off (src/systems/stockOrigin.js), and the home asks the stock to give that many coins
// up there, as it asks for a piece (homeStock.js). What the stock gives is paid, once a claim. Where the home only
// watches, every such claim is paid whole and a refusal is counted. Under the stock's law (stockBook.js
// STOCK_LAW_BARE), coin no list or record proves pays nothing and gives the purse no room.
import { askStock, stockSeatsOf } from './homeStock.js';
import { seatFor } from './homeSeats.js';
import { askLeftRooms, leftSeatsOf } from './homeLeftRooms.js';
import { stockCoinAskOf, stockAtOk, STOCK_LAW_BARE } from '../../src/net/realm/stockBook.js';
import { claimKept, flagsWith } from '../../src/net/realm/claimBook.js';
import { STOCK_COIN_KIND } from '../../src/systems/stockOrigin.js';

/**
 * The claims of gain frame `m` that only the stock answers, taken out of it: coin off a list of the server's, and,
 * where the rules are held, each kind the law's words refuse bare. Answers both, for stockCoinsPaid.
 * @param {any} m @param {string} mode @param {Set<string>} law
 */
export function stockCoinClaims(m, mode, law) {
  const kinds = new Set([...law].flatMap((w) => (Object.hasOwn(STOCK_LAW_BARE, w) ? [/** @type {any} */ (STOCK_LAW_BARE)[w]] : [])));
  const bare = (/** @type {any} */ c) => kinds.has(c.k);
  const coins = m.cs.filter((/** @type {any} */ c) => c.k === STOCK_COIN_KIND);
  const takes = mode === 'on' ? m.cs.filter(bare) : [];
  if (coins.length || takes.length) m.cs = m.cs.filter((/** @type {any} */ c) => c.k !== STOCK_COIN_KIND && !(mode === 'on' && bare(c)));
  // where the home only watches, the bare claims are paid as before and counted
  const watched = mode === 'log' ? m.cs.filter(bare).length : 0;
  return { coins, takes, watched };
}

/**
 * The claims stockCoinClaims took out, answered on worked claims `w` (claimBook.js claimsWorked) in place: each coin
 * claim the stock gives up is paid, and a claim asked again says what it paid. A bare claim the law refuses pays
 * nothing; where the home only watches, the law counts each bare claim and pays it as before.
 * A coin taken just before the door is asked of the building left, as a piece is (homeLeftRooms.js).
 * @param {any} home the character's home @param {any} h the held character @param {any} w
 * @param {ReturnType<typeof stockCoinClaims>} claims @param {string} mode
 */
export async function stockCoinsPaid(home, h, w, { coins, takes, watched }, mode) {
  const env = home.env;
  const log = mode === 'log';
  const rooms = h.owned?.rooms ?? [];
  for (const c of takes) {
    w.rs.push({ i: c.i, c: 0, why: 'proof' });
    w.flags = flagsWith(w.flags, 'no-proof');
  }
  if (watched > 0) w.flags = flagsWith(w.flags, 'log-no-proof');
  for (const c of coins) {
    const before = (w.held.cb?.ri ?? []).find((/** @type {any} */ e) => e[0] === c.i);
    if (before) {
      w.rs.push({ i: c.i, c: 0, again: true, was: before[1] });
      continue;
    }
    const asks = stockAtOk(c.key) ? [{ ask: stockCoinAskOf(c.c, c.key) }] : [];
    const [group] = stockSeatsOf(asks, seatFor(rooms, 'town'), seatFor(rooms, 'any'));
    const answer = group ? await askStock(env, { id: h.id, seat: group[1], take: group[0].map((x) => x.ask), ...(group[2] ? { wide: true } : {}) }) : null;
    const want = { ask: asks[0]?.ask, got: Array.isArray(answer?.got) ? answer.got[0] === true : null, cost: 0 };
    if (want.ask) await askLeftRooms([want], leftSeatsOf(home.leftRooms, group?.[1] ?? null, Date.now()), (at, take) => askStock(env, { id: h.id, seat: at, take }), 0);
    const got = want.got;
    // the stock did not answer: the page asks again, as it does for a pile's gold not let go yet
    if (got === null && group && !log) {
      w.rs.push({ i: c.i, c: 0, why: 'wait' });
      continue;
    }
    const paid = got === true || log;
    if (paid) {
      w.c += c.c;
      w.held = { ...w.held, cb: claimKept(w.held.cb ?? null, c.i, c.c) };
    }
    if (got !== true) w.flags = flagsWith(w.flags, log ? 'log-stock-coin' : 'stock-coin');
    w.rs.push({ i: c.i, c: paid ? c.c : 0, ...(got === true ? {} : { why: 'stock' }) });
  }
}
