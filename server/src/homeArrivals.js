// @ts-check
// What arrives in a pack goes into the save the home holds at once (server/src/characterHome.js `_pack`). The record the
// game server reads is this save, so a bow bought, a blade looted or a quest's reward is the seat's on its next read,
// never only at the page's next checkpoint. A single piece goes in under the id the home gave it, as the home holds it.
// A stack goes in up to the room the home gave its kind, and that room is given back. So the checkpoint that carries
// the piece finds it held already, and counts it once. A piece put in is worn by nothing: what the page wears is its
// own word until a checkpoint carries it.
import { stacks, stackKeyOf, countOf, printOf, piecesOf, isPurse, pieceBookOf, PIECE_UID_RE } from '../../src/net/realm/pieceBook.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** A piece as the save takes it: worn in no slot. @param {any} it */
const unworn = (it) => {
  const out = { ...it };
  delete out.equipSlot;
  return out;
};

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
      const own = recs.reduce((t, r) => t + r.n, 0);
      // the server's records first; what none is held for goes in as the page described it
      for (const { it: rec, n: m } of [...recs, ...(n > own ? [{ it, n: n - own }] : [])]) {
        const row = { ...unworn(rec), stackCount: m };
        const same = save.items.find((/** @type {any} */ x) => record(x) && stacks(x) && stackKeyOf(x) === k && printOf(x) === printOf(row) && !!x.questItem === !!row.questItem);
        if (same) same.stackCount = countOf(same) + m;
        else save.items.push(row);
      }
      held.counts.set(k, (held.counts.get(k) ?? 0) + n);
      sk[k] -= n;
      if (sk[k] <= 0) delete sk[k];
      laid += n;
      continue;
    }
    if (typeof uid !== 'string' || !PIECE_UID_RE.test(uid) || held.by.has(uid) || given.has(uid)) continue;
    // never the page's word on a piece's power: only a copy whose print the book recorded
    const own = [arrived.get(uid), { ...it, uid }].find((x) => record(x) && recorded.get(uid) === printOf(x));
    if (!own) continue;
    const piece = { ...unworn(own), uid };
    save.items.push(piece);
    held.by.set(uid, piece);
    laid++;
  }
  return laid ? { save: JSON.stringify(save), book: pieceBookOf({ ...(book ?? {}), sk }) } : null;
}
