// @ts-check
// A Tithe-Imp's tithe receipt: the relay's signature on a tithe paid to one who struck the Imp (net/gate/gateBrain.js
// payTithe), which the character home verifies and has the game server roll (titheList).
//     u1.<base64url({ td, s, c, l, i, e })>.<base64url(64-byte Ed25519 signature)>
//         td the gate's day   s the account   c the tithe's seed (the relay's dice)   l the level the fight admitted
//         i issued, epoch seconds   e expires (i + TITHE_RECEIPT_TTL_S)
// The relay's one key signs it as it signs a kill's receipt; the version is inside the signed bytes, and only this
// shape carries `td`, so no other verifier reads it and this one reads no other. Pure: the relay and the home import it.
import { _b64url, SIG_BYTES, SKEW_S, ID_RE } from '../identityToken.js';

/** The only version this file reads or writes. */
export const TITHE_RECEIPT_V = 'u1';
/** How long a tithe receipt may be carried: a week, the kill's own. */
export const TITHE_RECEIPT_TTL_S = 7 * 24 * 3600;
/** The bound on a tithe receipt's length on the wire. */
export const TITHE_RECEIPT_MAX = 400;
/** The most a tithe receipt's level may say. */
export const TITHE_RECEIPT_LV_MAX = 999;
/** A tithe receipt's claims, and no other field. */
export const TITHE_RECEIPT_FIELDS = Object.freeze(['td', 's', 'c', 'l', 'i', 'e']);

const enc = new TextEncoder();
const dec = new TextDecoder();

/** Everything a well-formed tithe receipt's claims must be, before any signature is considered. @param {any} c */
export function titheReceiptValid(c) {
  if (!c || typeof c !== 'object' || Array.isArray(c)) return false;
  for (const f of Object.keys(c)) if (!TITHE_RECEIPT_FIELDS.includes(f)) return false;
  if (!Number.isSafeInteger(c.td) || c.td < 0) return false;
  if (typeof c.s !== 'string' || !ID_RE.test(c.s)) return false;
  if (!Number.isSafeInteger(c.c) || c.c < 0 || c.c > 0xffffffff) return false;
  if (!Number.isSafeInteger(c.l) || c.l < 1 || c.l > TITHE_RECEIPT_LV_MAX) return false;
  if (!Number.isSafeInteger(c.i) || !Number.isSafeInteger(c.e)) return false;
  if (c.e <= c.i || c.e - c.i > TITHE_RECEIPT_TTL_S) return false;
  return true;
}

/**
 * MINT, the relay's half. With no key the receipt goes out unsigned (`u1.<body>.`), and the home refuses it.
 * @param {{ d: number, s: string, c: number, l: number }} what
 * @param {CryptoKey | null} privateKey @param {{ subtle: SubtleCrypto, nowS: number }} env
 * @returns {Promise<string>}
 */
export async function mintTitheReceipt({ d, s, c, l }, privateKey, { subtle, nowS }) {
  if (!Number.isSafeInteger(nowS)) throw new TypeError('mintTitheReceipt needs an integer epoch-seconds clock');
  const claims = { td: d, s, c, l, i: nowS, e: nowS + TITHE_RECEIPT_TTL_S };
  if (!titheReceiptValid(claims)) throw new TypeError('mintTitheReceipt refused a claim set it could not verify');
  const body = _b64url.encode(enc.encode(JSON.stringify(claims)));
  if (!privateKey) return `${TITHE_RECEIPT_V}.${body}.`;
  const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, enc.encode(`${TITHE_RECEIPT_V}.${body}`)));
  return `${TITHE_RECEIPT_V}.${body}.${_b64url.encode(sig)}`;
}

/**
 * VERIFY, the home's half: `{ ok: true, claims }` or `{ ok: false, why }`, never a throw and never a repair (the
 * version first, the signature before the content).
 * @param {unknown} r @param {CryptoKey} publicKey @param {{ subtle: SubtleCrypto, nowS: number, skewS?: number }} env
 * @returns {Promise<{ ok: true, claims: any } | { ok: false, why: string }>}
 */
export async function verifyTitheReceipt(r, publicKey, { subtle, nowS, skewS = SKEW_S }) {
  if (typeof r !== 'string' || r.length > TITHE_RECEIPT_MAX) return { ok: false, why: 'shape' };
  const parts = r.split('.');
  if (parts.length !== 3) return { ok: false, why: 'shape' };
  const [v, body, sig64] = parts;
  if (v !== TITHE_RECEIPT_V) return { ok: false, why: 'version' };
  if (!sig64) return { ok: false, why: 'unsigned' };
  const sig = _b64url.decode(sig64);
  if (!sig || sig.length !== SIG_BYTES) return { ok: false, why: 'sig-shape' };
  const raw = _b64url.decode(body);
  if (!raw) return { ok: false, why: 'body-shape' };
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
  if (!titheReceiptValid(claims)) return { ok: false, why: 'claims' };
  if (!Number.isSafeInteger(nowS)) return { ok: false, why: 'clock' };
  if (nowS >= claims.e) return { ok: false, why: 'expired' };
  if (claims.i > nowS + skewS) return { ok: false, why: 'future' };
  return { ok: true, claims };
}
