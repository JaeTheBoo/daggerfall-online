// @ts-check
// A Profession Scroll read by a realm character a home holds. The home takes one scroll from the pack and signs a
// one-use voucher for that read (`w`). The account service checks the voucher and spends it in the reset's own batch.
// A read the service refuses gets a signed refusal, and the home gives the scroll back once on it. Both signatures use
// a key derived from the vault's key, kept apart from its other uses by the derivation's own words.
import { sameSig, vaultSigned } from './realm/vaultSigning.js';

/** A read's id, which the page mints: 16 hex digits. */
export const SCROLL_READ_ID_RE = /^[0-9a-f]{16}$/;
/** The bytes of a read's id. */
const READ_ID_BYTES = 8;

/**
 * A new read id, or act id, of 16 hex digits from `random` (the platform's random source by default).
 * @param {(bytes: Uint8Array<ArrayBuffer>) => Uint8Array} [random]
 */
export const mintScrollReadId = (random = (bytes) => globalThis.crypto.getRandomValues(bytes)) =>
  Array.from(random(new Uint8Array(READ_ID_BYTES)), (byte) => byte.toString(16).padStart(2, '0')).join('');
/** A voucher's or a refusal's signature: a hex HMAC. */
export const SCROLL_SIG_RE = /^[0-9a-f]{64}$/;
/** A voucher on the wire: the read and the home's signature. */
const VOUCHER_RE = /^([0-9a-f]{16})\.([0-9a-f]{64})$/;
/** The scroll vouchers' own words for their key, so no other use of the vault's key shares it. */
const SCROLL_WORDS = 'dfo scroll vouchers';

/** `text` signed with the scrolls' key, in hex, or null with no vault key. @param {unknown} vault @param {string} text */
const signed = (vault, text) => vaultSigned(vault, SCROLL_WORDS, text);

/**
 * The home's signature for read `w` of character `characterId`: one Profession Scroll taken from its pack.
 * @param {unknown} vault @param {string} characterId @param {string} w
 */
export const scrollVoucherSig = (vault, characterId, w) => signed(vault, `profession:${characterId}:${w}`);
/** A voucher as the wire carries it. @param {string} w @param {string} sig */
export const scrollVoucherText = (w, sig) => `${w}.${sig}`;
/**
 * The service's signed refusal of read `w` of character `characterId`.
 * @param {unknown} vault @param {string} characterId @param {string} w
 */
export const scrollRefusalSig = (vault, characterId, w) => signed(vault, `refused:${characterId}:${w}`);

/**
 * Voucher `voucher`'s read when its signature is the home's for character `characterId`, else null.
 * @param {unknown} vault @param {string} characterId @param {unknown} voucher
 * @returns {Promise<{ w: string } | null>}
 */
export async function scrollVoucherTrue(vault, characterId, voucher) {
  if (typeof voucher !== 'string') return null;
  const parts = VOUCHER_RE.exec(voucher);
  if (!parts) return null;
  const want = await scrollVoucherSig(vault, characterId, parts[1]);
  return want && sameSig(want, parts[2]) ? { w: parts[1] } : null;
}

/**
 * Whether `sig` is the service's refusal of read `w` of character `characterId`.
 * @param {unknown} vault @param {string} characterId @param {string} w @param {unknown} sig
 */
export async function scrollRefusalTrue(vault, characterId, w, sig) {
  if (typeof sig !== 'string' || !SCROLL_SIG_RE.test(sig)) return false;
  const want = await scrollRefusalSig(vault, characterId, w);
  return !!want && sameSig(want, sig);
}
