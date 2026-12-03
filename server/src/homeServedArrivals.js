// @ts-check
// What arrives in a pack is laid in the save as the server made it (characterHome.js `_pack`, homeArrivals.js): the
// stock's own record of what a list gave up, the record a receipt's roll holds, the piece a game server granted, and
// the piece or stack another character's home gave up. A door proves an arrival by its print or its kind; the record
// laid is the server's, so a page's word on a stack's power (a Potent share, a conjured end, its worth) or on a piece's
// knowledge and wear at its arrival never becomes the home's. What waits for its pack is kept in the piece book
// (pieceBookShape.js `sr`, `pm`), where the books are, so a home that starts again lays the same. Where no record is
// held a stack is laid as nothing and a piece as the least the server stands behind: not known, at the least wear.
import { stacks, stackKeyOf, countOf, printOf, pieceBookOf, piecesOf, PIECE_UID_RE } from '../../src/net/realm/pieceBook.js';
import { SERVED_KEPT_MAX, PIECE_MARKS_MAX } from '../../src/net/realm/pieceBookShape.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** The most characters the stack records hold in all, and one record: inside a stored value's bound. */
export const SERVED_CHARS_MAX = 48_000;
export const SERVED_RECORD_CHARS = 4_096;
/** The most single pieces a home keeps the marks of as it put them down for others. */
export const HANDED_PIECES_MAX = 256;
/** The least wear the server stands behind for a piece it holds no record of. */
export const LEAST_WEAR = 1;

/**
 * @typedef {{ it: any, n: number }} Served one record and how many of it
 * @typedef {Map<string, Served[]>} ServedStacks a kind's records, by its key
 */

/** `v` as what a stock's take gave up (game-server/src/stock.js `ps`), or null. @param {unknown} v @returns {Served[] | null} */
export function takenOf(v) {
  if (!Array.isArray(v) || !v.length) return null;
  const ok = v.every((e) => Array.isArray(e) && e.length === 2 && record(e[0]) && Number.isSafeInteger(e[1]) && e[1] > 0);
  return ok ? v.map(([it, n]) => ({ it, n })) : null;
}

const charsOf = (/** @type {any} */ it) => JSON.stringify(it).length;

/**
 * `book` with records `recs` kept under `tag`, one of a kind and print it holds counted with it, the newest last.
 * Past SERVED_KEPT_MAX records or SERVED_CHARS_MAX characters the oldest go out: a grant's (`out`) for the home to
 * lay in its save at once, so none waits on the page; another's is let go and counted (`lost`).
 * @param {any} book @param {string} tag @param {Served[]} recs @returns {{ book: any, out: Served[], lost: number }}
 */
export function servedPut(book, tag, recs) {
  const b = pieceBookOf(book) ?? {};
  const sr = [...(b.sr ?? [])];
  /** @type {Served[]} */
  const out = [];
  let lost = 0;
  for (const r of recs) {
    if (!record(r?.it) || !stacks(r.it) || !(r.n > 0)) continue;
    if (charsOf(r.it) > SERVED_RECORD_CHARS) {
      if (tag === 'g') out.push({ it: r.it, n: r.n });
      else lost += r.n;
      continue;
    }
    const i = sr.findIndex(([t, it]) => t === tag && stackKeyOf(it) === stackKeyOf(r.it) && printOf(it) === printOf(r.it));
    const was = i >= 0 ? sr.splice(i, 1)[0] : null;
    sr.push([tag, was ? was[1] : r.it, (was ? was[2] : 0) + r.n]);
  }
  let chars = sr.reduce((t, e) => t + charsOf(e[1]), 0);
  // a grant goes first: laid at once, it costs the character nothing
  while (sr.length > SERVED_KEPT_MAX || chars > SERVED_CHARS_MAX) {
    const g = sr.findIndex((e) => e[0] === 'g');
    const [t, it, n] = sr.splice(g >= 0 ? g : 0, 1)[0];
    chars -= charsOf(it);
    if (t === 'g') out.push({ it, n });
    else lost += n;
  }
  return { book: pieceBookOf({ ...b, sr }), out, lost };
}

/**
 * `n` of kind `k` taken out of `book`'s records of `tag`, oldest first, as the records they are; fewer where it holds
 * fewer. @param {any} book @param {string} tag @param {string} k @param {number} n @returns {{ book: any, recs: Served[] }}
 */
export function servedTaken(book, tag, k, n) {
  const b = pieceBookOf(book) ?? {};
  const sr = [...(b.sr ?? [])];
  /** @type {Served[]} */
  const recs = [];
  let need = n;
  for (let i = 0; i < sr.length && need > 0; i++) {
    const [t, it, m] = sr[i];
    if (t !== tag || stackKeyOf(it) !== k) continue;
    const take = Math.min(need, m);
    recs.push({ it, n: take });
    need -= take;
    if (take >= m) sr.splice(i--, 1);
    else sr[i] = [t, it, m - take];
  }
  return { book: recs.length ? pieceBookOf({ ...b, sr }) : book, recs };
}

