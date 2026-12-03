// @ts-check
// How the staff's measure travels (metricsLaw.js holds its shapes). The game server signs each batch as it signs its
// grants: its Ed25519 key over "gs-met1\n", the service's environment and "\n", then the body, in
// GS_METRICS_SIG_HEADER, so a key shared by mistake signs nothing the other takes. The homes of a relay send theirs
// through the vault's own door, under the vault's key. Pure: the game server, the relay and the service import it.
import { _b64url, SIG_BYTES } from './identityToken.js';
import { GS_GRANT_AUDIENCE_LIVE } from './gsGrantLaw.js';
import { metricBatchOk } from './metricsLaw.js';

/** The word the game server's signature names. */
export const GS_METRICS_V = 'gs-met1';
/** Where the game server posts a batch, and the header its signature rides in. */
export const GS_METRICS_PATH = '/v1/gs/metrics';
export const GS_METRICS_SIG_HEADER = 'x-gs-metrics-sig';
/** Where a relay's homes post theirs: a vault path, asked as the vault's other paths are. */
export const VAULT_METRICS_PATH = '/v1/vault/metrics';
/** The most bytes one batch's body may be. */
export const METRICS_MAX_BYTES = 96 * 1024;

const AUDIENCE_RE = /^[a-z0-9-]{1,32}$/;
const enc = new TextEncoder();
const signedBytes = (/** @type {Uint8Array} */ body, /** @type {string} */ audience) => {
  const head = enc.encode(`${GS_METRICS_V}\n${audience}\n`);
  const out = new Uint8Array(head.length + body.length);
  out.set(head, 0);
  out.set(body, head.length);
  return out;
};

/**
 * The game server's half: `batch` (a metricsLaw.js batch whose `src` is `gs`) signed for `audience` - its body and
 * signature - or null with no key, an audience that is no name, a batch that is none, or one past METRICS_MAX_BYTES.
 * @param {any} batch @param {CryptoKey|null} privateKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export async function sealGsMetrics(batch, privateKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
  if (!privateKey || !AUDIENCE_RE.test(audience ?? '') || batch?.src !== 'gs' || !metricBatchOk(batch, nowMs)) return null;
  const body = enc.encode(JSON.stringify(batch));
  if (body.length > METRICS_MAX_BYTES) return null;
  const sig = new Uint8Array(await subtle.sign({ name: 'Ed25519' }, privateKey, signedBytes(body, /** @type {string} */ (audience))));
  return { body, sig: _b64url.encode(sig) };
}

/**
 * The service's half: the batch, when its signature over this `audience` holds and it is a game server's batch for a
 * minute neither old nor ahead - or `{ error }`: gs-closed (no key or no audience here), gs-shape, gs-signature.
 * Never throws.
 * @param {Uint8Array} body @param {unknown} sig64 @param {CryptoKey|null} publicKey
 * @param {{ subtle: SubtleCrypto, nowMs: number, audience?: string | null }} env
 */
export async function openGsMetrics(body, sig64, publicKey, { subtle, nowMs, audience = GS_GRANT_AUDIENCE_LIVE }) {
  if (!publicKey || !AUDIENCE_RE.test(audience ?? '')) return { error: 'gs-closed' };
  if (!(body instanceof Uint8Array) || !body.length || body.length > METRICS_MAX_BYTES) return { error: 'gs-shape' };
  const sig = typeof sig64 === 'string' ? _b64url.decode(sig64) : null;
  if (!sig || sig.length !== SIG_BYTES) return { error: 'gs-signature' };
  let good = false;
  try {
    good = await subtle.verify({ name: 'Ed25519' }, publicKey, sig, signedBytes(body, /** @type {string} */ (audience)));
  } catch {
    good = false;
  }
  if (!good) return { error: 'gs-signature' };
  let batch = null;
  try {
    batch = JSON.parse(new TextDecoder().decode(body));
  } catch {
    return { error: 'gs-shape' };
  }
  if (batch?.src !== 'gs' || !metricBatchOk(batch, nowMs)) return { error: 'gs-shape' };
  return { ok: true, batch };
}
