// A software authenticator for the passkey pins: it makes a credential and answers a ceremony the way a browser's
// own authenticator does, in the three kinds of key the service takes.
import { COSE_ES256, COSE_EDDSA, COSE_RS256, FLAG_PRESENT, FLAG_VERIFIED, FLAG_ATTESTED } from '../server-account/src/webauthn.js';

const { subtle } = globalThis.crypto;
const utf8 = (text) => new TextEncoder().encode(text);
export const b64u = (bytes) => Buffer.from(bytes).toString('base64url');
export const unb64u = (text) => new Uint8Array(Buffer.from(text, 'base64url'));

const joined = (...parts) => {
  const out = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of parts) {
    out.set(part, at);
    at += part.length;
  }
  return out;
};

const head = (major, count) => {
  if (count < 24) return Uint8Array.of((major << 5) | count);
  if (count < 256) return Uint8Array.of((major << 5) | 24, count);
  if (count < 65536) return Uint8Array.of((major << 5) | 25, count >> 8, count & 255);
  return Uint8Array.of((major << 5) | 26, count >>> 24, (count >> 16) & 255, (count >> 8) & 255, count & 255);
};

/** CBOR, the little of it an authenticator writes. */
export function cbor(value) {
  if (typeof value === 'number') return value >= 0 ? head(0, value) : head(1, -1 - value);
  if (typeof value === 'string') return joined(head(3, utf8(value).length), utf8(value));
  if (value instanceof Uint8Array) return joined(head(2, value.length), value);
  if (Array.isArray(value)) return joined(head(4, value.length), ...value.map(cbor));
  if (value instanceof Map) return joined(head(5, value.size), ...[...value].flatMap(([key, item]) => [cbor(key), cbor(item)]));
  if (value === null) return Uint8Array.of(0xf6);
  if (typeof value === 'boolean') return Uint8Array.of(value ? 0xf5 : 0xf4);
  throw new TypeError('not CBOR the rig writes');
}

/** Two bare numbers as ASN.1, the form an authenticator signs in. */
export function rawToDer(raw) {
  const half = raw.length / 2;
  const int = (bytes) => {
    let from = 0;
    while (from < bytes.length - 1 && bytes[from] === 0) from++;
    const body = bytes[from] & 0x80 ? joined(Uint8Array.of(0), bytes.subarray(from)) : bytes.subarray(from);
    return joined(Uint8Array.of(0x02, body.length), body);
  };
  const body = joined(int(raw.subarray(0, half)), int(raw.subarray(half)));
  return joined(Uint8Array.of(0x30, body.length), body);
}

const KINDS = {
  [COSE_ES256]: { make: { name: 'ECDSA', namedCurve: 'P-256' }, sign: { name: 'ECDSA', hash: 'SHA-256' } },
  [COSE_EDDSA]: { make: { name: 'Ed25519' }, sign: { name: 'Ed25519' } },
  [COSE_RS256]: { make: { name: 'RSASSA-PKCS1-v1_5', modulusLength: 2048, publicExponent: Uint8Array.of(1, 0, 1), hash: 'SHA-256' }, sign: { name: 'RSASSA-PKCS1-v1_5' } },
};

async function coseOf(alg, publicKey) {
  const jwk = await subtle.exportKey('jwk', publicKey);
  if (alg === COSE_ES256) return new Map([[1, 2], [3, alg], [-1, 1], [-2, unb64u(jwk.x)], [-3, unb64u(jwk.y)]]);
  if (alg === COSE_EDDSA) return new Map([[1, 1], [3, alg], [-1, 6], [-2, unb64u(jwk.x)]]);
  return new Map([[1, 3], [3, alg], [-1, unb64u(jwk.n)], [-2, unb64u(jwk.e)]]);
}

/**
 * A new authenticator holding one credential for `rpId`. `attest(challenge, origin)` answers a registration,
 * `assert(challenge, origin, { userHandle })` a sign-in; `count` is its signature counter, 0 for one that never counts.
 */
export async function softAuthenticator({ rpId, alg = COSE_ES256, counts = false } = {}) {
  const pair = await subtle.generateKey(KINDS[alg].make, true, ['sign', 'verify']);
  const credentialId = globalThis.crypto.getRandomValues(new Uint8Array(32));
  const rpIdHash = new Uint8Array(await subtle.digest('SHA-256', utf8(rpId)));
  const state = { count: 0 };
  const authData = async (flags, attested) => {
    if (counts) state.count += 1;
    const tail = attested
      ? joined(new Uint8Array(16), Uint8Array.of(credentialId.length >> 8, credentialId.length & 255), credentialId, cbor(await coseOf(alg, pair.publicKey)))
      : new Uint8Array(0);
    const count = state.count;
    return joined(rpIdHash, Uint8Array.of(flags, count >>> 24, (count >> 16) & 255, (count >> 8) & 255, count & 255), tail);
  };
  const clientData = (type, challenge, origin, extra = {}) => utf8(JSON.stringify({ type, challenge, origin, crossOrigin: false, ...extra }));
  return {
    id: b64u(credentialId),
    state,
    async attest(challenge, origin, { flags = FLAG_PRESENT | FLAG_VERIFIED | FLAG_ATTESTED, extra = {} } = {}) {
      const data = await authData(flags, true);
      const attestation = cbor(new Map([['fmt', 'none'], ['attStmt', new Map()], ['authData', data]]));
      return { clientData: b64u(clientData('webauthn.create', challenge, origin, extra)), attestation: b64u(attestation) };
    },
    async assert(challenge, origin, { flags = FLAG_PRESENT | FLAG_VERIFIED, userHandle = null, type = 'webauthn.get' } = {}) {
      const data = await authData(flags, false);
      const client = clientData(type, challenge, origin);
      const signed = joined(data, new Uint8Array(await subtle.digest('SHA-256', client)));
      const raw = new Uint8Array(await subtle.sign(KINDS[alg].sign, pair.privateKey, signed));
      return {
        id: b64u(credentialId),
        clientData: b64u(client),
        authData: b64u(data),
        signature: b64u(alg === COSE_ES256 ? rawToDer(raw) : raw),
        ...(userHandle ? { userHandle: b64u(utf8(userHandle)) } : {}),
      };
    },
  };
}
