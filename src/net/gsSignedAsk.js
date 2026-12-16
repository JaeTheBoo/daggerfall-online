// @ts-check
// An ask the game server signs with its grant key at one of the account service's doors. Pure: the game server and
// the service both import it. The signature covers the door's version word, the service's audience and "\n", then the
// body, so one door's signature never opens another's, nor a grant's. The body says when it was signed, so an ask is
// good for its door's age.
import { _b64url, SIG_BYTES } from './identityToken.js';
import { GS_GRANT_AUDIENCE_LIVE } from './gsGrantLaw.js';

/** An audience's spelling: the service's name for the realm it serves. */
const AUDIENCE_RE = /^[a-z0-9-]{1,32}$/;
const encoder = new TextEncoder();

/**
 * One door's law for its asks: `version` its own word, `maxBytes` an ask's bound, `ageMaxMs` how old an ask may be
 * when it arrives, and `fieldsOf` the ask's own fields read from its body, or null for a body the door refuses.
 * @template {object} Fields
 * @param {{ version: string, maxBytes: number, ageMaxMs: number, fieldsOf: (ask: any) => Fields | null }} law
 * @returns {{ seal: (privateKey: CryptoKey | null, fields: Fields, env: { subtle: SubtleCrypto, nowMs: number, audience?: string | null }) => Promise<{ body: Uint8Array, sig: string } | null>,
 *   open: (body: Uint8Array, sig64: unknown, publicKey: CryptoKey | null, env: { subtle: SubtleCrypto, nowMs: number, audience?: string | null }) => Promise<({ ok: true } & Fields) | { error: string }> }}
 */
export function gsSignedAsk({ version, maxBytes, ageMaxMs, fieldsOf }) {
  /** The bytes a signature covers. @param {Uint8Array} body @param {string} audience */
  const signedBytes = (body, audience) => {
    const head = encoder.encode(`${version}\n${audience}\n`);
    const out = new Uint8Array(head.length + body.length);
    out.set(head, 0);
    out.set(body, head.length);
    return out;
  };
  /** Whether a body read is this door's ask, signed at a time. @param {any} ask */
  const askOk = (ask) =>
    !!ask && typeof ask === 'object' && !Array.isArray(ask) && ask.v === version && Number.isSafeInteger(ask.at) && ask.at > 0;

  /** The game server's half: an ask for `audience` signed at `nowMs`, or null with no key, an audience that is no name
   *  or fields the door refuses. */
  async function seal(privateKey, fields, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
    if (!privateKey || !AUDIENCE_RE.test(audience ?? '') || !Number.isSafeInteger(nowMs) || nowMs <= 0) return null;
    const ask = { ...fields, v: version, at: nowMs };
    if (!fieldsOf(ask)) return null;
    const body = encoder.encode(JSON.stringify(ask));
    if (body.length > maxBytes) return null;
    const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body, /** @type {string} */ (audience))));
    return { body, sig: _b64url.encode(sig) };
  }

  /** The service's half: `{ ok: true, ...fields }` when the signature over this `audience` holds, the body is the
   *  door's ask and it is young enough, else `{ error }`: gs-closed (no key or no audience here), gs-shape,
   *  gs-signature, gs-stale. Never throws. */
  async function open(body, sig64, publicKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
    if (!publicKey || !AUDIENCE_RE.test(audience ?? '')) return { error: 'gs-closed' };
    if (!(body instanceof Uint8Array) || !body.length || body.length > maxBytes) return { error: 'gs-shape' };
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
    const fields = askOk(ask) ? fieldsOf(ask) : null;
    if (!fields) return { error: 'gs-shape' };
    if (Math.abs(nowMs - ask.at) > ageMaxMs) return { error: 'gs-stale' };
    return { ok: /** @type {true} */ (true), ...fields };
  }

  return { seal, open };
}
