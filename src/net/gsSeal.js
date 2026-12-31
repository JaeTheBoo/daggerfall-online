// @ts-check
// The seal the game server puts on what it asks of the relay: an HMAC under GS_PASS_KEY (src/net/gsPass.js), which only
// the two of them hold. Each kind of ask names a domain, which the seal covers first, so no other HMAC under the key
// reads as an ask of that kind. An ask names its time, and one too far from the relay's is refused. Pure: both hold it.

/** The version every ask names. */
export const GS_ASK_V = 1;

const enc = new TextEncoder();
const dec = new TextDecoder();

/** The bytes a seal covers: the domain, then the body. @param {string} domain @param {Uint8Array} body */
function covered(domain, body) {
  const head = enc.encode(domain);
  const out = new Uint8Array(head.length + body.length);
  out.set(head);
  out.set(body, head.length);
  return out;
}

/**
 * The seal of `body` under `key` (importGsPassKey), as 64 hex digits.
 * @param {CryptoKey} key @param {string} domain @param {Uint8Array} body
 */
export async function gsSeal(key, domain, body, subtle = globalThis.crypto.subtle) {
  const sig = new Uint8Array(await subtle.sign('HMAC', key, covered(domain, body)));
  return Array.from(sig, (byte) => byte.toString(16).padStart(2, '0')).join('');
}

/**
 * Whether `sig` is the seal of `body` under `key`. Never throws.
 * @param {CryptoKey | null} key @param {string} domain @param {Uint8Array} body @param {unknown} sig
 */
export async function gsSealHolds(key, domain, body, sig, subtle = globalThis.crypto.subtle) {
  if (!key || typeof sig !== 'string' || !/^[0-9a-f]{64}$/.test(sig)) return false;
  const bytes = Uint8Array.from({ length: 32 }, (_, i) => parseInt(sig.slice(i * 2, i * 2 + 2), 16));
  try {
    return await subtle.verify('HMAC', key, bytes, covered(domain, body));
  } catch {
    return false;
  }
}

/**
 * An ask of `fields` at `nowMs` as its body, and the body's seal.
 * @param {CryptoKey} key @param {string} domain @param {Record<string, unknown>} fields @param {number} nowMs
 */
export async function sealGsAsk(key, domain, fields, nowMs, subtle = globalThis.crypto.subtle) {
  const body = enc.encode(JSON.stringify({ v: GS_ASK_V, at: nowMs, ...fields }));
  return { body, sig: await gsSeal(key, domain, body, subtle) };
}

/**
 * The ask in `body` when its seal holds, `valid` answers that it is one, and its time stands within `staleMs` of
 * `nowMs`; else null. Never throws.
 * @param {CryptoKey | null} key @param {string} domain @param {Uint8Array} body @param {unknown} sig
 * @param {{ nowMs: number, staleMs: number, valid: (ask: any) => boolean }} law
 */
export async function openGsAsk(key, domain, body, sig, { nowMs, staleMs, valid }, subtle = globalThis.crypto.subtle) {
  if (!(await gsSealHolds(key, domain, body, sig, subtle))) return null;
  try {
    const ask = JSON.parse(dec.decode(body));
    return valid(ask) && Math.abs(nowMs - ask.at) <= staleMs ? ask : null;
  } catch {
    return null;
  }
}
