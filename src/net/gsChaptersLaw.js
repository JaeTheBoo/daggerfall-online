// @ts-check
// The game server's read of the chapter sheet (server-account/src/gsChapters.js), for its judge. Pure: the game server
// (game-server/src/chapterPull.js) and the service both import it.
//
// The ask is signed with the game server's grant key over "gs-chapters1\n", the service's audience and "\n", then the
// body. Its own first word keeps it apart: a grant's signature never opens this door, nor this one's a grant. The body
// says when it was signed, so an ask is good for GS_CHAPTERS_AGE_MAX_MS. The sheet is the one every player reads.
import { _b64url, SIG_BYTES } from './identityToken.js';
import { GS_GRANT_AUDIENCE_LIVE } from './gsGrantLaw.js';

/** The only version this file writes or reads. */
export const GS_CHAPTERS_V = 'gs-chapters1';
/** The service's door, and the header the ask's signature rides. */
export const GS_CHAPTERS_PATH = '/v1/gs/chapters';
export const GS_CHAPTERS_SIG_HEADER = 'x-gs-chapters-sig';
/** The most bytes an ask's body may be: its version and its time. */
export const GS_CHAPTERS_MAX_BYTES = 256;
/** How old an ask may be when it arrives, ms. The game server signs each ask afresh; the rest is the clocks' skew. */
export const GS_CHAPTERS_AGE_MAX_MS = 5 * 60_000;
const AUDIENCE_RE = /^[a-z0-9-]{1,32}$/;

const enc = new TextEncoder();
const signedBytes = (/** @type {Uint8Array} */ body, /** @type {string} */ audience) => {
  const head = enc.encode(`${GS_CHAPTERS_V}\n${audience}\n`);
  const out = new Uint8Array(head.length + body.length);
  out.set(head, 0);
  out.set(body, head.length);
  return out;
};
const askOk = (/** @type {any} */ ask) =>
  !!ask &&
  typeof ask === 'object' &&
  !Array.isArray(ask) &&
  ask.v === GS_CHAPTERS_V &&
  Number.isSafeInteger(ask.at) &&
  ask.at > 0;

/**
 * The game server's half: an ask for `audience` signed at `nowMs`, its body and signature, or null with no key or an
 * audience that is no name.
 * @param {CryptoKey|null} privateKey @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export async function sealGsChapters(privateKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
  if (!privateKey || !AUDIENCE_RE.test(audience ?? '') || !Number.isSafeInteger(nowMs) || nowMs <= 0) return null;
  const body = enc.encode(JSON.stringify({ v: GS_CHAPTERS_V, at: nowMs }));
  const sig = new Uint8Array(
    await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body, /** @type {string} */ (audience))),
  );
  return { body, sig: _b64url.encode(sig) };
}

/**
 * The service's half: `{ ok: true }` when the signature over this `audience` holds, the body is an ask and it is young
 * enough, else `{ error }`: gs-closed (no key or no audience here), gs-shape, gs-signature, gs-stale. Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export async function openGsChapters(body, sig64, publicKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
  if (!publicKey || !AUDIENCE_RE.test(audience ?? '')) return { error: 'gs-closed' };
  if (!(body instanceof Uint8Array) || !body.length || body.length > GS_CHAPTERS_MAX_BYTES) return { error: 'gs-shape' };
  const sig = typeof sig64 === 'string' ? _b64url.decode(sig64) : null;
  if (!sig || sig.length !== SIG_BYTES) return { error: 'gs-signature' };
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, signedBytes(body, /** @type {string} */ (audience)));
  } catch {
    good = false;
  }
  if (!good) return { error: 'gs-signature' };
  let ask = null;
  try {
    ask = JSON.parse(new TextDecoder().decode(body));
  } catch {
    return { error: 'gs-shape' };
  }
  if (!askOk(ask)) return { error: 'gs-shape' };
  if (Math.abs(nowMs - ask.at) > GS_CHAPTERS_AGE_MAX_MS) return { error: 'gs-stale' };
  return { ok: true };
}
