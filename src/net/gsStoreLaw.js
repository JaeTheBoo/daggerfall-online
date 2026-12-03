// @ts-check
// The game server's word to the store's door (infra/accounts/node/storeDoor.mjs): each request for a character's
// rows, and each save of its changes, is signed with the game server's Ed25519 key, the one its grants are signed
// with, over "gs-store1\n", the service's environment and "\n", then the body. The door checks it with the public
// half it already holds. The body carries the moment it was made, so an old request is refused. Pure.
import { _b64url, SIG_BYTES } from './identityToken.js';

/** The only version this file writes or reads, and the header a request's signature rides. */
export const GS_STORE_V = 'gs-store1';
export const GS_STORE_SIG_HEADER = 'x-gs-store-sig';
/** How old a request may be when it arrives, ms. */
export const GS_STORE_AGE_MAX_MS = 60_000;
const AUDIENCE_RE = /^[a-z0-9-]{1,32}$/;

const enc = new TextEncoder();
const signedBytes = (/** @type {Uint8Array} */ body, /** @type {string} */ audience) => {
  const head = enc.encode(`${GS_STORE_V}\n${audience}\n`);
  const out = new Uint8Array(head.length + body.length);
  out.set(head, 0);
  out.set(body, head.length);
  return out;
};

/**
 * The game server's half: the signature of a request's exact bytes for `audience`, or null with no key or an
 * audience that is no name. @param {Uint8Array} body @param {CryptoKey | null} privateKey
 * @param {{ subtle: SubtleCrypto, audience: string | null }} env
 */
export async function sealGsStore(body, privateKey, { subtle, audience }) {
  if (!privateKey || !AUDIENCE_RE.test(audience ?? '')) return null;
  return _b64url.encode(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body, /** @type {string} */ (audience)))));
}

/**
 * The door's half: what was asked, when its signature over this `audience` holds and it is young enough, or
 * `{ error }`: gs-closed (no key or no audience here), gs-signature, gs-shape, gs-stale. Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey | null} publicKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience: string | null }} env
 */
export async function openGsStore(body, sig64, publicKey, { subtle, nowMs, audience }) {
  if (!publicKey || !AUDIENCE_RE.test(audience ?? '')) return { error: 'gs-closed' };
  const sig = typeof sig64 === 'string' ? _b64url.decode(sig64) : null;
  if (!sig || sig.length !== SIG_BYTES) return { error: 'gs-signature' };
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, signedBytes(body, /** @type {string} */ (audience)));
  } catch {
    good = false;
  }
  if (!good) return { error: 'gs-signature' };
  let asked = null;
  try {
    asked = JSON.parse(new TextDecoder().decode(body));
  } catch {
    return { error: 'gs-shape' };
  }
  if (!asked || typeof asked !== 'object' || !Number.isSafeInteger(asked.at)) return { error: 'gs-shape' };
  if (Math.abs(nowMs - asked.at) > GS_STORE_AGE_MAX_MS) return { error: 'gs-stale' };
  return { ok: true, asked };
}
