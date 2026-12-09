// @ts-check
// A game server's signed ask of the account service, for a read that needs no session: a small body saying what it
// asks and when, signed with the game server's grant key over the ask's version word, the service's audience and the
// body. Each kind of ask has its own version word, so one kind's signature never opens another kind's door, and the
// time in the body bounds how long a captured ask can be replayed. Pure: the game server and the service import it.
import { _b64url, SIG_BYTES } from './identityToken.js';
import { GS_GRANT_AUDIENCE_LIVE } from './gsGrantLaw.js';

/**
 * @typedef {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} AskClock
 * @typedef {{ body: Uint8Array, sig: string }} SealedAsk
 * @typedef {{ ok: true } | { error: 'gs-closed' | 'gs-shape' | 'gs-signature' | 'gs-stale' }} OpenedAsk
 */

const AUDIENCE_RE = /^[a-z0-9-]{1,32}$/;
const encoder = new TextEncoder();
const decoder = new TextDecoder();

/**
 * The seal and the open of one kind of ask.
 * @param {{ version: string, maxBytes: number, ageMaxMs: number }} kind the ask's version word, the most bytes its
 *   body may be, and how old it may be when it arrives (ms)
 */
export function gsSignedAsk({ version, maxBytes, ageMaxMs }) {
  /** The bytes a signature covers: the version word and the audience, each on a line, then the body. */
  const signedBytes = (/** @type {Uint8Array} */ body, /** @type {string} */ audience) => {
    const head = encoder.encode(`${version}\n${audience}\n`);
    const out = new Uint8Array(head.length + body.length);
    out.set(head, 0);
    out.set(body, head.length);
    return out;
  };
  /** @param {any} ask */
  const askOk = (ask) =>
    !!ask && typeof ask === 'object' && !Array.isArray(ask) && ask.v === version && Number.isSafeInteger(ask.at) && ask.at > 0;

  /**
   * The game server's half: an ask for `audience` signed at `nowMs`, or null with no key or an audience that is no
   * name.
   * @param {CryptoKey | null} privateKey @param {AskClock} clock
   * @returns {Promise<SealedAsk | null>}
   */
  async function seal(privateKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
    if (!privateKey || !AUDIENCE_RE.test(audience ?? '') || !Number.isSafeInteger(nowMs) || nowMs <= 0) return null;
    const body = encoder.encode(JSON.stringify({ v: version, at: nowMs }));
    const signature = await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body, /** @type {string} */ (audience)));
    return { body, sig: _b64url.encode(new Uint8Array(signature)) };
  }

  /**
   * The service's half: `{ ok: true }` when the signature over this `audience` holds, the body is this kind's ask and
   * it is young enough, else `{ error }`: gs-closed (no key or no audience here), gs-shape, gs-signature, gs-stale.
   * Never throws.
   * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey | null} publicKey @param {AskClock} clock
   * @returns {Promise<OpenedAsk>}
   */
  async function open(body, sig64, publicKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
    if (!publicKey || !AUDIENCE_RE.test(audience ?? '')) return { error: 'gs-closed' };
    if (!(body instanceof Uint8Array) || !body.length || body.length > maxBytes) return { error: 'gs-shape' };
    const signature = typeof sig64 === 'string' ? _b64url.decode(sig64) : null;
    if (!signature || signature.length !== SIG_BYTES) return { error: 'gs-signature' };
    let verified = false;
    try {
      verified = await subtle.verify({ name: 'Ed25519' }, publicKey, signature, signedBytes(body, /** @type {string} */ (audience)));
    } catch {
      verified = false;
    }
    if (!verified) return { error: 'gs-signature' };
    let ask = null;
    try {
      ask = JSON.parse(decoder.decode(body));
    } catch {
      return { error: 'gs-shape' };
    }
    if (!askOk(ask)) return { error: 'gs-shape' };
    if (Math.abs(nowMs - ask.at) > ageMaxMs) return { error: 'gs-stale' };
    return { ok: true };
  }

  return Object.freeze({ seal, open });
}
