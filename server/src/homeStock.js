// @ts-check
// The home's way to the places' stock on the game server (src/net/realm/stockBook.js, game-server/src/stock.js): the
// lists of the building its character stands in, and the pieces of them that arrived in its pack. It goes by the
// judge's door and key (homeActs.js), and carries no save. A roll the stock did not answer is logged with why.
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { STOCK_PATH, STOCK_WAIT_MS, stockAtOk, stockAtWide, stockAskOf, yardAskOf } from '../../src/net/realm/stockBook.js';
import { stacks, stackKeyOf, countOf, printOf, PIECE_UID_RE } from '../../src/net/realm/pieceBook.js';
import { judgeOn } from './homeActs.js';

/**
 * The stock's answer to `body`, or why there is none: `no judge` where the realm names no game server, `timeout`,
 * `unreachable`, `unreadable`, or `refused <why>` with the stock's own word.
 * @param {any} env @param {Record<string, unknown>} body
 * @returns {Promise<{ answer: any, why: string | null }>}
 */
export async function askStockWhy(env, body) {
  if (!judgeOn(env)) return { answer: null, why: 'no judge' };
  const init = {
    method: 'POST',
    headers: { 'content-type': 'application/json', [JUDGE_KEY_HEADER]: String(env.GS_JUDGE_KEY) },
    body: JSON.stringify(body),
    signal: AbortSignal.timeout(STOCK_WAIT_MS),
  };
  try {
    const service = env.JUDGE;
    const response =
      typeof service?.fetch === 'function'
        ? await service.fetch(new Request(`https://judge${STOCK_PATH}`, init))
        : await fetch(`${env.GS_JUDGE_URL}${STOCK_PATH}`, init);
    const out = await response.json().catch(() => null);
    if (!out || typeof out !== 'object') return { answer: null, why: 'unreadable' };
    return out.ok === true ? { answer: out, why: null } : { answer: null, why: `refused ${String(out.why ?? '?').slice(0, 40)}` };
  } catch (e) {
    return { answer: null, why: e?.name === 'TimeoutError' ? 'timeout' : 'unreachable' };
  }
}

/**
 * The stock's answer to `body`, or null when it cannot be reached or did not answer well.
 * @param {any} env @param {Record<string, unknown>} body
 */
export const askStock = async (env, body) => (await askStockWhy(env, body)).answer;

/** The least time between two lines a home logs of the rolls the stock did not answer: a page asks again twice a
 *  second while it waits, and one line a minute is enough to show the fault. */
export const STOCK_UNANSWERED_LOG_MS = 60_000;

/**
 * A home's tally of the rolls the stock did not answer. `noted(now)` counts one and answers how many to log now:
 * every one since the last line, once STOCK_UNANSWERED_LOG_MS has passed since it, else 0.
 * @param {number} [spacingMs]
 */
export function unansweredTally(spacingMs = STOCK_UNANSWERED_LOG_MS) {
  let lastLoggedAt = -Infinity;
  let unlogged = 0;
  return {
    /** @param {number} now */
    noted(now) {
      unlogged += 1;
      if (now - lastLoggedAt < spacingMs) return 0;
      const count = unlogged;
      lastLoggedAt = now;
      unlogged = 0;
      return count;
    },
  };
}

/**
 * The arrivals of a pack frame that only a place's stock can explain, as asks of it: a single piece the home never
 * held, and the part of a stack past the home's count. Answers each with its arrival's id.
 * @param {any[]} arrivals @param {{ by: Map<string, any>, counts: Map<string, number> }} held @param {any} book
 * @param {ReadonlyMap<string, any>} arrived
 * @returns {{ i: string, ask: { p?: string, s?: string, n?: number, at?: string, pay?: number } }[]}
 */