/** The records of `tag` in `book`, by kind, as a checkpoint holds a stack's room to them. @param {any} book @param {string} tag
 *  @returns {ServedStacks} */
export function servedByKind(book, tag) {
  /** @type {ServedStacks} */
  const out = new Map();
  for (const [t, it, n] of pieceBookOf(book)?.sr ?? []) {
    if (t !== tag) continue;
    const k = stackKeyOf(it);
    out.set(k, [...(out.get(k) ?? []), { it, n }]);
  }
  return out;
}

/** The records a checkpoint holds a stack's room to: the grants', then what the character itself handed out and took
 *  back in the frame that told it gone, before the fold filed its records (a shaft loosed and picked up at once).
 *  @param {any} book @returns {ServedStacks} */
export function servedForSave(book) {
  const out = servedByKind(book, 'g');
  for (const [k, recs] of servedByKind(book, 'h')) out.set(k, [...(out.get(k) ?? []), ...recs]);
  return out;
}

/** `book` with each kind's grant records cut to the room its book still gives, the newest kept: the room a save used
 *  took the oldest. @param {any} book */
export function servedRoomed(book) {
  const b = pieceBookOf(book);
  if (!b?.sr) return b;
  /** @type {Record<string, number>} */
  const room = { ...(b.sk ?? {}) };
  /** @type {[string, any, number][]} */
  const keep = [];
  for (let i = b.sr.length - 1; i >= 0; i--) {
    const [t, it, n] = b.sr[i];
    const k = stackKeyOf(it);
    const m = t === 'g' ? Math.min(n, room[k] ?? 0) : n;
    if (t === 'g') room[k] = (room[k] ?? 0) - m;
    if (m > 0) keep.unshift([t, it, m]);
  }
  return pieceBookOf({ ...b, sr: keep });
}

const wearOf = (/** @type {any} */ it) => (typeof it?.currentCondition === 'number' && Number.isFinite(it.currentCondition) ? it.currentCondition : null);

/**
 * `book` with piece `it` marked under `tag`: its id (none for a receipt's slot), its print, whether it is known, its
 * wear. A grant's and a hand-over's are found by the id, a slot's by its tag. @param {any} book @param {string} tag @param {any} it
 */
export function pieceMarked(book, tag, it) {
  const b = pieceBookOf(book) ?? {};
  const uid = tag.startsWith('s:') ? '' : typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid) ? it.uid : null;
  if (uid === null || !record(it) || stacks(it)) return book;
  const same = (/** @type {any[]} */ e) => e[0] === tag && (uid ? e[1] === uid : true);
  const wear = wearOf(it);
  const pm = [...(b.pm ?? []).filter((e) => !same(e)), /** @type {[string, string, string, number, number]} */ ([tag, uid, printOf(it), it.isIdentified === true ? 1 : 0, wear ?? -1])];
  // the oldest hand-overs past their bound go first: a taker's home then lays the least
  let over = pm.filter((e) => e[0] === 'h').length - HANDED_PIECES_MAX;
  const kept = pm.filter((e) => e[0] !== 'h' || over-- <= 0);
  return pieceBookOf({ ...b, pm: kept.slice(-PIECE_MARKS_MAX) });
}

/** The mark `book` holds under `tag` for id `uid` (any for a slot's tag), or null. @param {any} book @param {string} tag @param {string} [uid] */
export const markOf = (book, tag, uid = '') => (pieceBookOf(book)?.pm ?? []).find((e) => e[0] === tag && e[1] === uid) ?? null;
/** `book` with that mark let go. @param {any} book @param {string} tag @param {string} [uid] */
export function markSpent(book, tag, uid = '') {
  const b = pieceBookOf(book);
  if (!b?.pm) return book;
  return pieceBookOf({ ...b, pm: b.pm.filter((e) => e[0] !== tag || e[1] !== uid) });
}

/**
 * The server's record of page piece `page` that mark `mk` (print, known, wear) says: the page's piece with what is
 * known of it and its wear the server's. Null where its print is not the mark's.
 * @param {any} page @param {[string, number, number] | null | undefined} mk
 */
export function markedCopy(page, mk) {
  if (!record(page) || !Array.isArray(mk) || printOf(page) !== mk[0]) return null;
  const out = { ...page, isIdentified: mk[1] === 1 };
  if (mk[2] >= 0) out.currentCondition = mk[2];
  else delete out.currentCondition;
  return out;
}

/**
 * The pieces accepted since the save (`arrived`), and each granted piece of checkpoint `paged` the home no longer
 * holds a copy of, as its grant's marks say it: a home that started again holds the page's copy to them the same.
 * @param {any} paged @param {any} book @param {ReadonlyMap<string, any>} arrived @returns {Map<string, any>}
 */
