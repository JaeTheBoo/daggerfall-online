// @ts-check
// A quest's gold asked before the server holds its steps (questBook.js questStepsDone): the home keeps the claim on its
// take (`kc`), and pays it the moment the take's record holds them, as a change of its own. The page asks nothing
// again. A take that ends lets its claims go with it. The take carries them in the held clock, so a home that stops
// keeps them. Pure: the home (server/src/homeQuestGold.js), the claim book and the tests run it.
import { questBookOf, questKeyOf, questKeyParts, questStepsDone, questGoldLeft } from './questBook.js';

/**
 * `book` with the quest claim `claim` kept on the take its key names, and whether it is kept. A claim already kept,
 * by its id or by its reward, is kept once: a reward kept pays once. A claim for gold the take does not hold is none
 * to keep. @param {any} book @param {{ i: string, key?: string, c: number }} claim
 */
export function questClaimKept(book, claim) {
  const b = questBookOf(book);
  const k = questKeyParts(claim.key);
  const take = k ? (b?.t ?? []).find((t) => t.s === k.s && t.n === k.n) : null;
  if (!b || !k || !take || !(questGoldLeft(b, claim.key) > 0)) return { book: b, kept: false };
  if ((take.kc ?? []).some(([i, sym]) => i === claim.i || sym === k.sym)) return { book: b, kept: true };
  const kc = [...(take.kc ?? []), /** @type {[string, string, number]} */ ([claim.i, k.sym, claim.c])];
  return { book: questBookOf({ ...b, t: (b.t ?? []).map((t) => (t === take ? { ...t, kc } : t)) }), kept: true };
}

/**
 * The claims kept on `book` whose steps the server now holds, the character seated in `rooms`, as the page asked them,
 * and the book with them let go. @param {any} book @param {readonly string[]} rooms
 */
export function questClaimsDue(book, rooms) {
  const b = questBookOf(book);
  /** @type {{ i: string, k: string, key: string, c: number }[]} */
  const due = [];
  if (!b?.t?.some((t) => t.kc?.length)) return { book: b, due };
  const t = b.t.map((take) => {
    const ready = (take.kc ?? []).filter(([, sym]) => questStepsDone(take, sym, rooms));
    if (!ready.length) return take;
    for (const [i, sym, c] of ready) due.push({ i, k: 'quest', key: questKeyOf(take.s, take.n, sym), c });
    const kc = (take.kc ?? []).filter((e) => !ready.includes(e));
    const { kc: _was, ...rest } = take;
    return kc.length ? { ...rest, kc } : rest;
  });
  return { book: due.length ? questBookOf({ ...b, t }) : b, due };
}
