// @ts-check
// The Ed25519 keys the owner signs with, as this copy reads them: a key's short id, and the trusted set by id.
//
// Both the loader (app/loader.cjs, which an installer alone can change) and the release checks
// (releaseSignature.cjs) read keys here, so the two never disagree on what a key or its id is. Pure: node:crypto only.
'use strict';

const crypto = require('node:crypto');

/** A raw Ed25519 public key in base64url: 32 bytes, 43 characters, no padding. */
const PUBLIC_KEY = /^[A-Za-z0-9_-]{43}$/;
/** A key's short id: 16 hex digits. */
const KEY_ID = /^[0-9a-f]{16}$/;
/** An Ed25519 signature is always 64 bytes. */
const SIGNATURE_BYTES = 64;

/** A key list or a signed file this copy cannot trust - `code` says which check it failed. */
class SigningKeyError extends Error {
  /** @param {string} code @param {string} message */
  constructor(code, message) {
    super(message);
    this.name = 'SigningKeyError';
    this.code = code;
  }
}

/**
 * The short id a signed file names its key by: the first 8 bytes of the raw public key's sha256, in hex.
 * @param {string} publicKey a raw Ed25519 public key, base64url
 * @returns {string} 16 hex digits
 */
function releaseKeyId(publicKey) {
  return crypto.createHash('sha256').update(Buffer.from(publicKey, 'base64url')).digest('hex').slice(0, 16);
}

/**
 * The keys this copy trusts, by id, each checked to be a whole Ed25519 public key.
 * @param {ReadonlyArray<{ name: string, publicKey: string, signsKeyLists?: boolean }>} keyList a key file's `keys`
 * @returns {Map<string, { name: string, key: crypto.KeyObject, signsKeyLists: boolean }>}
 */
function trustedKeysOf(keyList) {
  const byId = new Map();
  for (const entry of Array.isArray(keyList) ? keyList : []) {
    if (typeof entry?.publicKey !== 'string' || !PUBLIC_KEY.test(entry.publicKey)) {
      throw new SigningKeyError('key', `not an Ed25519 public key: ${entry?.name ?? '?'}`);
    }
    const key = crypto.createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: entry.publicKey }, format: 'jwk' });
    byId.set(releaseKeyId(entry.publicKey), {
      name: String(entry.name ?? ''),
      key,
      signsKeyLists: entry.signsKeyLists === true,
    });
  }
  return byId;
}

/**
 * Does `signature` sign `bytes` with the trusted key `keyId` names? Only ever true for a key in `keys`.
 * @param {Map<string, { key: crypto.KeyObject }>} keys trustedKeysOf's answer
 * @param {string} keyId the id the signed file names
 * @param {Buffer} bytes the signed bytes
 * @param {Buffer} signature
 * @returns {boolean}
 */
function signedBy(keys, keyId, bytes, signature) {
  const trusted = keys.get(keyId);
  if (!trusted || signature.length !== SIGNATURE_BYTES) return false;
  return crypto.verify(null, bytes, trusted.key, signature);
}

/**
 * The public half of an Ed25519 private key, in the base64url form the key files hold.
 * @param {crypto.KeyObject} privateKey
 * @returns {string}
 */
function publicKeyOf(privateKey) {
  if (privateKey.asymmetricKeyType !== 'ed25519') throw new SigningKeyError('key', 'the signing key is not an Ed25519 key');
  return String(crypto.createPublicKey(privateKey).export({ format: 'jwk' }).x);
}

module.exports = { PUBLIC_KEY, KEY_ID, SigningKeyError, releaseKeyId, trustedKeysOf, signedBy, publicKeyOf };
