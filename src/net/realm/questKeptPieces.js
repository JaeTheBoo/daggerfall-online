// @ts-check
// A quest's piece packed before the server holds its steps (questBook.js questStepsDone): the home keeps the piece on
// its take (`kq`) under the id it answered, and lays it in the save the moment the take's record holds them, as it
// pays a quest's gold kept (questKept.js). The page asks nothing again. A take that ends lets its pieces go with it.
// Pure: the home (server/src/homeQuestPieces.js), the page and the tests run it.
import { questBookOf, questKeyOf, questKeyParts, questStepsDone, questPieceMarks } from './questBook.js';
import { printOf, stacks, isJoinableStack, countOf } from './pieceBook.js';
import { PIECE_UID_RE } from './pieceBookShape.js';

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);

/**
 * `book` with piece `it` kept on the take its key names under id `uid`, and the id it is kept under: null where the
 * take holds no such piece unpacked. A piece already kept keeps its first id, so a second ask is the same piece.
 * @param {any} book @param {any} it @param {string} uid
 */
export function questPieceKept(book, it, uid) {
  const b = questBookOf(book);
  const k = questKeyParts(it?.questKey);
  const take = k ? (b?.t ?? []).find((t) => t.s === k.s && t.n === k.n) : null;
  if (!b || !k || !take || !(take.p ?? []).some(([sym, p]) => sym === k.sym && p === printOf(it)))
    return { book: b, uid: null };
  const was = (take.kq ?? []).find(([sym]) => sym === k.sym);
  if (was) return { book: b, uid: /** @type {string} */ (was[1].uid) };
  // an ending's gear is one piece of its choice: another already kept is the one chosen
  if (take.w && take.kq?.length) return { book: b, uid: null };
  // kept as the judge minted it: what is known of it and its wear are the mint's, never the page's
  const marks = questPieceMarks(take, k.sym);
  const kept = { ...it, uid };
  if (marks && marks.known) kept.isIdentified = true;
  else if (marks && kept.isIdentified !== undefined) kept.isIdentified = false;
  if (marks && marks.wear !== null) kept.currentCondition = marks.wear;
  const kq = [...(take.kq ?? []), /** @type {[string, any]} */ ([k.sym, kept])];
  return { book: questBookOf({ ...b, t: (b.t ?? []).map((t) => (t === take ? { ...t, kq } : t)) }), uid };
}

/**
 * `book` with a stack of quest piece `it`, `n` of it, kept on the take its key names as the judge minted its print:
 * the stack leaves the page, and the home lays it and tells it back when the steps are held. Answers whether it is
 * kept (a second ask of the same symbol is the same stack); not where the take holds no such piece unpacked.
 * @param {any} book @param {any} it @param {number} n
 */
export function questStackKept(book, it, n) {
  const b = questBookOf(book);
  const k = questKeyParts(it?.questKey);
  const take = k ? (b?.t ?? []).find((t) => t.s === k.s && t.n === k.n) : null;
  const minted = take && k ? (take.p ?? []).find(([sym, p]) => sym === k.sym && p === printOf(it)) : null;
  if (!b || !k || !take || !minted || !(n > 0)) return { book: b, kept: false };
  if ((take.ks ?? []).some(([sym]) => sym === k.sym)) return { book: b, kept: true };
  // never more of it than the judge minted
  const ks = [
    ...(take.ks ?? []),
    /** @type {[string, any, number]} */ ([k.sym, { ...it, stackCount: 1 }, Math.min(n, minted[2])]),
  ];
  return { book: questBookOf({ ...b, t: (b.t ?? []).map((t) => (t === take ? { ...t, ks } : t)) }), kept: true };
}

/**
 * The pieces kept on `book` whose steps the server now holds, the character seated in `rooms`, by their keys, and the
 * book with them let go: a single piece, or a stack and how many of it (`n`). @param {any} book @param {readonly string[]} rooms
 */
export function questPiecesDue(book, rooms) {
  const b = questBookOf(book);
  /** @type {{ key: string, it: any, n?: number }[]} */
  const due = [];
  if (!b?.t?.some((t) => t.kq?.length || t.ks?.length)) return { book: b, due };
  const t = b.t.map((take) => {
    const ready = (take.kq ?? []).filter(([sym]) => questStepsDone(take, sym, rooms));
    const stacks = (take.ks ?? []).filter(([sym]) => questStepsDone(take, sym, rooms));
    if (!ready.length && !stacks.length) return take;
    for (const [sym, it] of ready) due.push({ key: questKeyOf(take.s, take.n, sym), it });
    for (const [sym, it, n] of stacks) due.push({ key: questKeyOf(take.s, take.n, sym), it, n });
    const kq = (take.kq ?? []).filter((e) => !ready.includes(e));
    const ks = (take.ks ?? []).filter((e) => !stacks.includes(e));
    const { kq: _was, ks: _wasStacks, ...rest } = take;
    return { ...rest, ...(kq.length ? { kq } : {}), ...(ks.length ? { ks } : {}) };
  });
  return { book: due.length ? questBookOf({ ...b, t }) : b, due };
}

/**
 * The pieces a home laid on the character (a change's `a`) put in `target` (a live character): over a piece of the
 * same id it holds, else into its pack; a stack beside its like in the pack, else as its own row. Answers how many it
 * placed. @param {any} target @param {{ a?: unknown }} ch
 */
export function piecesLaidIn(target, ch) {
  const all = Array.isArray(ch?.a) ? ch.a : [];
  const a = all.filter((it) => record(it) && typeof it.uid === 'string' && PIECE_UID_RE.test(it.uid));
  const rows = all.filter((it) => record(it) && it.uid === undefined && stacks(it) && countOf(it) > 0);
  if ((!a.length && !rows.length) || !record(target)) return 0;
  const lists = [target.items, target.wagonItems, target.bagItems, target.furnishings, target.otherItems].filter(
    Array.isArray,
  );
  if (!Array.isArray(target.items)) target.items = [];
  for (const it of rows) {
    const like = target.items.find(
      (/** @type {any} */ x) =>
        record(x) && isJoinableStack(x) && printOf(x) === printOf(it) && !!x.questItem === !!it.questItem,
    );
    if (like) like.stackCount = countOf(like) + countOf(it);
    else target.items.push({ ...it, stackCount: countOf(it) });
  }
  for (const it of a) {
    const there = lists.flat().find((x) => record(x) && x.uid === it.uid);
    if (there) Object.assign(there, it);
    else target.items.push({ ...it });
  }
  return a.length + rows.length;
}