export function grantsMarked(paged, book, arrived) {
  const out = new Map(arrived);
  const marks = (pieceBookOf(book)?.pm ?? []).filter((e) => e[0] === 'g' && !arrived.has(e[1]));
  if (!marks.length) return out;
  const by = piecesOf(paged).by;
  for (const [, uid, print, known, wear] of marks) {
    const page = by.get(uid);
    const copy = page ? servedPiece(page, markedCopy(page, [print, known, wear]), uid) : null;
    if (copy) out.set(uid, copy);
  }
  return out;
}

/** Piece `page` under id `uid` as the least the server stands behind where it holds no record: not known, at the least
 *  wear. @param {any} page @param {string} uid */
export function leastPiece(page, uid) {
  const out = { ...page, uid, isIdentified: false };
  if (wearOf(page) !== null) out.currentCondition = Math.min(/** @type {number} */ (wearOf(page)), LEAST_WEAR);
  return out;
}

/**
 * `book` with what a fold took out of a save for others to take (pieceBook.js handedOut `taken`) kept: a single
 * piece's marks by its id, a stack's records by its kind. `out` the grants the stacks' records pushed out, to lay.
 * @param {any} book @param {any[]} taken @returns {{ book: any, out: Served[] }}
 */
export function handedKept(book, taken) {
  let b = book;
  /** @type {Served[]} */
  const out = [];
  for (const t of taken) {
    if (!record(t?.it)) continue;
    if (stacks(t.it)) {
      const r = servedPut(b, 'h', [{ it: t.it, n: t.n ?? countOf(t.it) }]);
      b = r.book;
      out.push(...r.out);
    } else b = pieceMarked(b, 'h', t.it);
  }
  return { book: b, out };
}

/**
 * What a giver's home sends with a give it granted (`_give`): a piece's marks (`mk`: known and wear), or the records
 * of the stack it gave up (`its`), spent from `book`. Null where it keeps none; `held`, the save held, answers for
 * what it still holds. @param {any} book @param {any} ask @param {{ by: Map<string, any> }} [held]
 */
export function handedGiven(book, ask, held = { by: new Map() }) {
  if (typeof ask?.uid === 'string') {
    const mk = markOf(book, 'h', ask.uid);
    if (mk && mk[2] === ask.print) return { book: markSpent(book, 'h', ask.uid), given: { mk: [mk[3], mk[4]] } };
    const it = held.by.get(ask.uid);
    if (!it || printOf(it) !== ask.print) return { book, given: null };
    return { book, given: { mk: [it.isIdentified === true ? 1 : 0, wearOf(it) ?? -1] } };
  }
  if (typeof ask?.key !== 'string' || !Number.isSafeInteger(ask.n)) return { book, given: null };
  const t = servedTaken(book, 'h', ask.key, ask.n);
  return { book: t.book, given: t.recs.length ? { its: t.recs.map((r) => [r.it, r.n]) } : null };
}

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

/** The marks a counter writes on what it sells (patronLaw.js): a quest's or a prover's mint is sold by no counter. */
const COUNTER_MARKS = ['counterBought', 'counterPaid', 'counterValue', 'socketBought'];
/** Page row `it`, whose print a take or a prover proved, as the mint it is: no counter's marks. @param {any} it */
export function mintedRow(it) {
  const out = { ...it };
  for (const k of COUNTER_MARKS) delete out[k];
  return out;
}

/**
 * `book` with each stack arrival a prover or a take proved by its print (`proved`, by ask) kept as the record of the
 * room its proof gave since `before`: the mint the page's row is. What arrives of the kind is laid as it, in this frame
 * or a later one, as a grant's is. `out` the grants its bound pushed out, to lay.
 * @param {any} book @param {Record<string, number>} before @param {any[]} arrivals @param {Set<string>} proved
 * @returns {{ book: any, out: Served[] }}
 */
export function provedKept(book, before, arrivals, proved) {
  const sk = pieceBookOf(book)?.sk ?? {};
  /** @type {Record<string, number>} */
  const given = {};
  let b = book;
  /** @type {Served[]} */
  const out = [];
  for (const a of arrivals) {
    if (!proved.has(a?.i) || !record(a.it) || !stacks(a.it)) continue;
    const k = stackKeyOf(a.it);
    const d = (sk[k] ?? 0) - (before[k] ?? 0) - (given[k] ?? 0);
    if (!(d > 0)) continue;
    given[k] = (given[k] ?? 0) + d;
    const r = servedPut(b, 'g', [{ it: mintedRow(a.it), n: d }]);
    b = r.book;
    out.push(...r.out);
  }
  return { book: b, out };
}

/**
 * The records a stack arrival is laid as, `n` of its kind: the frame's own (`frame`, the door's records for this
 * arrival). Answers the records, fewer than `n` where it holds fewer. @param {Served[] | undefined} frame @param {number} n
 */
export function servedStackOf(frame, n) {
  /** @type {Served[]} */
  const out = [];
  let need = n;
  for (const r of frame ?? []) {
    if (need <= 0) break;
    const m = Math.min(need, r.n);
    if (m > 0) out.push({ it: r.it, n: m });
    need -= m;
  }
  return out;
}
