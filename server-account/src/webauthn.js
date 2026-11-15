// @ts-check
// WebAuthn's own formats, read and checked: the CBOR an authenticator writes, the COSE key inside it, the
// authenticator data, the client data and a signature over the two. No database and no route: passkeys.js is the
// account's side. Attestation is not asked, so a statement about who made the authenticator is never read.

/** The COSE algorithms a passkey may sign with: ES256, EdDSA, RS256. */
export const COSE_ES256 = -7;
export const COSE_EDDSA = -8;
export const COSE_RS256 = -257;
export const PASSKEY_ALGS = Object.freeze([COSE_ES256, COSE_EDDSA, COSE_RS256]);

/** Authenticator data flags: a person was present, was verified, and a new credential rides the data. */
export const FLAG_PRESENT = 0x01;
export const FLAG_VERIFIED = 0x04;
export const FLAG_ATTESTED = 0x40;

const CBOR_DEPTH = 6;

/**
 * One CBOR item at `start`: `{ value, at }`, `at` the byte after it, or null for anything a passkey never writes
 * (a float, a tag, a length of no fixed size, a 64-bit length). A map is a Map, a byte string a Uint8Array.
 * @param {Uint8Array} bytes @param {number} [start] @param {number} [depth]
 * @returns {{ value: any, at: number }|null}
 */
export function readCbor(bytes, start = 0, depth = 0) {
  if (depth > CBOR_DEPTH || start >= bytes.length) return null;
  const major = bytes[start] >> 5;
  const info = bytes[start] & 31;
  let at = start + 1;
  let count = info;
  if (info >= 24) {
    const size = info === 24 ? 1 : info === 25 ? 2 : info === 26 ? 4 : 0;
    if (!size || at + size > bytes.length) return null;
    count = 0;
    for (let i = 0; i < size; i++) count = count * 256 + bytes[at + i];
    at += size;
  }
  if (major === 0) return { value: count, at };
  if (major === 1) return { value: -1 - count, at };
  if (major === 2 || major === 3) {
    if (at + count > bytes.length) return null;
    const slice = bytes.subarray(at, at + count);
    return { value: major === 2 ? slice : new TextDecoder().decode(slice), at: at + count };
  }
  if (major === 4 || major === 5) {
    if (count > 64) return null;
    const list = [];
    const map = new Map();
    for (let i = 0; i < count; i++) {
      const key = major === 5 ? readCbor(bytes, at, depth + 1) : null;
      if (major === 5 && (!key || (typeof key.value !== 'number' && typeof key.value !== 'string'))) return null;
      const item = readCbor(bytes, key ? key.at : at, depth + 1);
      if (!item) return null;
      if (key) map.set(key.value, item.value);
      else list.push(item.value);
      at = item.at;
    }
    return { value: major === 5 ? map : list, at };
  }
  if (major === 7 && info >= 20 && info <= 22) return { value: info === 20 ? false : info === 21 ? true : null, at };
  return null;
}

const base64Url = (/** @type {Uint8Array} */ bytes) => {
  let text = '';
  for (const byte of bytes) text += String.fromCharCode(byte);
  return btoa(text).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
};
const isBytes = (/** @type {any} */ value, /** @type {number} */ size) => value instanceof Uint8Array && (size ? value.length === size : value.length > 0);

/**
 * A COSE public key as `{ alg, jwk }`, or null for a key that is not one of the three kinds a passkey signs with.
 * @param {any} cose the key's CBOR map
 */
export function coseToJwk(cose) {
  if (!(cose instanceof Map)) return null;
  const kty = cose.get(1);
  const alg = cose.get(3);
  if (kty === 2 && alg === COSE_ES256 && cose.get(-1) === 1 && isBytes(cose.get(-2), 32) && isBytes(cose.get(-3), 32)) {
    return { alg, jwk: { kty: 'EC', crv: 'P-256', x: base64Url(cose.get(-2)), y: base64Url(cose.get(-3)) } };
  }
  if (kty === 1 && alg === COSE_EDDSA && cose.get(-1) === 6 && isBytes(cose.get(-2), 32)) {
    return { alg, jwk: { kty: 'OKP', crv: 'Ed25519', x: base64Url(cose.get(-2)) } };
  }
  if (kty === 3 && alg === COSE_RS256 && isBytes(cose.get(-1), 0) && cose.get(-1).length >= 256 && isBytes(cose.get(-2), 0)) {
    return { alg, jwk: { kty: 'RSA', n: base64Url(cose.get(-1)), e: base64Url(cose.get(-2)) } };
  }
  return null;
}

