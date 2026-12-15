// @ts-check
// What arrives in a pack goes into the save the home holds at once (server/src/characterHome.js `_pack`). The record the
// game server reads is this save, so a bow bought, a blade looted or a quest's reward is the seat's on its next read,
// never only at the page's next checkpoint. A single piece goes in under the id the home gave it, as the home holds it.
// A stack goes in up to the room the home gave its kind, and that room is given back. So the checkpoint that carries
// the piece finds it held already, and counts it once. A piece put in is worn by nothing: what the page wears is its
// own word until a checkpoint carries it.
import { stacks, isJoinableStack, stackKeyOf, countOf, printOf, piecesOf, isPurse, pieceBookOf, PIECE_UID_RE } from '../../src/net/realm/pieceBook.js';
import { servedPiece, markedCopy, markOf, leastPiece } from './homeServedArrivals.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** A piece as the save takes it: worn in no slot. @param {any} it */
const unworn = (it) => {
  const out = { ...it };
  delete out.equipSlot;
  return out;
};
/** Stack records `recs` laid in `items`, in place: each joins an unworn row of its kind and print, or stands as its
 *  own. @param {any[]} items @param {{ it: any, n: number }[]} recs */
function rowsLaid(items, recs) {
  for (const { it: rec, n: m } of recs) {
    const row = { ...unworn(rec), stackCount: m };
    const k = stackKeyOf(row);
    const same = items.find((/** @type {any} */ x) => record(x) && isJoinableStack(x) && stackKeyOf(x) === k && printOf(x) === printOf(row) && !!x.questItem === !!row.questItem);
    if (same) same.stackCount = countOf(same) + m;
    else items.push(row);
  }
}

/**
 * The save `text` with grant records `recs` laid by the home where none waits for a pack: a record its bound let go
 * goes in at once, in the room its grant gave, and that room is given back. Null when nothing went in.
 * @param {string} text @param {any} book @param {{ it: any, n: number }[]} recs @returns {{ save: string, book: any } | null}
 */
export function servedLaid(text, book, recs) {
  if (!recs.length || typeof text !== 'string') return null;
  let save;
  try {
    save = JSON.parse(text);
  } catch {
    return null;
  }
  if (!record(save)) return null;
  if (!Array.isArray(save.items)) save.items = [];
  /** @type {Record<string, number>} */
  const sk = { ...(pieceBookOf(book)?.sk ?? {}) };
  /** @type {{ it: any, n: number }[]} */
  const laid = [];
  for (const r of recs) {
    const k = stackKeyOf(r.it);
    const m = Math.min(r.n, sk[k] ?? 0);
    if (!(m > 0)) continue;
    laid.push({ it: r.it, n: m });
    sk[k] -= m;
    if (sk[k] <= 0) delete sk[k];
  }
  if (!laid.length) return null;
  rowsLaid(save.items, laid);
  return { save: JSON.stringify(save), book: pieceBookOf({ ...(book ?? {}), sk }) };
}

/**
 * The save `text` with the arrivals the home took in its pack (`accepted`: each as the page asked it, `a`, and the id
 * the home answered, `uid`), and `book` with the stacks' room given back; null when nothing went in. A single piece goes
 * in only as the book recorded it: the home's own copy (`arrived`), or the page's where its print is the recorded one;
 * none the save holds or gave away. A stack goes in up to what the page holds past the save, as the server's records.
 * @param {string} text @param {any} book @param {{ a: any, uid: string | null }[]} accepted @param {ReadonlyMap<string, any>} arrived
 * @param {(a: any, k: string, n: number) => { it: any, n: number }[]} [served] @returns {{ save: string, book: any } | null}
 */
export function arrivalsLaid(text, book, accepted, arrived, served = () => []) {
  if (!accepted.length || typeof text !== 'string') return null;
  let save;
  try {
    save = JSON.parse(text);
  } catch {
    return null;
  }
  if (!record(save)) return null;
  if (!Array.isArray(save.items)) save.items = [];
  const b = pieceBookOf(book) ?? {};
  /** @type {Record<string, number>} */
  const sk = { ...(b.sk ?? {}) };
  const recorded = new Map(b.ar ?? []);
  const given = new Set(b.gv ?? []);
  const held = piecesOf(save);
  let laid = 0;
  for (const { a, uid } of accepted) {
    const it = a?.it;
    if (!record(it) || isPurse(it)) continue;
    if (stacks(it)) {
      const k = stackKeyOf(it);
      // what the page holds of the kind past the save, less what waits to leave it
      const past = (a.n ?? countOf(it)) - ((held.counts.get(k) ?? 0) - (b.on?.[k] ?? 0));
      const n = Math.min(past, sk[k] ?? 0);
      if (!(n > 0)) continue;
      const recs = served(a, k, n);
      const own = Math.min(n, recs.reduce((t, r) => t + r.n, 0));
      // only the server's records: what none is held for is no piece the server made, and its room stands unused
      if (!(own > 0)) continue;
      rowsLaid(save.items, recs);
      held.counts.set(k, (held.counts.get(k) ?? 0) + own);
      sk[k] -= own;
      if (sk[k] <= 0) delete sk[k];
      laid += own;
      continue;
    }
    if (typeof uid !== 'string' || !PIECE_UID_RE.test(uid) || held.by.has(uid) || given.has(uid)) continue;
    // never the page's word on a piece's power: only a copy whose print the book recorded; what is known of it and
    // its wear are the copy's the home made, a grant's marks, or the least
    const mine = arrived.get(uid);
    const made = record(mine) && recorded.get(uid) === printOf(mine);
    if (!made && recorded.get(uid) !== printOf(it)) continue;
    // a grant's marks, or this character's own as it put the piece down and took it back
    const mk = /** @type {any} */ ((markOf(b, 'g', uid) ?? markOf(b, 'h', uid))?.slice(2) ?? null);
    const own = made ? mine : (servedPiece(it, markedCopy(it, mk), uid) ?? leastPiece(it, uid));
    const piece = { ...unworn(own), uid };
    save.items.push(piece);
    held.by.set(uid, piece);
    laid++;
  }
  return laid ? { save: JSON.stringify(save), book: pieceBookOf({ ...(book ?? {}), sk }) } : null;
}
