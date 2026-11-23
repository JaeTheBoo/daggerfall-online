// @ts-check
// What the Sigil Broker (src/systems/sigil/sigilBroker.js) hands over, as the home proves it. A ware of her day arrives
// under the kind `broker` with its day and slot as its proof: her stock is minted from the day alone, so the home
// mints the same ware and holds the page's to its print. The embers a ware costs come as her payment (`br`): let go
// for nowhere and kept as the prover's credit, each ware spending its price, each offer of a day taken once. Her
// weekly Panoply piece arrives as `panoply`, claimed of the account service. A ware dismantled (`dm`) goes for
// nowhere, and its embers come in as the room the home's own copy of it gives.
import { brokerStock, brokerDay, dismantleStones, BROKER_DAY_MS, BROKER_PROOF_KIND } from '../../src/systems/sigil/sigilBroker.js';
import { isSigilStone, sigilStone } from '../../src/systems/gate/gateSpoils.js';
import { panoplyPieceById } from '../../src/systems/aetheric.js';
import { EG_PANOPLY_IDS } from '../../src/net/eliteGates/egPay.js';
import { VAULT_PANOPLY_PATH } from '../../src/net/realm/vaultWire.js';
import { printOf, stacks, stackKeyOf, giveVerdict, pieceBookOf } from '../../src/net/realm/pieceBook.js';
import { proofBookOf, proverBookOf, proverBookSet } from '../../src/net/realm/proofBook.js';
import { vaultAsk } from './homeVault.js';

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

/**
 * An offer the home took (`o`) that is a ware dismantled: a single piece by its id, used up, marked `dm`, whose home
 * copy (`hands`) carries the Broker's price. It goes for nowhere, and its share of the price in embers is room in the
 * piece book, so the stack's rise is taken. The home's copy prices it, never the page's. Null for any other offer.
 * @param {any} book the piece book @param {{ by: Map<string, any> }} hands @param {any} o
 * @returns {{ book: any, n: number } | null}
 */
export function dismantlePaid(book, hands, o) {
  if (o?.dm !== 1 || o.used !== 1 || typeof o.uid !== 'string') return null;
  const n = dismantleStones(hands.by.get(o.uid));
  const offered = n > 0 ? (book?.of ?? []).find((/** @type {[string, string]} */ [u]) => u === o.uid) : null;
  const v = offered ? giveVerdict(book, { uid: o.uid, print: offered[1] }) : null;
  if (!v?.ok) return null;
  const b = pieceBookOf(v.book) ?? {};
  const k = stackKeyOf(sigilStone());
  return { book: pieceBookOf({ ...b, sk: { ...(b.sk ?? {}), [k]: (b.sk?.[k] ?? 0) + n } }), n };
}

/**
 * The Broker's word on an offer the home took: her payment for a ware (brokerPaid) or a ware dismantled
 * (dismantlePaid), with the log's note. Null for any other offer.
 * @param {any} book the piece book @param {any} held the held clock @param {{ by: Map<string, any> }} hands @param {any} o
 * @returns {{ book: any, held: any, note: string } | null}
 */
export function brokerOffered(book, held, hands, o) {
  const paid = brokerPaid(book, held, o);
  if (paid) return { book: paid.book, held: paid.held, note: 'paid to the Broker' };
  const dm = dismantlePaid(book, hands, o);
  return dm ? { book: dm.book, held, note: `dismantled for ${dm.n} embers` } : null;
}

/**
 * An arrival of kind `panoply`: the piece named by `pf.p`, held to the print the home mints for that id (`panoply`).
 * The account service answers the week whose sale of it this character holds the claim to, so the week's piece is
 * proved once, into one character. A service that did not answer is asked again (`wait`).
 * @param {import('./homeProofs.js').ProofAt} at @param {any} a
 */
async function panoplyPiece(at, a) {
  const p = a?.pf?.p;
  if (typeof p !== 'string' || !EG_PANOPLY_IDS.includes(p) || stacks(a.it)) return { no: 'panoply' };
  const piece = panoplyPieceById(p);
  if (!piece || printOf(a.it) !== printOf(piece)) return { no: 'panoply' };
  const r = await vaultAsk(at.env, VAULT_PANOPLY_PATH, { id: at.id, lease: at.lease, epoch: at.epoch, p });
  if (Number.isSafeInteger(r?.wk)) return { id: `${p}:${r.wk}` };
  return r?.none === true ? { no: 'panoply' } : { no: 'wait' };
}

export const panoplyProver = Object.freeze({ piece: panoplyPiece });
