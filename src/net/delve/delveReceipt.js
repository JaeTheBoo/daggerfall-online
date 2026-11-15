// @ts-check
// A delve's vault receipt: the relay's signature that an account earned its share of a won site's vault, minted
// when the room lets that account open its share (server/src/delveRoom.js), once a win. Its home verifies it, has
// the game server roll the vault at the level the home holds (game-server/src/delveVaultRoll.js), and proves the
// pieces and the gold by that roll, as every receipt's spoils (server/src/homeSpoils.js).
//
//     dv1.<base64url({ w, h, n, s, c, t, i, e })>.<base64url(64-byte Ed25519 signature)>
//         w the delve's room   h the plan's hash   n the site   s the account   c the seed (32 bits, the relay's)
//         t 1 for an elite site, else 0   i issued, epoch seconds   e expires (i + DV_RECEIPT_TTL_S)
//
// Pure, and the relay, the home and the page import it. The version rides inside the signed bytes, so no other
// pool's verifier takes it.
import { _b64url, SIG_BYTES, SKEW_S, ID_RE } from '../identityToken.js';
import { isWorldRoom } from '../wire.js';

export const DV_RECEIPT_V = 'dv1';
/** How long a share's receipt stands: a day, for a page that lost its answer to ask its home again. */
export const DV_RECEIPT_TTL_S = 24 * 3600;
export const DV_RECEIPT_MAX = 640;
/** A plan's hash, and the most sites a plan holds. */
const HASH_MOST = 0xffffffff;
const SITE_MOST = 255;

const enc = new TextEncoder();
const dec = new TextDecoder();

/** Whether `c` is a well-formed share's claims, before any signature is read. @param {any} c */
export function delveReceiptValid(c) {
  if (!c || typeof c !== 'object' || Array.isArray(c)) return false;
  if (Object.keys(c).some((k) => !['w', 'h', 'n', 's', 'c', 't', 'i', 'e'].includes(k))) return false;
  if (typeof c.w !== 'string' || c.w.length > 200 || !isWorldRoom(c.w)) return false;
  if (!Number.isSafeInteger(c.h) || c.h < 0 || c.h > HASH_MOST) return false;
  if (!Number.isSafeInteger(c.n) || c.n < 0 || c.n > SITE_MOST) return false;
  if (typeof c.s !== 'string' || !ID_RE.test(c.s)) return false;
  if (!Number.isSafeInteger(c.c) || c.c < 0 || c.c > 0xffffffff) return false;
  if (c.t !== 0 && c.t !== 1) return false;
  if (!Number.isSafeInteger(c.i) || !Number.isSafeInteger(c.e)) return false;
  return c.e > c.i && c.e - c.i <= DV_RECEIPT_TTL_S;
}

/**
 * The relay's half: the receipt, unsigned (`dv1.<body>.`) where it holds no key.
 * @param {{ w: string, h: number, n: number, s: string, c: number, t: number }} what
 * @param {CryptoKey | null} privateKey @param {{ subtle: SubtleCrypto, nowS: number }} env @returns {Promise<string>}
 */
export async function mintDelveReceipt({ w, h, n, s, c, t }, privateKey, { subtle, nowS }) {
  const claims = { w, h, n, s, c, t, i: nowS, e: nowS + DV_RECEIPT_TTL_S };
  if (!delveReceiptValid(claims)) throw new TypeError('mintDelveReceipt refused a claim set it could not verify');
  const body = _b64url.encode(enc.encode(JSON.stringify(claims)));
  if (!privateKey) return `${DV_RECEIPT_V}.${body}.`;
  const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, enc.encode(`${DV_RECEIPT_V}.${body}`)));
  return `${DV_RECEIPT_V}.${body}.${_b64url.encode(sig)}`;
}

/** The home's half: `{ ok: true, claims }` or `{ ok: false, why }`, never a throw.
 *  @param {unknown} r @param {CryptoKey} publicKey @param {{ subtle: SubtleCrypto, nowS: number, skewS?: number }} env */
export async function verifyDelveReceipt(r, publicKey, { subtle, nowS, skewS = SKEW_S }) {
  if (typeof r !== 'string' || r.length > DV_RECEIPT_MAX) return { ok: false, why: 'shape' };
  const parts = r.split('.');
  if (parts.length !== 3) return { ok: false, why: 'shape' };
  const [v, body, sig64] = parts;
  if (v !== DV_RECEIPT_V) return { ok: false, why: 'version' };
  if (!sig64) return { ok: false, why: 'unsigned' };
  const sig = _b64url.decode(sig64);
  const raw = _b64url.decode(body);
  if (!sig || sig.length !== SIG_BYTES || !raw) return { ok: false, why: 'shape' };
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, enc.encode(`${v}.${body}`));
  } catch {
    return { ok: false, why: 'verify-threw' };
  }
  if (!good) return { ok: false, why: 'signature' };
  let claims;
  try {
    claims = JSON.parse(dec.decode(raw));
  } catch {
    return { ok: false, why: 'json' };
  }
  if (!delveReceiptValid(claims)) return { ok: false, why: 'claims' };
  if (!Number.isSafeInteger(nowS)) return { ok: false, why: 'clock' };
  if (nowS >= claims.e) return { ok: false, why: 'expired' };
  if (claims.i > nowS + skewS) return { ok: false, why: 'future' };
  return { ok: true, claims };
}