export function stockAsksOf(arrivals, held, book, arrived) {
  const out = [];
  // what the page says it paid a counter for the arrival
  const paid = (/** @type {any} */ a) => (Number.isSafeInteger(a.pay) && a.pay > 0 ? { pay: a.pay } : {});
  // the list the page says the arrival came off, for the stock to look in first
  // and the town of a yard's piece, which the stock rolls the yard of (stockBook.js yardAskOf)
  const named = (/** @type {any} */ a) => (stockAtOk(a.at) ? { at: a.at, ...(yardAskOf(a) >= 0 ? { tn: a.tn } : {}) } : {});
  /** @type {Map<string, number>} what earlier arrivals of this frame already ask of each stack kind */
  const asked = new Map();
  for (const a of arrivals) {
    if (a.k === 'pile') continue;
    if (stacks(a.it)) {
      const k = stackKeyOf(a.it);
      const most = (held.counts.get(k) ?? 0) - (book?.on?.[k] ?? 0) + (book?.sk?.[k] ?? 0) + (book?.os?.[k] ?? 0);
      const need = (a.n ?? countOf(a.it)) - most - (asked.get(k) ?? 0);
      if (need <= 0) continue;
      asked.set(k, (asked.get(k) ?? 0) + need);
      out.push({ i: a.i, ask: { ...stockAskOf(a.it, need), ...named(a), ...paid(a) } });
      continue;
    }
    const uid = typeof a.it?.uid === 'string' && PIECE_UID_RE.test(a.it.uid) ? a.it.uid : null;
    const known = (/** @type {[string, ...unknown[]][] | undefined} */ list) => (list ?? []).some(([u]) => u === uid);
    // a piece given away since the last save is no longer the home's, though the save still holds it
    const given = !!uid && (book?.gv ?? []).includes(uid);
    if (uid && !given && (held.by.has(uid) || arrived.has(uid) || known(book?.ar) || known(book?.aw) || known(book?.of))) continue;
    out.push({ i: a.i, ask: { ...stockAskOf(a.it), ...named(a), ...paid(a) } });
  }
  return out;
}

/**
 * The asks of a frame by the seat each is asked at: what came off a list asked anywhere (a search's find, a camp's
 * pile, a rite's chest) at `wide`, the newest place the character sits, and the rest at `seat`, its building or
 * town. Where it sits in neither, the rest are asked at `wide` too: a find's piece whose list the page lost. Each
 * group says whether it is asked widely. A group with no seat is left out: nothing there can give its pieces up.
 * @template {{ ask: { at?: string } }} W @param {W[]} asks @param {string | null} seat @param {string | null} wide
 * @returns {[W[], string, boolean][]}
 */
export function stockSeatsOf(asks, seat, wide) {
  const searched = (/** @type {W} */ w) => typeof w.ask.at === 'string' && stockAtWide(w.ask.at);
  /** @type {[W[], string | null, boolean][]} */
  const groups = [
    [asks.filter((w) => !searched(w)), seat ?? wide, !seat],
    [asks.filter(searched), wide, true],
  ];
  return /** @type {[W[], string, boolean][]} */ (groups.filter(([group, at]) => group.length > 0 && !!at));
}

/**
 * A piece an offer says was sold to a counter (`sold`), as the home lets it go: what to give up (giveVerdict) and
 * the record its worth is read from. A single piece is the home's own copy, never the page's. A stack is the kind the
 * page describes (`it`), which must be the kind its key names and lawful; its worth is its kind's, at no price the
 * page names. A sold piece goes nowhere: no shelf holds it after. Null when it is neither.
 * @param {any} o @param {{ by: Map<string, any> }} held @param {(it: any) => boolean} lawful
 */
export function soldPiece(o, held, lawful) {
  if (typeof o.uid === 'string') {
    const mine = held.by.get(o.uid);
    return mine ? { give: { uid: o.uid, print: printOf(mine) }, worthOf: mine } : null;
  }
  const it = o.it;
  if (!it || typeof it !== 'object' || Array.isArray(it) || !stacks(it) || stackKeyOf(it) !== o.key || !lawful(it)) return null;
  const kind = { ...it, stackCount: o.n };
  delete kind.value;
  return { give: { key: o.key, n: o.n }, worthOf: kind };
}
