// @ts-check
// Keys derived from the vault's key, one a use, and the signatures they make. Each use names its own words, so a
// signature made for one use never stands for another, and the vault's key itself signs nothing a page holds.

const enc = new TextEncoder();
/** @type {Map<string, { raw: string, key: Promise<CryptoKey> }>} the key last derived for each use, by its words */
const derived = new Map();

/** The key for the use named by `words`: the vault's key's HMAC of those words. @param {string} raw @param {string} words */
async function deriveKey(raw, words) {
  const hmac = { name: 'HMAC', hash: 'SHA-256' };
  const base = await globalThis.crypto.subtle.importKey('raw', enc.encode(raw), hmac, false, ['sign']);
  const bytes = await globalThis.crypto.subtle.sign('HMAC', base, enc.encode(words));
  return globalThis.crypto.subtle.importKey('raw', bytes, hmac, false, ['sign']);
}

/** The key for the use `words` under vault key `vault`, or null with no vault key. @param {unknown} vault @param {string} words */
function useKey(vault, words) {
  const raw = typeof vault === 'string' ? vault : '';
  if (!raw) return null;
  const held = derived.get(words);
  if (held?.raw === raw) return held.key;
  const key = deriveKey(raw, words);
  derived.set(words, { raw, key });
  return key;
}

/** The signature, as raw bytes, of `text` under the key for use `words`, or null with no vault key.
 *  @param {unknown} vault @param {string} words @param {string} text @returns {Promise<Uint8Array | null>} */
export async function vaultSignedBytes(vault, words, text) {
  const key = useKey(vault, words);
  if (!key) return null;
  return new Uint8Array(await globalThis.crypto.subtle.sign('HMAC', await key, enc.encode(text)));
}

/** The signature of `text` under the key for use `words`, in hex, or null with no vault key.
 *  @param {unknown} vault @param {string} words @param {string} text */
export async function vaultSigned(vault, words, text) {
  const bytes = await vaultSignedBytes(vault, words, text);
  return bytes ? Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('') : null;
}

/** Whether two hex signatures match, in time that does not depend on where they differ. @param {string} a @param {string} b */
export function sameSig(a, b) {
  if (a.length !== b.length) return false;
  let differ = 0;
  for (let i = 0; i < a.length; i++) differ |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return differ === 0;
}
