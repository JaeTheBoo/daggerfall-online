// @ts-check
// Proof for goods put into the Stores that this service never counted: looted, or traded from another character. Where
// homes run, the character's home signs what the put-in really took out of the saved pack (src/net/takeVoucher.js),
// and no more of them goes in. The homes' door (vault.js homeDoorOf) says what a put-in without that proof meets.
import { homeDoorOf } from './vault.js';
import { takeVoucherUnits } from '../../src/net/takeVoucher.js';

/** @typedef {{ door: 'refuse' | 'measure' | null, proved: number, word: number }} TakeProof */
/**
 * What stands behind a put-in whose page says it held `held`: the homes' `door`, the units its voucher proves, and the
 * units the page's `word` is taken for. Under `refuse` that is no more than was proved.
 * @param {any} env @param {{ player: string, character: string, id: string, material: string }} asked
 * @param {number} held @param {unknown} voucher @returns {Promise<TakeProof>}
 */
export async function takeProofOf(env, asked, held, voucher) {
  const door = homeDoorOf(env);
  if (!door) return { door, proved: held, word: held };
  const proved = await takeVoucherUnits(env.VAULT_KEY, asked, voucher);
  return { door, proved, word: door === 'refuse' ? Math.min(held, proved) : held };
}

/**
 * The refusal of a put-in only the page's word stands behind, logged: `reload` for a page older than the vouchers,
 * which sends none, and `deposit-unsaved` for one whose saved pack never gave the goods up.
 * @param {{ character: string, material: string }} asked @param {number} qty @param {TakeProof} proof @param {unknown} voucher
 */
export function takeUnproved({ character, material }, qty, proof, voucher) {
  console.log(`homes: ${character} put-in of ${qty} ${material} refused, ${proof.proved} proved`);
  return { error: voucher === undefined ? 'reload' : 'deposit-unsaved', material };
}

/** The log line of a put-in the measuring door let through past its proof: `counted` units were this service's own.
 *  @param {{ character: string, material: string }} asked @param {number} qty @param {number} counted @param {TakeProof} proof */
export function takeMeasured({ character, material }, qty, counted, proof) {
  if (proof.door === 'measure' && proof.proved < qty && counted < qty)
    console.log(`homes: ${character} put in ${qty} ${material}, ${proof.proved} proved`);
}
