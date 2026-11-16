// @ts-check
// What arrives in a pack is laid in the save as the server made it (characterHome.js `_pack`, homeArrivals.js): the
// stock's own record of what a list gave up, the record a receipt's roll holds, the piece a game server granted, and
// the piece or stack another character's home gave up. A door proves an arrival by its print or its kind; the record
// laid is the server's, so a page's word on a stack's power (a Potent share, a conjured end, its worth) or on a piece's
// knowledge and wear at its arrival never becomes the home's. Kept in the home's memory: a home that starts again lays
// what its doors prove as the page described it, and says so.
import { stacks, stackKeyOf, countOf, printOf, PIECE_UID_RE } from '../../src/net/realm/pieceBook.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** The most kinds a home keeps served records of, and the most records a kind. */
export const SERVED_KINDS_MAX = 64;
const SERVED_RECORDS_MAX = 16;
/** The most single pieces a home keeps as it put them down for others. */
export const HANDED_PIECES_MAX = 256;

/**
 * @typedef {{ it: any, n: number }} Served one record and how many of it
 * @typedef {Map<string, Served[]>} ServedStacks a kind's records not yet laid, by its key
 */

/** `v` as what a stock's take gave up (game-server/src/stock.js `ps`), or null. @param {unknown} v @returns {Served[] | null} */
export function takenOf(v) {
  if (!Array.isArray(v) || !v.length) return null;
  const ok = v.every((e) => Array.isArray(e) && e.length === 2 && record(e[0]) && Number.isSafeInteger(e[1]) && e[1] > 0);
  return ok ? v.map(([it, n]) => ({ it, n })) : null;
}

/** `store` with records `recs` of a kind kept, the oldest kinds let go past SERVED_KINDS_MAX. @param {ServedStacks} store @param {Served[]} recs */
export function stacksKept(store, recs) {
  for (const r of recs) {
    if (!record(r.it) || !stacks(r.it) || !(r.n > 0)) continue;
    const k = stackKeyOf(r.it);
    const list = [...(store.get(k) ?? []), { it: r.it, n: r.n }].slice(-SERVED_RECORDS_MAX);
    store.delete(k);
    store.set(k, list);
  }
  while (store.size > SERVED_KINDS_MAX) store.delete(/** @type {string} */ (store.keys().next().value));
  return store;
}

/**
 * `n` of kind `k` taken out of `store`, oldest first, as the records they are; fewer where it holds fewer.
 * @param {ServedStacks} store @param {string} k @param {number} n @returns {Served[]}
 */
export function stacksTaken(store, k, n) {
  const list = store.get(k) ?? [];
  /** @type {Served[]} */
  const out = [];
  let need = n;
  while (need > 0 && list.length) {
    const r = list[0];
    const m = Math.min(need, r.n);
    out.push({ it: r.it, n: m });
    need -= m;
    if (m >= r.n) list.shift();
    else list[0] = { it: r.it, n: r.n - m };
  }
  if (list.length) store.set(k, list);
  else store.delete(k);
  return out;
}

/** The records of each kind in `store` and how many of each, as a checkpoint holds a stack's room to them.
 *  @param {ServedStacks} store @returns {Map<string, Served[]>} */
export const servedRecordsOf = (store) => new Map([...store].map(([k, list]) => [k, list.map((r) => ({ ...r }))]));
/** `store` with each kind whose room book `sk` no longer holds let go: its records were laid or the room spent.
 *  @param {ServedStacks} store @param {Record<string, number> | undefined} sk */
export function servedRoomed(store, sk) {
  for (const k of [...store.keys()]) if (!((sk?.[k] ?? 0) > 0)) store.delete(k);
}

/**
 * What a fold took out of a save for others to take (pieceBook.js handedOut `taken`) kept: a single piece by its id,
 * a stack by its kind. @param {{ pieces: Map<string, any>, stacks: ServedStacks }} kept @param {any[]} taken
 */
export function handedKept(kept, taken) {
  for (const t of taken) {
    if (!record(t?.it)) continue;
    if (stacks(t.it)) stacksKept(kept.stacks, [{ it: t.it, n: t.n ?? countOf(t.it) }]);
    else if (typeof t.it.uid === 'string' && PIECE_UID_RE.test(t.it.uid)) {
      kept.pieces.delete(t.it.uid);
      kept.pieces.set(t.it.uid, t.it);
    }
  }
  while (kept.pieces.size > HANDED_PIECES_MAX) kept.pieces.delete(/** @type {string} */ (kept.pieces.keys().next().value));
}

/**
 * What a giver's home sends with a give it granted (`_give`): the piece as it held it, or the records of the stack
 * it gave up. Null where it keeps none. @param {{ pieces: Map<string, any>, stacks: ServedStacks }} kept @param {any} ask
 */
export function handedGiven(kept, ask) {
  if (typeof ask?.uid === 'string') {
    const it = kept.pieces.get(ask.uid);
    if (!it || printOf(it) !== ask.print) return null;
    kept.pieces.delete(ask.uid);
    return { it };
  }
  if (typeof ask?.key !== 'string' || !Number.isSafeInteger(ask.n)) return null;
  const its = stacksTaken(kept.stacks, ask.key, ask.n);
  return its.length ? { its: its.map((r) => [r.it, r.n]) } : null;
}

const wearOf = (/** @type {any} */ it) => (typeof it?.currentCondition === 'number' && Number.isFinite(it.currentCondition) ? it.currentCondition : null);

/**
 * The copy of a single piece the home lays, `served` the server's record of it under id `uid`, or null where the
 * server holds none or its power is not the page's (the door proved the page's print). What is known of it is the
 * server's; its wear the server's, or less where it fell since. The page's own marks stay.
 * @param {any} page the piece as the page asked it @param {any} served @param {string} uid
 */
export function servedPiece(page, served, uid) {
  if (!record(served) || stacks(served) || printOf(served) !== printOf(page)) return null;
  const out = { ...page, uid };
  // known no more is said as false: the page keeps a free field the home leaves out (pieceBook.js placePieces)
  if (served.isIdentified === true) out.isIdentified = true;
  else if (out.isIdentified !== undefined) out.isIdentified = false;
  const [was, now] = [wearOf(served), wearOf(page)];
  if (was !== null) out.currentCondition = now !== null && now < was ? now : was;
  return out;
}

/** The piece told back to the page with its answer where it arrived known or less worn than the server made it:
 *  null where it did not. @param {any} page @param {any} laid */
export function servedTold(page, laid) {
  if (!record(laid)) return null;
  const known = page?.isIdentified === true && laid.isIdentified !== true;
  const [was, now] = [wearOf(laid), wearOf(page)];
  return known || (was !== null && now !== null && now > was) ? { ...laid, isIdentified: laid.isIdentified === true } : null;
}

/**
 * The records a stack arrival is laid as, `n` of its kind: the frame's own (`frame`, the door's records for this
 * arrival), else the kind's in `store`. Answers the records, fewer than `n` where none is held for the rest.
 * @param {Served[] | undefined} frame @param {ServedStacks | null} store @param {string} k @param {number} n
 */
export function servedStackOf(frame, store, k, n) {
  /** @type {Served[]} */
  const out = [];
  let need = n;
  for (const r of frame ?? []) {
    if (need <= 0) break;
    const m = Math.min(need, r.n);
    if (m > 0) out.push({ it: r.it, n: m });
    need -= m;
  }
  if (need > 0 && store) out.push(...stacksTaken(store, k, need));
  return out;
}
