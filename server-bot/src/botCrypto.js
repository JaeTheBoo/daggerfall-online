// @ts-check
// Small crypto helpers on WebCrypto: random tokens, hashes, PKCE, and Discord's Ed25519 request signatures.

const enc = new TextEncoder();

/** @param {Uint8Array} bytes */
export function base64url(bytes) {
  let binary = '';
  for (const b of bytes) binary += String.fromCharCode(b);
  return btoa(binary).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

/** A random token of `n` bytes, base64url. @param {number} [n] */
export function randomToken(n = 32) {
  return base64url(crypto.getRandomValues(new Uint8Array(n)));
}

/** @param {string} text */
export async function sha256Hex(text) {
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', enc.encode(text)));
  return [...digest].map((b) => b.toString(16).padStart(2, '0')).join('');
}

/** The PKCE challenge for a verifier (S256). @param {string} verifier */
export async function pkceChallenge(verifier) {
  return base64url(new Uint8Array(await crypto.subtle.digest('SHA-256', enc.encode(verifier))));
}

/** @param {string} hex */
function hexBytes(hex) {
  const out = new Uint8Array(hex.length / 2);
  for (let i = 0; i < out.length; i++) out[i] = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  return out;
}

/** How far Discord's timestamp may stray from our clock, in seconds: a replayed request older than this is refused. */
export const SIGNATURE_SKEW_S = 300;

/** @type {Map<string, Promise<CryptoKey>>} */
const keys = new Map();

/**
 * Whether Discord signed this request: Ed25519 over the timestamp and the exact body bytes, with the application's
 * public key.
 * @param {string} publicKeyHex @param {Uint8Array} body @param {string | null} sig @param {string | null} timestamp
 * @param {number} nowS
 */
export async function discordSigned(publicKeyHex, body, sig, timestamp, nowS) {
  if (
    !/^[0-9a-f]{64}$/i.test(publicKeyHex) ||
    !sig ||
    !timestamp ||
    !/^[0-9a-f]{128}$/i.test(sig) ||
    !/^\d{1,12}$/.test(timestamp)
  ) {
    return false;
  }
  if (Math.abs(nowS - Number(timestamp)) > SIGNATURE_SKEW_S) return false;
  let key = keys.get(publicKeyHex);
  if (!key) {
    key = crypto.subtle.importKey('raw', hexBytes(publicKeyHex), { name: 'Ed25519' }, false, ['verify']);
    keys.set(publicKeyHex, key);
  }
  const msg = new Uint8Array(timestamp.length + body.length);
  msg.set(enc.encode(timestamp), 0);
  msg.set(body, timestamp.length);
  try {
    return await crypto.subtle.verify({ name: 'Ed25519' }, await key, hexBytes(sig), msg);
  } catch {
    return false;
  }
}
