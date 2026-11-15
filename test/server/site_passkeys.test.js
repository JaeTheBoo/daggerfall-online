// Passkeys on the account service: WebAuthn's formats read and checked, a passkey added from a session, and a
// sign-in that names no account first. The authenticator is the rig's own (test/passkeyRig.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { softAuthenticator, cbor, rawToDer, b64u, unb64u } from '../passkeyRig.mjs';
import {
  readCbor, coseToJwk, readAuthData, attestedAuthData, readClientData, derToRaw, verifyAssertion,
  COSE_ES256, COSE_EDDSA, COSE_RS256, PASSKEY_ALGS, FLAG_PRESENT, FLAG_ATTESTED,
} from '../../server-account/src/webauthn.js';
import { passkeySite, sweepPasskeyChallenges, PASSKEY_MAX, PASSKEY_TTL_S, PASSKEY_RP_NAME } from '../../server-account/src/passkeys.js';
import {
  PASSKEYS_PATH, PASSKEY_ADD_START_PATH, PASSKEY_ADD_FINISH_PATH, PASSKEY_REMOVE_PATH, PASSKEY_LOGIN_START_PATH, PASSKEY_LOGIN_FINISH_PATH,
} from '../../src/net/sitePaths.js';

const { subtle } = globalThis.crypto;
const RP = 'play.example.test';
const ORIGIN = 'https://play.example.test';
const SITE = { PASSKEY_RP_ID: RP, PASSKEY_ORIGINS: `${ORIGIN}, https://www.example.test` };
const PASSWORD = 'a good long one';

/** Add `key` to the account behind `secret`; answers the finish call. */
async function add(stood, secret, key, { password = PASSWORD, label = 'Laptop', origin = ORIGIN } = {}) {
  const started = await stood.call(PASSKEY_ADD_START_PATH, { password }, secret);
  if (started.status !== 200) return started;
  return stood.call(PASSKEY_ADD_FINISH_PATH, { ...(await key.attest(started.body.challenge, origin)), label }, secret);
}

/** Sign in with `key`; answers the finish call. */
async function signIn(stood, key, how = {}) {
  const started = await stood.call(PASSKEY_LOGIN_START_PATH, {});
  if (started.status !== 200) return started;
  return stood.call(PASSKEY_LOGIN_FINISH_PATH, { ...(await key.assert(started.body.challenge, how.origin ?? ORIGIN, how)), label: 'a new device' });
}

test('WEBAUTHN the CBOR an authenticator writes is read, and nothing else is', () => {
  const value = new Map([[1, 2], [-7, 'text'], ['bytes', Uint8Array.of(1, 2, 3)], ['list', [0, 23, 24, 255, 256, 65536, -1, -257, true, false, null]], ['map', new Map([[1, new Map()]])]]);
  const read = readCbor(cbor(value));
  assert.equal(read.at, cbor(value).length);
  assert.equal(read.value.get(1), 2);
  assert.equal(read.value.get(-7), 'text');
  assert.deepEqual([...read.value.get('bytes')], [1, 2, 3]);
  assert.deepEqual(read.value.get('list'), [0, 23, 24, 255, 256, 65536, -1, -257, true, false, null]);
  assert.ok(read.value.get('map').get(1) instanceof Map);
  assert.equal(readCbor(Uint8Array.of(0xfb, 0, 0, 0, 0, 0, 0, 0, 0)), null, 'a float');
  assert.equal(readCbor(Uint8Array.of(0x5f, 0x41, 0, 0xff)), null, 'a length of no fixed size');
  assert.equal(readCbor(Uint8Array.of(0xc0, 0)), null, 'a tag');
  assert.equal(readCbor(Uint8Array.of(0x1b, 0, 0, 0, 0, 0, 0, 0, 1)), null, 'a 64-bit length');
  assert.equal(readCbor(Uint8Array.of(0x43, 1, 2)), null, 'cut short');
  assert.equal(readCbor(Uint8Array.of(0xa1, 0x41, 0, 0)), null, 'a key that is neither a number nor text');
  assert.equal(readCbor(new Uint8Array(0)), null);
  let deep = cbor(0);
  for (let i = 0; i < 10; i++) deep = Uint8Array.of(0x81, ...deep);
  assert.equal(readCbor(deep), null, 'nested past any passkey');
});

