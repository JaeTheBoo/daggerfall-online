// @ts-check
// The seal on the game server's read of a seat's record from its character's home (server/src/characterHome.js
// gsRecDoor). The read names the seat whose uses fold from then on (src/net/realm/ownSeats.js seatRead), so only the
// game server may name one: it seals the character, the account, the seat's nonce and the time with an HMAC under
// GS_PASS_KEY (src/net/gsPass.js). A sealed read needs no token, so a seat may read again after its hello's token has
// run out. A read without a good seal gets its record on the player's token, and names no seat. Pure: the relay holds it.
import { REALM_CHARACTER_RE } from './identityToken.js';
import { seatNonceOk } from './realm/ownSeats.js';

/** The header that carries a read's seal, 64 hex digits. */
export const GS_REC_SIG_HEADER = 'x-gs-rec';
/** How far a sealed read's time may stand from the relay's. */
export const GS_REC_STALE_MS = 60_000;
const SUB_MAX = 128;
/** What the seal covers first, so no other HMAC under the key (a pass, a kin ask) reads as a read. */
const DOMAIN = 'gs-rec1.';

const enc = new TextEncoder();
const hex = (/** @type {Uint8Array} */ b) => Array.from(b, (x) => x.toString(16).padStart(2, '0')).join('');

/**
 * Whether a read's sealed fields are whole: the realm character (`ci`), its account (`s`), the seat's nonce (`seat`)
 * and the time on the game server's clock (`at`, ms).
 * @param {any} read
 */
export function gsRecFieldsOk(read) {
  return (
    !!read &&
    typeof read === 'object' &&
    typeof read.ci === 'string' &&
    REALM_CHARACTER_RE.test(read.ci) &&
    typeof read.s === 'string' &&
    read.s.length > 0 &&
    read.s.length <= SUB_MAX &&
    seatNonceOk(read.seat) &&
    Number.isSafeInteger(read.at) &&
    read.at > 0
  );
}

/** The bytes the seal covers. @param {any} read */
const covered = (read) => enc.encode(DOMAIN + JSON.stringify([read.ci, read.s, read.seat, read.at]));

/**
 * The seal of a read's fields under `key` (importGsPassKey), as 64 hex digits.
 * @param {CryptoKey} key @param {{ ci: string, s: string, seat: string, at: number }} read
 */
export async function sealGsRec(key, read, subtle = globalThis.crypto.subtle) {
  return hex(new Uint8Array(await subtle.sign('HMAC', key, covered(read))));
}

/**
 * A read's character, account, seat and time when its seal holds under `key` and its time stands within
 * GS_REC_STALE_MS of `nowMs`, else null. The time is held to `nowMs`, so no read names a seat from the relay's future.
 * Never throws.
 * @param {CryptoKey|null} key @param {any} read @param {unknown} sig @param {number} nowMs
 * @returns {Promise<{ ci: string, s: string, n: string, at: number } | null>}
 */
export async function openGsRec(key, read, sig, nowMs, subtle = globalThis.crypto.subtle) {
  if (!key || typeof sig !== 'string' || !/^[0-9a-f]{64}$/.test(sig) || !gsRecFieldsOk(read)) return null;
  if (Math.abs(nowMs - read.at) > GS_REC_STALE_MS) return null;
  const bytes = new Uint8Array(32);
  for (let i = 0; i < 32; i++) bytes[i] = parseInt(sig.slice(i * 2, i * 2 + 2), 16);
  try {
    if (!(await subtle.verify('HMAC', key, bytes, covered(read)))) return null;
  } catch {
    return null;
  }
  return { ci: read.ci, s: read.s, n: read.seat, at: Math.min(read.at, nowMs) };
}
