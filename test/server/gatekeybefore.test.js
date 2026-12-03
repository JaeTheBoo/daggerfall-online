// Live's relay left Cloudflare with a new gate key, and Cloudflare's private half cannot be read back. Players hold
// receipts signed with the old one for up to their own week or month, so the account service checks a signature its
// gate key refuses with the key before it (GATE_PUBLIC_KEY_BEFORE, signing.js gateKeysSubtle), and with no other.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { gateKeysSubtle, gatePublicKey, _resetKeyForTests } from '../../server-account/src/signing.js';
import { mintReceipt, verifyReceipt } from '../../src/net/gate/gateReceipt.js';
import { realmAccountToml, LIVE_GATE_KEY_BEFORE } from '../../infra/realm/realmConfigs.mjs';

const subtle = globalThis.crypto.subtle;
const nowS = 1_800_000_000;
const base64url = (/** @type {ArrayBuffer} */ bytes) => Buffer.from(bytes).toString('base64url');

/** A relay's Ed25519 key pair, its public half as the service reads it from its config. */
async function relayKeys() {
  const pair = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']));
  return { privateKey: pair.privateKey, publicText: base64url(await subtle.exportKey('raw', pair.publicKey)) };
}
const receiptOf = (/** @type {CryptoKey} */ privateKey) =>
  mintReceipt({ d: 20_000, b: 'ruhn', s: 'acct-0001', c: 7, x: 'dealt', l: 12 }, privateKey, { subtle, nowS });

test("with no key before, the request's subtle is the platform's own", async () => {
  _resetKeyForTests();
  const now = await relayKeys();
  assert.equal(gateKeysSubtle({ GATE_PUBLIC_KEY: now.publicText }, subtle), subtle);
});

test("a receipt the old relay signed is paid through the realm's gate key, and one no relay signed is not", async () => {
  _resetKeyForTests();
  const [now, before, stranger] = await Promise.all([relayKeys(), relayKeys(), relayKeys()]);
  const env = { GATE_PUBLIC_KEY: now.publicText, GATE_PUBLIC_KEY_BEFORE: before.publicText };
  const requestSubtle = gateKeysSubtle(env, subtle);
  const gateKey = /** @type {CryptoKey} */ (await gatePublicKey(env, subtle));
  const verdict = async (/** @type {CryptoKey} */ signer, /** @type {SubtleCrypto} */ withSubtle) =>
    (await verifyReceipt(await receiptOf(signer), gateKey, { subtle: withSubtle, nowS })).ok;
  assert.equal(await verdict(now.privateKey, requestSubtle), true, "the box's own");
  assert.equal(await verdict(before.privateKey, requestSubtle), true, "Cloudflare's, before the switch");
  assert.equal(await verdict(stranger.privateKey, requestSubtle), false, 'nobody\'s');
  assert.equal(await verdict(before.privateKey, subtle), false, "the platform's own subtle believes the realm's key alone");
  // a key that is not the gate key never falls back: an identity token is the identity key's alone
  const otherKey = await subtle.importKey('raw', Buffer.from(stranger.publicText, 'base64url'), { name: 'Ed25519' }, false, ['verify']);
  const data = new TextEncoder().encode('a token');
  const signedBefore = await subtle.sign({ name: 'Ed25519' }, before.privateKey, data);
  assert.equal(await requestSubtle.verify({ name: 'Ed25519' }, otherKey, signedBefore, data), false);
  // every other call is the platform's own
  assert.deepEqual(new Uint8Array(await requestSubtle.digest('SHA-256', data)), new Uint8Array(await subtle.digest('SHA-256', data)));
  _resetKeyForTests();
});

test("live's config carries Cloudflare's relay key as the key before, and the beta's none", () => {
  const cloudflare = readFileSync(new URL('../../server-account/wrangler.toml', import.meta.url), 'utf8');
  assert.match(LIVE_GATE_KEY_BEFORE, /^[A-Za-z0-9_-]{43}$/);
  assert.match(realmAccountToml(cloudflare, { realm: 'live' }), new RegExp(`^GATE_PUBLIC_KEY_BEFORE = "${LIVE_GATE_KEY_BEFORE}"$`, 'm'));
  assert.doesNotMatch(realmAccountToml(cloudflare, { realm: 'beta' }), /GATE_PUBLIC_KEY_BEFORE/);
  assert.match(readFileSync(new URL('../../server-account/src/index.js', import.meta.url), 'utf8'), /\n {4}const subtle = gateKeysSubtle\(env, crypto\.subtle\);/, "every route's subtle, waiting on nothing");
});