test('WEBAUTHN a signature in ASN.1 becomes two bare numbers', () => {
  const raw = new Uint8Array(64);
  raw[0] = 0x80;
  raw[31] = 7;
  raw[62] = 0xff;
  raw[63] = 1;
  assert.deepEqual([...derToRaw(rawToDer(raw))], [...raw], 'a high first bit and a short second number');
  const full = globalThis.crypto.getRandomValues(new Uint8Array(64));
  assert.deepEqual([...derToRaw(rawToDer(full))], [...full]);
  assert.equal(derToRaw(Uint8Array.of(0x30, 6, 2, 1, 1, 2, 1)), null);
  assert.equal(derToRaw(Uint8Array.of(0x31, 6, 2, 1, 1, 2, 1, 1)), null, 'not a sequence');
  assert.equal(derToRaw(Uint8Array.of(0x30, 7, 2, 1, 1, 2, 1, 1, 9)), null, 'bytes after the second number');
  assert.equal(derToRaw(Uint8Array.of(0x30, 6, 2, 1, 1, 3, 1, 1)), null, 'not an integer');
});

test('WEBAUTHN a COSE key is one of three kinds, or it is refused', () => {
  const x = new Uint8Array(32).fill(1);
  assert.equal(coseToJwk(new Map([[1, 2], [3, COSE_ES256], [-1, 1], [-2, x], [-3, x]])).jwk.crv, 'P-256');
  assert.equal(coseToJwk(new Map([[1, 1], [3, COSE_EDDSA], [-1, 6], [-2, x]])).jwk.crv, 'Ed25519');
  assert.equal(coseToJwk(new Map([[1, 3], [3, COSE_RS256], [-1, new Uint8Array(256).fill(9)], [-2, Uint8Array.of(1, 0, 1)]])).jwk.kty, 'RSA');
  assert.equal(coseToJwk(new Map([[1, 2], [3, COSE_ES256], [-1, 2], [-2, x], [-3, x]])), null, 'another curve');
  assert.equal(coseToJwk(new Map([[1, 2], [3, -35], [-1, 1], [-2, x], [-3, x]])), null, 'another algorithm');
  assert.equal(coseToJwk(new Map([[1, 2], [3, COSE_ES256], [-1, 1], [-2, x.subarray(1)], [-3, x]])), null, 'a short coordinate');
  assert.equal(coseToJwk(new Map([[1, 3], [3, COSE_RS256], [-1, new Uint8Array(128).fill(9)], [-2, Uint8Array.of(1, 0, 1)]])), null, 'a 1024-bit key');
  assert.equal(coseToJwk({}), null);
  assert.deepEqual([...PASSKEY_ALGS], [COSE_ES256, COSE_EDDSA, COSE_RS256]);
});

test('WEBAUTHN authenticator data and client data are taken apart', async () => {
  const key = await softAuthenticator({ rpId: RP });
  const made = await key.attest('Y2hhbGxlbmdl', ORIGIN);
  const data = attestedAuthData(unb64u(made.attestation));
  const read = readAuthData(data);
  assert.equal(b64u(read.credentialId), key.id);
  assert.ok(read.flags & FLAG_ATTESTED);
  assert.ok(coseToJwk(read.cose));
  assert.deepEqual([...read.rpIdHash], [...new Uint8Array(await subtle.digest('SHA-256', new TextEncoder().encode(RP)))]);
  assert.equal(readAuthData(data.subarray(0, 36)), null);
  assert.equal(readAuthData(data.subarray(0, 60)), null, 'a credential cut short');
  assert.equal(attestedAuthData(cbor(new Map([['fmt', 'none']]))), null);
  assert.equal(attestedAuthData(Uint8Array.of(1)), null);
  assert.deepEqual(readClientData(unb64u(made.clientData)), { type: 'webauthn.create', challenge: 'Y2hhbGxlbmdl', origin: ORIGIN, crossOrigin: false });
  assert.equal(readClientData(new TextEncoder().encode('{"type":"x"}')), null);
  assert.equal(readClientData(Uint8Array.of(0xff, 0xfe)), null);
});

