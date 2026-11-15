// @ts-check
// The estate prover (homeProofs.js PROVERS): an heir's estate paid after its birth is a gold claim of kind `estate`.
// The account service holds the estate its line's record keeps for the character's person (VAULT_ESTATE_PATH,
// server-account/src/estateServed.js). A character's first save holds the estate paid at its birth, so the checkout
// writes the estate as it stands into the prover's own book, once (estateStamped). A claim is paid what the estate grew
// past the book, spent once by the estate's sum, and the book moves to it.
import { vaultAsk } from './characterHome.js';
import { VAULT_ESTATE_PATH } from '../../src/net/realm/vaultWire.js';
import { proofBookOf, proverBookOf, proverBookSet } from '../../src/net/realm/proofBook.js';

/** The kind an estate is claimed under, and its prover's name. */
export const ESTATE_KIND = 'estate';

/** The estate the account service holds for the character a home holds, or null when it did not answer.
 *  @param {any} env @param {{ id: string, lease: unknown, epoch: unknown }} h */
async function estateOf(env, h) {
  const r = await vaultAsk(env, VAULT_ESTATE_PATH, { id: h.id, lease: h.lease, epoch: h.epoch });
  return Number.isSafeInteger(r?.e) && r.e >= 0 ? /** @type {number} */ (r.e) : null;
}

/**
 * The held clock of character `h`, with the estate it holds now written as paid where its book holds none yet.
 * @param {any} env @param {any} h
 */
export async function estateStamped(env, h) {
  const held = h.heldClock;
  const pv = proofBookOf(held?.pv);
  if (Number.isSafeInteger(proverBookOf(pv, ESTATE_KIND)?.e)) return held;
  const e = await estateOf(env, h);
  return e == null ? held : { ...held, pv: proverBookSet(pv, ESTATE_KIND, { e }) };
}

/**
 * An estate's claim: the estate's growth past what the book holds paid. With nothing grown the line's write may not
 * have landed yet, so the page asks again; with no book, the estate as it stands is paid already.
 * @param {import('./homeProofs.js').ProofAt} at
 */
async function estateGold(at) {
  const e = await estateOf(at.env, at);
  if (e == null) return { no: 'wait' };
  const base = Number.isSafeInteger(at.book?.e) ? /** @type {number} */ (at.book.e) : null;
  if (base == null) return { no: 'estate', b: { e } };
  if (e <= base) return { no: 'wait' };
  return { id: `estate:${e}`, c: e - base, b: { e } };
}

export const estateProver = Object.freeze({ gold: estateGold });
