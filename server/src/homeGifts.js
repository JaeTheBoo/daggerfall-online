// @ts-check
// The gift prover (homeProofs.js PROVERS): a load gift (src/net/realm/giftBook.js) arrives under the kind `gift` with
// the gift's name as its proof. The home owes the gifts whose marks the save it checked out held below their value:
// the checkout writes them into the prover's own book (giftsStamped), so a mark the page raises at its next checkpoint
// never takes back a gift still owed. Each owed piece is taken in once, spent by its id, a stack by the gift's count.
import { proofBookOf, proverBookOf, proverBookSet } from '../../src/net/realm/proofBook.js';
import { GIFT_KIND, GIFTS, giftsOwedOf, giftPieceOf } from '../../src/net/realm/giftBook.js';

/** The gifts a prover's book owes. @param {any} book @returns {string[]} */
const owedOf = (book) =>
  Array.isArray(book?.o) ? book.o.filter((/** @type {unknown} */ n) => typeof n === 'string' && Object.hasOwn(GIFTS, n)) : [];

/**
 * Held clock `held` with the gifts the checked-out `save` owes added to those its book owes already. A gift once owed
 * stays owed: its proof, spent once, is what says it was given. @param {any} held @param {any} save
 */
export function giftsStamped(held, save) {
  const pv = proofBookOf(held?.pv);
  const had = owedOf(proverBookOf(pv, GIFT_KIND));
  const o = [...new Set([...had, ...giftsOwedOf(save)])];
  if (o.length === had.length) return held;
  return { ...held, pv: proverBookSet(pv, GIFT_KIND, { o }) };
}

/**
 * An arrival of kind `gift`: the piece the named gift gives, when the gift is owed. Anything else is refused.
 * @param {import('./homeProofs.js').ProofAt} at @param {any} a
 */
function giftPiece(at, a) {
  const name = typeof a?.pf === 'string' && Object.hasOwn(GIFTS, a.pf) ? a.pf : null;
  if (!name || !owedOf(at.book).includes(name)) return { no: 'gift' };
  return giftPieceOf(name, a.it, at.save()) ?? { no: 'gift' };
}

export const giftProver = Object.freeze({ piece: giftPiece });