test('WEBAUTHN a signature holds for its own ceremony alone, in each kind of key', async () => {
  for (const alg of PASSKEY_ALGS) {
    const key = await softAuthenticator({ rpId: RP, alg });
    const made = await key.attest('YQ', ORIGIN);
    const credential = coseToJwk(readAuthData(attestedAuthData(unb64u(made.attestation))).cose);
    assert.equal(credential.alg, alg);
    const said = await key.assert('Yg', ORIGIN);
    const [authData, clientData, signature] = [unb64u(said.authData), unb64u(said.clientData), unb64u(said.signature)];
    assert.equal(await verifyAssertion(credential, authData, clientData, signature, subtle), true, `alg ${alg}`);
    const other = unb64u((await key.assert('Yw', ORIGIN)).clientData);
    assert.equal(await verifyAssertion(credential, authData, other, signature, subtle), false, 'another challenge');
    const flipped = Uint8Array.from(authData);
    flipped[32] ^= 4;
    assert.equal(await verifyAssertion(credential, flipped, clientData, signature, subtle), false, 'a flag changed');
    assert.equal(await verifyAssertion({ alg: 99, jwk: credential.jwk }, authData, clientData, signature, subtle), false);
    assert.equal(await verifyAssertion({ alg, jwk: { kty: 'nope' } }, authData, clientData, signature, subtle), false);
  }
});

test('PASSKEY the service takes none until it is told its site', async () => {
  assert.equal(passkeySite({}), null);
  assert.equal(passkeySite({ PASSKEY_RP_ID: RP }), null, 'a name and no origin');
  assert.deepEqual(passkeySite(SITE), { id: RP, origins: [ORIGIN, 'https://www.example.test'] });
  const stood = await standService();
  const who = await stood.registered('Keyless');
  assert.deepEqual((await stood.call(PASSKEYS_PATH, {}, who.secret)).body, { on: false, passkeys: [] });
  assert.deepEqual(await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret), { status: 404, body: { error: 'passkeys-off' } });
  assert.equal((await stood.call(PASSKEY_LOGIN_START_PATH, {})).status, 404);
  assert.equal((await stood.call(PASSKEY_LOGIN_FINISH_PATH, { id: 'x' })).status, 404);
  assert.equal((await stood.call(PASSKEYS_PATH, {})).status, 401);
});

test('PASSKEY an account adds one behind its password, and it is listed', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Keyed');
  assert.equal((await stood.call(PASSKEY_ADD_START_PATH, { password: 'not it at all' }, who.secret)).status, 401);
  assert.equal((await stood.call(PASSKEY_ADD_START_PATH, {}, who.secret)).body.error, 'bad-login');
  const started = (await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret)).body;
  assert.deepEqual(started.rp, { id: RP, name: PASSKEY_RP_NAME });
  assert.equal(new TextDecoder().decode(unb64u(started.user.id)), who.id);
  assert.equal(started.user.name, 'Keyed');
  assert.deepEqual(started.algs, [...PASSKEY_ALGS]);
  assert.deepEqual(started.exclude, []);
  assert.equal(started.timeout, PASSKEY_TTL_S * 1000);
  assert.equal(unb64u(started.challenge).length, 32);

  const key = await softAuthenticator({ rpId: RP });
  const answer = await key.attest(started.challenge, ORIGIN);
  const kept = await stood.call(PASSKEY_ADD_FINISH_PATH, { ...answer, label: '  Laptop  ' }, who.secret);
  assert.equal(kept.status, 200);
  assert.equal(kept.body.passkey.id, key.id);
  assert.equal(kept.body.passkey.label, 'Laptop');
  assert.equal((await stood.call(PASSKEY_ADD_FINISH_PATH, answer, who.secret)).body.error, 'bad-passkey', 'a challenge is spent by its answer');
  const listed = (await stood.call(PASSKEYS_PATH, {}, who.secret)).body;
  assert.equal(listed.on, true);
  assert.deepEqual(listed.passkeys.map((row) => [row.id, row.label, row.lastUsed]), [[key.id, 'Laptop', null]]);
  assert.deepEqual((await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret)).body.exclude, [key.id]);
  assert.equal((await add(stood, who.secret, key)).body.error, 'passkey-taken', 'one credential, one row');
  const stored = stood.env.DB._raw.prepare('SELECT public_key, alg FROM passkeys WHERE id = ?').get(key.id);
  assert.equal(stored.alg, COSE_ES256);
  assert.equal(JSON.parse(stored.public_key).d, undefined, 'only the public key is kept');
});

