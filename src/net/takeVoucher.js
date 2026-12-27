// @ts-check
// The home's word for goods put into the Stores (server/src/packTakes.js). The page takes the goods out of the pack,
// marks the save with the put-in's id, and saves. The home counts what really left the pack and signs it. The account
// service moves goods it never counted only as far as that signature says. A signature is good for one account, one
// character, one put-in and one material, and its key is kept apart from the vault key's other uses by its own words.
import { DEPOSIT_MAX } from './bagLaw.js';
import { PROF_RID_RE } from './professionLaw.js';
import { sameSig, vaultSigned } from './realm/vaultSigning.js';

/** These vouchers' own words for their key, so no other use of the vault's key shares it. */
const TAKE_WORDS = 'dfo stores put-ins';
/** A voucher on the wire: the units and the home's signature. */
const VOUCHER_RE = /^([1-9]\d{0,3})\.([0-9a-f]{64})$/;
/** A material's key, as the Stores name one. */
const MATERIAL_RE = /^[a-z0-9:_-]{1,40}$/;
/** The most put-ins a home keeps the count of at once: a batch of every material twice over. */
export const TAKES_KEPT_MAX = 512;

/**
 * What a put-in took out of the pack, as the home counted it: the put-in's id `i`, the material `m`, the units `u`.
 * @typedef {{ i: string, m: string, u: number }} TakeKept
 */

/** Whether `value` is a text of shape `shape`. @param {unknown} value @param {RegExp} shape */
const textOk = (value, shape) => typeof value === 'string' && shape.test(value);
/** Whether `units` is a count one put-in may move. @param {unknown} units */
const unitsOk = (units) =>
  Number.isSafeInteger(units) && /** @type {number} */ (units) >= 1 && /** @type {number} */ (units) <= DEPOSIT_MAX;

/** `value` as the held clock's put-ins, fresh copies of the readable ones, the newest TAKES_KEPT_MAX.
 *  @param {unknown} value @returns {TakeKept[]} */
export function takesKeptOf(value) {
  if (!Array.isArray(value)) return [];
  return value
    .filter((take) => textOk(take?.i, PROF_RID_RE) && textOk(take?.m, MATERIAL_RE) && unitsOk(take?.u))
    .slice(-TAKES_KEPT_MAX)
    .map((take) => ({ i: take.i, m: take.m, u: take.u }));
}

/**
 * The home's signature for one put-in, or null with no vault key.
 * @param {unknown} vault @param {{ player: string, character: string, id: string, material: string, units: number }} take
 */
const takeSig = (vault, { player, character, id, material, units }) =>
  vaultSigned(vault, TAKE_WORDS, JSON.stringify([player, character, id, material, units]));

/**
 * The voucher the home answers for one put-in, or null with no vault key.
 * @param {unknown} vault @param {{ player: string, character: string, id: string, material: string, units: number }} take
 */
export async function takeVoucher(vault, take) {
  const sig = await takeSig(vault, take);
  return sig ? `${take.units}.${sig}` : null;
}

/**
 * The units voucher `voucher` proves left the pack for this put-in: 0 when it is no voucher of the home's for it.
 * @param {unknown} vault @param {{ player: string, character: string, id: string, material: string }} asked
 * @param {unknown} voucher @returns {Promise<number>}
 */
export async function takeVoucherUnits(vault, asked, voucher) {
  const parts = typeof voucher === 'string' ? VOUCHER_RE.exec(voucher) : null;
  const units = parts ? Number(parts[1]) : 0;
  if (!parts || !unitsOk(units)) return 0;
  const want = await takeSig(vault, { ...asked, units });
  return want && sameSig(want, parts[2]) ? units : 0;
}
