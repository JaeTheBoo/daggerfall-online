// @ts-check
// A quest script's `legal repute` line (quest/actions.js LegalRepute) where the home holds the legal standing
// (`law:server`): the page says the line ran, the judge reads the script and gives the line no more often than the
// script says it (game-server/src/legalStood.js). A take counts each amount given (`lg`). A penalty is charged at once;
// a gain asked before the server holds the take's steps (questBook.js questStepsDone) is kept on the take (`lk`) with
// the seat it was asked at, and given the moment the steps are held. A take that ends lets its kept gains go with it.
// Pure: the home (server/src/homeLegal.js) and the tests run it.
import { questBookOf, questStepsDone } from './questBook.js';

/** @typedef {import('./questBook.js').Take} Take @typedef {import('./questBook.js').QuestBook} QuestBook */

/** How many times take `take` was given its line of `v`. @param {Take | null} take @param {number} v */
export const questLegalGiven = (take, v) => (take?.lg ?? []).find((e) => e[0] === v)?.[1] ?? 0;

/** `book` with take `take` changed by `fn`. @param {QuestBook | null} book @param {Take} take @param {(t: Take) => Take} fn */
const withTake = (book, take, fn) => {
  const b = questBookOf(book);
  return b ? questBookOf({ ...b, t: (b.t ?? []).map((x) => (x.s === take.s && x.n === take.n ? fn(x) : x)) }) : b;
};

/** `book` with the line of `v` of take `take` given once more. @param {QuestBook | null} book @param {Take} take @param {number} v */
export const questLegalCounted = (book, take, v) =>
  withTake(book, take, (t) => ({
    ...t,
    lg: [...(t.lg ?? []).filter((e) => e[0] !== v), [v, questLegalGiven(t, v) + 1]],
  }));

/** `book` with a gain of `v`, asked at seat `seat`, kept on take `take` for its steps. @param {QuestBook | null} book
 *  @param {Take} take @param {number} v @param {string} seat */
export const questLegalKept = (book, take, v, seat) =>
  withTake(book, take, (t) => ({ ...t, lk: [...(t.lk ?? []), [v, seat]] }));

/**
 * The gains kept on `book` whose take's steps the server now holds, the character seated in `rooms`: each with its
 * script, amount, seat and the times its line was given before, and the book with them let go and counted.
 * @param {QuestBook | null} book @param {readonly string[]} rooms
 * @returns {{ book: QuestBook | null, due: { s: string, v: number, at: string, c: number }[] }}
 */
export function questLegalDue(book, rooms) {
  let b = questBookOf(book);
  /** @type {{ s: string, v: number, at: string, c: number }[]} */
  const due = [];
  for (const take of b?.t ?? []) {
    if (!take.lk?.length || !questStepsDone(take, '*', rooms)) continue;
    let t = { ...take };
    for (const [v, at] of take.lk) {
      due.push({ s: take.s, v, at, c: questLegalGiven(t, v) });
      t = { ...t, lg: [...(t.lg ?? []).filter((e) => e[0] !== v), [v, questLegalGiven(t, v) + 1]] };
    }
    delete t.lk;
    b = withTake(b, take, () => t);
  }
  return { book: b, due };
}