test('PASSKEY an answer that is not this ceremony\'s adds nothing', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Careful');
  const other = await stood.registered('Otherone');
  const key = await softAuthenticator({ rpId: RP });
  assert.equal((await add(stood, who.secret, key, { origin: 'https://evil.example' })).body.error, 'bad-passkey', 'another origin');
  assert.equal((await add(stood, who.secret, await softAuthenticator({ rpId: 'evil.example' }))).body.error, 'bad-passkey', 'another site\'s credential');

  const started = (await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret)).body;
  const answer = await key.attest(started.challenge, ORIGIN);
  assert.equal((await stood.call(PASSKEY_ADD_FINISH_PATH, answer, other.secret)).body.error, 'bad-passkey', 'another account\'s challenge');
  assert.equal((await stood.call(PASSKEY_ADD_FINISH_PATH, answer, who.secret)).status, 200, 'and it is still good for its own');

  const again = (await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret)).body;
  const key2 = await softAuthenticator({ rpId: RP });
  assert.equal((await stood.call(PASSKEY_ADD_FINISH_PATH, await key2.attest(again.challenge, ORIGIN, { extra: { crossOrigin: true } }), who.secret)).body.error, 'bad-passkey', 'from a frame of another site');
  const third = (await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret)).body;
  assert.equal((await stood.call(PASSKEY_ADD_FINISH_PATH, await key2.attest(third.challenge, ORIGIN, { flags: FLAG_ATTESTED }), who.secret)).body.error, 'bad-passkey', 'nobody present');
  const fourth = (await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret)).body;
  stood.env.DB._raw.prepare('UPDATE passkey_challenges SET expires_at = 1').run();
  assert.equal((await stood.call(PASSKEY_ADD_FINISH_PATH, await key2.attest(fourth.challenge, ORIGIN), who.secret)).body.error, 'bad-passkey', 'a lapsed challenge');
  assert.ok((await sweepPasskeyChallenges(stood.env.DB, 2, 100)) >= 1);
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM passkeys').get().n, 1);
});

test('PASSKEY a passkey signs its account in without naming it, in each kind of key', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Signer');
  for (const alg of PASSKEY_ALGS) {
    const key = await softAuthenticator({ rpId: RP, alg });
    assert.equal((await add(stood, who.secret, key)).status, 200, `alg ${alg} is added`);
    const session = await signIn(stood, key, { userHandle: who.id });
    assert.equal(session.status, 200, `alg ${alg} signs in`);
    assert.equal(session.body.id, who.id);
    assert.equal(session.body.name, 'Signer');
    assert.equal(session.body.kind, 'linked');
    assert.equal((await stood.call('/v1/auth/session', {}, session.body.secret)).status, 200);
    assert.equal(stood.env.DB._raw.prepare('SELECT device_label FROM sessions WHERE id = ?').get(session.body.sessionId).device_label, 'a new device');
  }
  const used = stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM passkeys WHERE last_used IS NOT NULL').get().n;
  assert.equal(used, PASSKEY_ALGS.length);
});

