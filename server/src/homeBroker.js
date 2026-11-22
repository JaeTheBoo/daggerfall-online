// @ts-check
// The Broker's prover (homeProofs.js PROVERS): a ware of the Sigil Broker's day (src/systems/sigil/sigilBroker.js)
// arrives under the kind `broker` with its day and slot as its proof. Her stock is minted from the day alone, so the
// home mints the same ware and holds the page's to its print. The embers a ware costs come as her payment (`br`), in
// the same frame or before it: let go for nowhere, so they never come back, and kept as the prover's credit. Each
// ware spends its price of that credit, and each offer of a day is taken once, spent by its id.
import { brokerStock, brokerDay, BROKER_DAY_MS, BROKER_PROOF_KIND } from '../../src/systems/sigil/sigilBroker.js';
import { isSigilStone } from '../../src/systems/gate/gateSpoils.js';
import { printOf, stacks, stackKeyOf, giveVerdict } from '../../src/net/realm/pieceBook.js';
import { proofBookOf, proverBookOf, proverBookSet } from '../../src/net/realm/proofBook.js';

/** How long after midnight a ware of the day before is still taken: a sale made just before the stock turned over. */
export const BROKER_LATE_MS = 5 * 60_000;
/** The most embers the credit holds: a few days of her whole stock. */
export const BROKER_PAID_MAX = 500;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
/** The embers paid and not yet spent on a ware, in the prover's own book. @param {any} book */
const paidOf = (book) => (Number.isSafeInteger(book?.p) && book.p > 0 ? /** @type {number} */ (book.p) : 0);

/**
 * An offer the home took (`o`, offerVerdict's) that is the Broker's payment: Sigil Stones by their own key, used up,
 * marked `br`. They go for nowhere, and the held clock's prover book is credited with them. Null for any other offer.
 * @param {any} book the piece book @param {any} held the held clock @param {any} o
 * @returns {{ book: any, held: any, n: number } | null}
 */
export function brokerPaid(book, held, o) {
  if (o?.br !== 1 || o.used !== 1 || !record(o.it) || !isSigilStone(o.it) || !stacks(o.it) || stackKeyOf(o.it) !== o.key) return null;
  const v = giveVerdict(book, { key: o.key, n: o.n });
  if (!v.ok) return null;
  const pv = proofBookOf(held?.pv);
  const p = Math.min(BROKER_PAID_MAX, paidOf(proverBookOf(pv, BROKER_PROOF_KIND)) + /** @type {number} */ (o.n));
  return { book: v.book, held: { ...(held ?? {}), pv: proverBookSet(pv, BROKER_PROOF_KIND, { p }) }, n: o.n };
}

/**
 * An arrival of kind `broker`: the ware of day `d`, slot `s` (`pf`), today's or, for BROKER_LATE_MS past midnight,
 * the day before's. It must be that ware to the print (`broker`), and the credit must hold its price (`embers`).
 * @param {import('./homeProofs.js').ProofAt} at @param {any} a
 */
function brokerPiece(at, a) {
  const d = a?.pf?.d;
  const s = a?.pf?.s;
  if (!Number.isSafeInteger(d) || !Number.isSafeInteger(s) || stacks(a.it)) return { no: 'broker' };
  const now = Date.now();
  const day = brokerDay(now);
  if (d !== day && !(d === day - 1 && now - day * BROKER_DAY_MS < BROKER_LATE_MS)) return { no: 'broker' };
  const offer = brokerStock(d)[s];
  if (!offer || printOf(a.it) !== printOf(offer.item)) return { no: 'broker' };
  const paid = paidOf(at.book);
  if (paid < offer.price) return { no: 'embers' };
  return { id: offer.id, b: { p: paid - offer.price } };
}

export const brokerProver = Object.freeze({ piece: brokerPiece });