/**
 * Authenticator data taken apart: `{ rpIdHash, flags, signCount }`, and for data that carries a new credential its
 * `credentialId` and `cose` key. Null for data too short, or whose credential cannot be read.
 * @param {Uint8Array} data
 */
export function readAuthData(data) {
  if (!(data instanceof Uint8Array) || data.length < 37) return null;
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const flags = data[32];
  /** @type {{ rpIdHash: Uint8Array, flags: number, signCount: number, credentialId?: Uint8Array, cose?: any }} */
  const read = { rpIdHash: data.subarray(0, 32), flags, signCount: view.getUint32(33) };
  if (!(flags & FLAG_ATTESTED)) return read;
  if (data.length < 55) return null;
  const idSize = view.getUint16(53);
  if (idSize < 1 || idSize > 1023 || data.length < 55 + idSize) return null;
  const key = readCbor(data, 55 + idSize);
  if (!key) return null;
  read.credentialId = data.subarray(55, 55 + idSize);
  read.cose = key.value;
  return read;
}

/**
 * An attestation object's authenticator data, or null. The statement beside it is not read.
 * @param {Uint8Array} bytes
 */
export function attestedAuthData(bytes) {
  const read = readCbor(bytes);
  const data = read?.value instanceof Map ? read.value.get('authData') : null;
  return data instanceof Uint8Array ? data : null;
}

/**
 * Client data as `{ type, challenge, origin, crossOrigin }`, or null for bytes that are not its JSON.
 * @param {Uint8Array} bytes
 */
export function readClientData(bytes) {
  try {
    const data = JSON.parse(new TextDecoder('utf-8', { fatal: true }).decode(bytes));
    if (!data || typeof data.type !== 'string' || typeof data.challenge !== 'string' || typeof data.origin !== 'string') return null;
    return { type: data.type, challenge: data.challenge, origin: data.origin, crossOrigin: data.crossOrigin === true };
  } catch {
    return null;
  }
}

/**
 * An ECDSA signature from its ASN.1 form to the two bare numbers WebCrypto reads, each `size` bytes. Null for
 * anything that is not two integers in a sequence.
 * @param {Uint8Array} der @param {number} [size]
 */
export function derToRaw(der, size = 32) {
  if (der.length < 8 || der[0] !== 0x30) return null;
  let at = der[1] & 0x80 ? 2 + (der[1] & 0x7f) : 2;
  const raw = new Uint8Array(size * 2);
  for (let part = 0; part < 2; part++) {
    if (der[at] !== 0x02) return null;
    const length = der[at + 1];
    let from = at + 2;
    let end = from + length;
    if (length < 1 || length > size + 1 || end > der.length) return null;
    while (from < end - 1 && der[from] === 0) from++;
    if (end - from > size) return null;
    raw.set(der.subarray(from, end), part * size + size - (end - from));
    at = end;
  }
  return at === der.length ? raw : null;
}

const VERIFY = /** @type {Record<number, { key: any, sign: any }>} */ ({
  [COSE_ES256]: { key: { name: 'ECDSA', namedCurve: 'P-256' }, sign: { name: 'ECDSA', hash: 'SHA-256' } },
  [COSE_EDDSA]: { key: { name: 'Ed25519' }, sign: { name: 'Ed25519' } },
  [COSE_RS256]: { key: { name: 'RSASSA-PKCS1-v1_5', hash: 'SHA-256' }, sign: { name: 'RSASSA-PKCS1-v1_5' } },
});

/**
 * Whether `signature` is the credential's over this ceremony: the authenticator data, then the hash of the client
 * data. A key or a signature that cannot be read is a signature that does not hold.
 * @param {{ alg: number, jwk: any }} credential @param {Uint8Array} authData @param {Uint8Array} clientData
 * @param {Uint8Array} signature @param {SubtleCrypto} subtle
 */
export async function verifyAssertion(credential, authData, clientData, signature, subtle) {
  const how = VERIFY[credential?.alg];
  if (!how) return false;
  try {
    const key = await subtle.importKey('jwk', credential.jwk, how.key, false, ['verify']);
    const hash = new Uint8Array(await subtle.digest('SHA-256', clientData));
    const signed = new Uint8Array(authData.length + hash.length);
    signed.set(authData);
    signed.set(hash, authData.length);
    const bare = credential.alg === COSE_ES256 ? derToRaw(signature) : signature;
    return !!bare && (await subtle.verify(how.sign, key, bare, signed));
  } catch {
    return false;
  }
}