test('PASSKEY a sign-in that is not the credential\'s own is refused in one word', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Guarded');
  const key = await softAuthenticator({ rpId: RP });
  await add(stood, who.secret, key);
  const refused = { status: 401, body: { error: 'bad-passkey' } };

  assert.deepEqual(await signIn(stood, await softAuthenticator({ rpId: RP })), refused, 'a credential nobody added');
  assert.deepEqual(await signIn(stood, key, { origin: 'https://evil.example' }), refused);
  assert.deepEqual(await signIn(stood, key, { userHandle: 'somebody-else' }), refused);
  assert.deepEqual(await signIn(stood, key, { type: 'webauthn.create' }), refused);
  assert.deepEqual(await signIn(stood, key, { flags: 0 }), refused, 'nobody present');

  const started = (await stood.call(PASSKEY_LOGIN_START_PATH, {})).body;
  const answer = await key.assert(started.challenge, ORIGIN);
  const forged = { ...answer, signature: b64u(unb64u(answer.signature).reverse()) };
  assert.deepEqual(await stood.call(PASSKEY_LOGIN_FINISH_PATH, forged), refused);
  assert.deepEqual(await stood.call(PASSKEY_LOGIN_FINISH_PATH, answer), refused, 'the forgery spent the challenge');

  const fresh = (await stood.call(PASSKEY_LOGIN_START_PATH, {})).body;
  const good = await key.assert(fresh.challenge, ORIGIN);
  assert.equal((await stood.call(PASSKEY_LOGIN_FINISH_PATH, good)).status, 200);
  assert.deepEqual(await stood.call(PASSKEY_LOGIN_FINISH_PATH, good), refused, 'an answer opens one session');
  const mine = (await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret)).body;
  assert.deepEqual(await stood.call(PASSKEY_LOGIN_FINISH_PATH, await key.assert(mine.challenge, ORIGIN)), refused, 'a challenge for adding signs nobody in');
});

test('PASSKEY a counter that does not rise is a copy answering', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Counted');
  const key = await softAuthenticator({ rpId: RP, counts: true });
  await add(stood, who.secret, key);
  assert.equal((await signIn(stood, key)).status, 200);
  assert.equal(stood.env.DB._raw.prepare('SELECT sign_count FROM passkeys WHERE id = ?').get(key.id).sign_count, 2);
  key.state.count = 0;
  assert.equal((await signIn(stood, key)).status, 401, 'an older count');
  key.state.count = 5;
  assert.equal((await signIn(stood, key)).status, 200);
});

test('PASSKEY a guest holds one without a password, and a banned account is told its ban', async () => {
  const stood = await standService(SITE);
  const guest = await stood.guest();
  const key = await softAuthenticator({ rpId: RP });
  assert.equal((await add(stood, guest.secret, key, { password: undefined })).status, 200);
  const session = await signIn(stood, key);
  assert.equal(session.body.id, guest.id);
  assert.equal(session.body.kind, 'guest');

  stood.env.DB._raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE id = ?').run(Math.floor(Date.now() / 1000) + 3600, 'testing', guest.id);
  const banned = await signIn(stood, key);
  assert.equal(banned.status, 403);
  assert.equal(banned.body.error, 'banned');
  assert.equal(banned.body.reason, 'testing');
  assert.ok(banned.body.until > 0);
});

test('PASSKEY an account removes its own, and holds no more than its share', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Holder');
  const other = await stood.registered('Neighbour');
  const keys = [];
  for (let i = 0; i < PASSKEY_MAX; i++) {
    keys.push(await softAuthenticator({ rpId: RP, alg: COSE_EDDSA }));
    assert.equal((await add(stood, who.secret, keys[i], { label: `Key ${i}` })).status, 200);
  }
  assert.deepEqual(await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret), { status: 400, body: { error: 'passkeys-full' } });
  assert.deepEqual((await stood.call(PASSKEY_REMOVE_PATH, { id: keys[0].id }, other.secret)).body, { removed: 0 }, 'not another account\'s');
  assert.deepEqual((await stood.call(PASSKEY_REMOVE_PATH, { id: keys[0].id }, who.secret)).body, { removed: 1 });
  assert.equal((await stood.call(PASSKEY_REMOVE_PATH, { id: 7 }, who.secret)).status, 401);
  assert.equal((await signIn(stood, keys[0])).status, 401, 'a removed passkey opens nothing');
  assert.equal((await signIn(stood, keys[1])).status, 200);
  assert.equal((await stood.call(PASSKEYS_PATH, {}, who.secret)).body.passkeys.length, PASSKEY_MAX - 1);
});
