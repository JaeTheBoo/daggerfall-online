// @ts-check
/* global atob */
// Keys the service draws for one use each. Every key is HMAC-SHA-256 under a key HKDF draws from the service's own
// identity key, named by the use it is for: a key drawn for one use opens nothing made under another.

/** @type {Map<string, Promise<CryptoKey|null>>} */
const drawn = new Map();

/**
 * The key for `info`, or null for a service with no identity key. Drawn once an isolate.
 * @param {any} env @param {SubtleCrypto} subtle @param {string} info
 * @returns {Promise<CryptoKey|null>}
 */
export function siteKey(env, subtle, info) {
  const held = drawn.get(info);
  if (held) return held;
  const text = String(env?.IDENTITY_PRIVATE_KEY ?? '');
  if (!text) return Promise.resolve(null);
  const key = (async () => {
    try {
      const raw = atob(text);
      const bytes = new Uint8Array(raw.length);
      for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
      const base = await subtle.importKey('raw', bytes, 'HKDF', false, ['deriveKey']);
      return await subtle.deriveKey(
        { name: 'HKDF', hash: 'SHA-256', salt: new Uint8Array(0), info: new TextEncoder().encode(info) },
        base,
        { name: 'HMAC', hash: 'SHA-256', length: 256 },
        false,
        ['sign', 'verify'],
      );
    } catch {
      return null;
    }
  })();
  drawn.set(info, key);
  return key;
}

/** Tests stand fresh isolates. */
export function _resetSiteKeysForTests() {
  drawn.clear();
}

const BASE64URL = /^[A-Za-z0-9_-]+$/;

/** Bytes as base64url, no padding. @param {Uint8Array} bytes */
export function toBase64Url(bytes) {
  let text = '';
  for (const byte of bytes) text += String.fromCharCode(byte);
  return btoa(text).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}

/** Base64url as bytes, or null for anything that is not base64url. @param {unknown} text @param {number} [most] the most characters read */
export function fromBase64Url(text, most = 16384) {
  if (typeof text !== 'string' || !text || text.length > most || !BASE64URL.test(text)) return null;
  try {
    const raw = atob(text.replace(/-/g, '+').replace(/_/g, '/'));
    const bytes = new Uint8Array(raw.length);
    for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
    return bytes;
  } catch {
    return null;
  }
}
