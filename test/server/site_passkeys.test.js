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
import { LOGIN_MAX, register } from '../../server-account/src/accounts.js';
import { siteAfterRecover, siteAfterRegister, recoveryClearing, registerClearing } from '../../server-account/src/site.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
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

test('PASSKEY the service takes none until it is told its site', async (t) => {
  t.mock.method(console, 'warn', () => {});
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

test('PASSKEY a guest adds none: a key left on a guest\'s row would open the account somebody registers on it', async () => {
  const stood = await standService(SITE);
  const guest = await stood.guest();
  const key = await softAuthenticator({ rpId: RP });
  assert.deepEqual(await stood.call(PASSKEY_ADD_START_PATH, {}, guest.secret), { status: 400, body: { error: 'not-registered' } });
  assert.deepEqual(await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, guest.secret), { status: 400, body: { error: 'not-registered' } });
  // nor does an answer to a challenge made for the row by other means add one
  const raw = stood.env.DB._raw;
  const challenge = globalThis.crypto.getRandomValues(new Uint8Array(32));
  raw.prepare("INSERT INTO passkey_challenges (id, kind, player_id, expires_at) VALUES (?, 'add', ?, 9999999999)").run(b64u(new Uint8Array(await subtle.digest('SHA-256', challenge))), guest.id);
  assert.deepEqual(await stood.call(PASSKEY_ADD_FINISH_PATH, { ...(await key.attest(b64u(challenge), ORIGIN)), label: 'x' }, guest.secret), { status: 400, body: { error: 'not-registered' } });
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM passkeys').get().n, 0);
  assert.equal(raw.prepare("SELECT COUNT(*) AS n FROM rate_limits WHERE key LIKE 'pkadd:%'").get().n, 0, 'and a guest\'s asks are not counted as tries');
});

test('PASSKEY registering a guest\'s row clears every way in the row held, in the registration\'s own write: nothing made on it as a guest\'s opens the named account', async (t) => {
  t.mock.method(console, 'error', () => {});
  const roles = { DISCORD_GUILD_ID: '900000000000000001', DISCORD_LINKED_ROLE: '900000000000000002', DISCORD_BOT_TOKEN: 'bot-token' };
  const stood = await standService({ ...SITE, ...roles, DEVICE_SIGN_IN: 'on' });
  const raw = stood.env.DB._raw;
  const guest = await stood.guest();
  const bystander = await stood.registered('Bystander');
  const mine = await softAuthenticator({ rpId: RP });
  assert.equal((await add(stood, bystander.secret, mine)).status, 200);
  // a planter left these on the row before anybody named it: a passkey, a challenge, an approved device code, a push
  // subscription, a Discord link. The row had no password to ask for.
  raw.prepare("INSERT INTO passkeys (id, player_id, public_key, alg, created_at) VALUES ('planted', ?, '{}', -7, 1)").run(guest.id);
  raw.prepare("INSERT INTO passkey_challenges (id, kind, player_id, expires_at) VALUES ('ch', 'add', ?, 9999999999)").run(guest.id);
  raw.prepare("INSERT INTO auth_device_codes (code_hash, device_hash, created_at, expires_at, player_id, approved_by, approved_at) VALUES ('c', 'd', 1, 9999999999, ?, 's', 1)").run(guest.id);
  raw.prepare("INSERT INTO push_subs (endpoint_hash, player_id, endpoint, p256dh, auth, made_at) VALUES ('e', ?, 'https://fcm.googleapis.com/x', 'k', 'a', 1)").run(guest.id);
  raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('313131313131', ?, 'planter_d', 1)").run(guest.id);
  const ways = ['passkeys', 'passkey_challenges', 'auth_device_codes', 'push_subs', 'discord_links'];
  const held = (id = guest.id) => ways.map((table) => raw.prepare(`SELECT COUNT(*) AS n FROM ${table} WHERE player_id = ?`).get(id).n);
  const sessions = (id = guest.id) => raw.prepare('SELECT id FROM sessions WHERE player_id = ? ORDER BY id').all(id).map((row) => row.id);
  const reads = async (secret) => (await stood.fetch('https://accounts.invalid/v1/account', { headers: { authorization: `Bearer ${secret}` } })).status;
  // and a second session on the guest's row: another device the row was opened on
  const second = (await stood.call('/v1/auth/session', { label: 'second device' }, guest.secret)).body;
  assert.equal(sessions().length, 2);

  // a registration whose clean-up cannot be written does not happen: the row is still a guest's, and holds what it held.
  // The statement fails as it runs, inside the write, after the row's own statement has run.
  const real = stood.env.DB.prepare.bind(stood.env.DB);
  stood.env.DB.prepare = (sql) => {
    const made = real(sql);
    if (sql.startsWith('DELETE FROM push_subs')) {
      made._result = () => {
        throw new Error('the write was refused');
      };
    }
    return made;
  };
  assert.equal((await stood.call('/v1/auth/register', { handle: 'Named', password: PASSWORD, ...ACCEPTED }, guest.secret)).status, 500);
  stood.env.DB.prepare = real;
  assert.deepEqual({ ...raw.prepare('SELECT handle, password FROM players WHERE id = ?').get(guest.id) }, { handle: null, password: null }, 'not named');
  assert.deepEqual([held(), sessions().length], [[1, 1, 1, 1, 1], 2], 'and nothing cleared');

  const role = [];
  const fetchWas = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    role.push([init.method, String(url)]);
    return new Response(null, { status: 204 });
  };
  let named;
  try {
    named = await stood.call('/v1/auth/register', { handle: 'Named', password: PASSWORD, ...ACCEPTED }, guest.secret);
  } finally {
    globalThis.fetch = fetchWas;
  }
  assert.equal(named.status, 200);
  assert.deepEqual(sessions(), [guest.sessionId], 'every session of the row but the one that registered is closed');
  assert.equal(await reads(second.secret), 401);
  assert.deepEqual(held(), [0, 0, 0, 0, 0]);
  assert.deepEqual(held(bystander.id), [1, 0, 0, 0, 0], 'nobody else\'s');
  assert.deepEqual(role.map(([method, url]) => [method, url.endsWith('/members/313131313131/roles/900000000000000002')]), [['DELETE', true]], 'and the role the link gave is taken back');
  // a registration that does not ask for a new secret leaves its session as it was: no secret is answered
  assert.equal('secret' in named.body, false);
  assert.equal(await reads(guest.secret), 200, 'the session that registered stands, on the secret it had');
  // a registration that is refused clears nothing
  const other = await stood.guest();
  raw.prepare("INSERT INTO passkeys (id, player_id, public_key, alg, created_at) VALUES ('kept', ?, '{}', -7, 1)").run(other.id);
  assert.equal((await stood.call('/v1/auth/register', { handle: 'Named', password: PASSWORD, rotate: true, ...ACCEPTED }, other.secret)).body.error, 'handle-taken');
  assert.equal(raw.prepare("SELECT COUNT(*) AS n FROM passkeys WHERE id = 'kept'").get().n, 1);
  assert.equal(await reads(other.secret), 200, 'nor is its secret replaced');
  // the statements stand on the password the registration wrote: on any other hash they clear nothing
  const clearing = registerClearing(stood.env.DB, 'no-session');
  clearing.took(await stood.env.DB.batch(clearing.statements(other.id, 'not-the-hash-the-row-holds')));
  assert.deepEqual([raw.prepare("SELECT COUNT(*) AS n FROM passkeys WHERE id = 'kept'").get().n, sessions(other.id).length, clearing.discordId()], [1, 1, null]);
  // a role that cannot be taken back stops nothing, and no link is no call
  await siteAfterRegister({ ...roles }, '313131313131', async () => { throw new Error('Discord is down'); });
  await siteAfterRegister({ ...roles }, null, async () => { throw new Error('never asked'); });
});

test('PASSKEY a registration that asks is given a new session secret: one copied off the device while it was a guest\'s opens nothing', async () => {
  const stood = await standService(SITE);
  const raw = stood.env.DB._raw;
  const guest = await stood.guest();
  // whoever had the device copied its secret before its owner registered: the same session, not a second one
  const copied = guest.secret;
  const before = raw.prepare('SELECT secret_hash FROM sessions WHERE id = ?').get(guest.sessionId).secret_hash;
  const named = await stood.call('/v1/auth/register', { handle: 'Turned', password: PASSWORD, set: true, rotate: true, ...ACCEPTED }, guest.secret);
  assert.equal(named.status, 200);
  assert.deepEqual(Object.keys(named.body).sort(), ['handle', 'recoveryCodes', 'secret']);
  assert.match(named.body.secret, /^[A-Za-z0-9_-]{20,}$/);
  assert.notEqual(named.body.secret, copied);
  const account = (secret) => stood.fetch('https://accounts.invalid/v1/account', { headers: { authorization: `Bearer ${secret}` } });
  assert.equal((await account(copied)).status, 401, 'the old secret opens nothing');
  assert.equal((await stood.call('/v1/auth/session', { label: 'kept' }, copied)).status, 401, 'and mints no session of its own');
  const mine = await account(named.body.secret);
  assert.deepEqual([mine.status, (await mine.json()).account.handle], [200, 'Turned'], 'the new one is the named account\'s');
  const row = raw.prepare('SELECT id, secret_hash FROM sessions WHERE player_id = ?').all(guest.id);
  assert.deepEqual(row.map((each) => each.id), [guest.sessionId], 'the same session, on a new secret');
  assert.notEqual(row[0].secret_hash, before);
  // `rotate` is the exact word: anything else is a registration that asks for nothing
  for (const [handle, rotate] of [['Asked1', 'true'], ['Asked2', 1], ['Asked3', false]]) {
    const plain = await stood.guest();
    const made = await stood.call('/v1/auth/register', { handle, password: PASSWORD, rotate, ...ACCEPTED }, plain.secret);
    assert.deepEqual([made.status, 'secret' in made.body], [200, false], handle);
    assert.equal((await account(plain.secret)).status, 200, `${handle}: the session is as it was`);
  }
  // a registration that loses to another of the same row is given no secret, and its session's is not replaced
  const twice = await stood.guest();
  const first = await stood.call('/v1/auth/register', { handle: 'Twice', password: PASSWORD, rotate: true, ...ACCEPTED }, twice.secret);
  const late = await stood.call('/v1/auth/register', { handle: 'TwiceMore', password: PASSWORD, rotate: true, ...ACCEPTED }, first.body.secret);
  assert.deepEqual([late.status, late.body], [400, { error: 'already-registered' }]);
  assert.equal((await account(first.body.secret)).status, 200);
  // and one that read the row as a guest's and wrote second: its write names nothing, so nothing rides with it
  const racer = await stood.guest();
  const asGuest = { ...raw.prepare('SELECT * FROM players WHERE id = ?').get(racer.id) };
  assert.equal((await stood.call('/v1/auth/register', { handle: 'Racer', password: PASSWORD, ...ACCEPTED }, racer.secret)).status, 200);
  raw.prepare("INSERT INTO passkeys (id, player_id, public_key, alg, created_at) VALUES ('racers', ?, '{}', -7, 1)").run(racer.id);
  const behind = new Proxy(stood.env.DB, {
    get(target, key) {
      if (key === 'prepare') return (sql) => (sql === 'SELECT * FROM players WHERE id = ?' ? { bind: () => ({ first: async () => asGuest }) } : target.prepare(sql));
      const value = Reflect.get(target, key);
      return typeof value === 'function' ? value.bind(target) : value;
    },
  });
  const ctx = { db: behind, subtle, rand: (bytes) => globalThis.crypto.getRandomValues(bytes), nowS: Math.floor(Date.now() / 1000) };
  const lost = await register(ctx, racer.id, { handle: 'RacerToo', password: PASSWORD, rotate: racer.sessionId, also: registerClearing(behind, 'no-session') });
  assert.deepEqual(lost, { error: 'already-registered' });
  assert.equal((await account(racer.secret)).status, 200, 'the session keeps its secret');
  assert.equal(raw.prepare("SELECT COUNT(*) AS n FROM passkeys WHERE id = 'racers'").get().n, 1, 'and the account keeps what it has added since');
  // a session that is closed by the time the row is named is given no secret: none was written
  const closed = await stood.guest();
  const unturned = await register({ ...ctx, db: stood.env.DB }, closed.id, { handle: 'Closed', password: PASSWORD, rotate: 'a-session-that-is-gone' });
  assert.deepEqual(Object.keys(unturned).sort(), ['handle', 'recoveryCode']);
  assert.equal((await account(closed.secret)).status, 200, 'and the row\'s other session is as it was');
});

test('PASSKEY a banned account is told its ban', async () => {
  const stood = await standService(SITE);
  const guest = await stood.registered('Barred');
  const key = await softAuthenticator({ rpId: RP });
  assert.equal((await add(stood, guest.secret, key)).status, 200);
  const session = await signIn(stood, key);
  assert.equal(session.body.id, guest.id);
  assert.equal(session.body.kind, 'linked');

  stood.env.DB._raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE id = ?').run(Math.floor(Date.now() / 1000) + 3600, 'testing', guest.id);
  const banned = await signIn(stood, key);
  assert.equal(banned.status, 403);
  assert.equal(banned.body.error, 'banned');
  assert.equal(banned.body.reason, 'testing');
  assert.ok(banned.body.until > 0);
});

test('PASSKEY the authenticator must have checked who holds it, as well as that somebody is there', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Verified');
  const key = await softAuthenticator({ rpId: RP });
  const started = await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret);
  const touched = await key.attest(started.body.challenge, ORIGIN, { flags: FLAG_PRESENT | FLAG_ATTESTED });
  assert.deepEqual(await stood.call(PASSKEY_ADD_FINISH_PATH, touched, who.secret), { status: 401, body: { error: 'bad-passkey' } }, 'a touch alone adds no passkey');
  assert.equal((await add(stood, who.secret, key)).status, 200);
  assert.equal((await signIn(stood, key, { flags: FLAG_PRESENT })).status, 401, 'and a touch alone signs nobody in');
  assert.equal((await signIn(stood, key)).status, 200);
});

test('PASSKEY the password asked to add one is the sign-in\'s own allowance, and one challenge stands an account', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Guessed');
  const first = await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret);
  const second = await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret);
  assert.equal(stood.env.DB._raw.prepare("SELECT COUNT(*) AS n FROM passkey_challenges WHERE kind = 'add' AND player_id = ?").get(who.id).n, 1, 'a new challenge takes the place of the last');
  const key = await softAuthenticator({ rpId: RP });
  assert.equal((await stood.call(PASSKEY_ADD_FINISH_PATH, await key.attest(first.body.challenge, ORIGIN), who.secret)).status, 401, 'the one it replaced adds nothing');
  assert.equal((await stood.call(PASSKEY_ADD_FINISH_PATH, await key.attest(second.body.challenge, ORIGIN), who.secret)).status, 200);
  for (let i = 0; i < LOGIN_MAX; i++) assert.equal((await stood.call(PASSKEY_ADD_START_PATH, { password: `guess ${i} at it` }, who.secret)).status, 401);
  assert.deepEqual(await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, who.secret), { status: 429, body: { error: 'rate' } }, 'a session that guesses is stopped where a sign-in is');
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Guessed', password: PASSWORD })).status, 429, 'one password, one allowance, whichever door');
});

test('PASSKEY a recovery takes every other way in with the old password, in the write that spends its code', async (t) => {
  t.mock.method(console, 'error', () => {});
  const roles = { DISCORD_GUILD_ID: '900000000000000001', DISCORD_LINKED_ROLE: '900000000000000002', DISCORD_BOT_TOKEN: 'bot-token' };
  const stood = await standService({ ...SITE, ...roles });
  const raw = stood.env.DB._raw;
  const guest = await stood.guest();
  const made = (await stood.call('/v1/auth/register', { handle: 'Retaken', password: PASSWORD, set: true, ...ACCEPTED }, guest.secret)).body;
  const key = await softAuthenticator({ rpId: RP });
  assert.equal((await add(stood, guest.secret, key)).status, 200);
  raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('313131313131', ?, 'taker_d', 1)").run(guest.id);
  raw.prepare("INSERT INTO auth_device_codes (code_hash, device_hash, created_at, expires_at, player_id, approved_by, approved_at) VALUES ('c', 'd', 1, 9999999999, ?, 'discord:313131313131', 1)").run(guest.id);
  raw.prepare("INSERT INTO push_subs (endpoint_hash, player_id, endpoint, p256dh, auth, made_at) VALUES ('e', ?, 'https://fcm.googleapis.com/x', 'k', 'a', 1)").run(guest.id);
  raw.prepare("INSERT INTO discord_oauth_links (nonce, player_id, session_id, expires_at) VALUES ('n', ?, 's', 9999999999)").run(guest.id);
  // the journal's letters for the taker's Discord account: the one sent stays in their DMs, the rest go with the link
  for (const [ref, sent] of [['unsent', null], ['sent', 5]]) raw.prepare("INSERT INTO discord_notices (discord_id, kind, ref, card, made_at, sent_at) VALUES ('313131313131', 'mail', ?, '{}', 1, ?)").run(ref, sent);
  raw.prepare("INSERT INTO discord_reminders (discord_id, family, at) VALUES ('313131313131', 'exp', 1)").run();
  await stood.call(PASSKEY_ADD_START_PATH, { password: PASSWORD }, guest.secret);
  const slipped = (await signIn(stood, key)).body;
  assert.equal((await stood.call(PASSKEYS_PATH, {}, slipped.secret)).status, 200);
  const ways = ['passkeys', 'passkey_challenges', 'discord_links', 'auth_device_codes', 'push_subs', 'discord_oauth_links'];
  const held = () => ways.map((table) => raw.prepare(`SELECT COUNT(*) AS n FROM ${table} WHERE player_id = ?`).get(guest.id).n);
  assert.deepEqual(held(), [1, 1, 1, 1, 1, 1]);

  // a wrong code clears nothing
  assert.equal((await stood.call('/v1/auth/recover', { handle: 'Retaken', code: 'AAAA-BBBB-CCCC-DDDD', password: 'somebody guessing here', set: true })).status, 401);
  assert.deepEqual(held(), [1, 1, 1, 1, 1, 1]);
  // a recovery whose clean-up cannot be written does not happen: the old password, the code and the ways in all stand
  const real = stood.env.DB.prepare.bind(stood.env.DB);
  stood.env.DB.prepare = (sql) => {
    if (sql.startsWith('DELETE FROM push_subs')) throw new Error('the write was refused');
    return real(sql);
  };
  assert.equal((await stood.call('/v1/auth/recover', { handle: 'Retaken', code: made.recoveryCodes[0], password: 'the owner has it back', set: true })).status, 500);
  stood.env.DB.prepare = real;
  assert.deepEqual(held(), [1, 1, 1, 1, 1, 1]);
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Retaken', password: PASSWORD })).status, 200, 'the password did not move');

  const role = [];
  const fetchWas = globalThis.fetch;
  globalThis.fetch = async (url, init) => {
    role.push([init.method, String(url)]);
    return new Response(null, { status: 204 });
  };
  let back;
  try {
    back = (await stood.call('/v1/auth/recover', { handle: 'Retaken', code: made.recoveryCodes[0], password: 'the owner has it back', set: true })).body;
  } finally {
    globalThis.fetch = fetchWas;
  }
  assert.equal((await stood.call(PASSKEYS_PATH, {}, back.secret)).status, 200, 'the owner is in');
  assert.equal((await stood.call(PASSKEYS_PATH, {}, slipped.secret)).status, 401);
  assert.deepEqual(held(), [0, 0, 0, 0, 0, 0], 'every way in went with the old password');
  assert.deepEqual(raw.prepare('SELECT ref FROM discord_notices').all().map((row) => row.ref), ['sent'], 'the letters not yet sent to the taker go');
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM discord_reminders').get().n, 0);
  assert.equal((await signIn(stood, key)).status, 401, 'the passkey its taker added opens nothing');
  assert.deepEqual(role.map(([method, url]) => [method, url.endsWith('/members/313131313131/roles/900000000000000002')]), [['DELETE', true]], 'and the role the link gave is taken back');
  assert.deepEqual(raw.prepare('SELECT id FROM sessions WHERE player_id = ?').all(guest.id).map((row) => row.id), [back.sessionId]);

  // the statements stand on the password the recovery wrote: on any other hash they clear nothing
  const other = await stood.registered('Untouched');
  raw.prepare("INSERT INTO passkeys (id, player_id, public_key, alg, created_at) VALUES ('theirs', ?, '{}', -7, 1)").run(other.id);
  const clearing = recoveryClearing(stood.env.DB);
  clearing.took(await stood.env.DB.batch(clearing.statements(other.id, 'not-the-hash-the-row-holds')));
  assert.equal(raw.prepare("SELECT COUNT(*) AS n FROM passkeys WHERE id = 'theirs'").get().n, 1);
  assert.equal(clearing.discordId(), null);
  // a role that cannot be taken back stops nothing, and no link is no call
  await siteAfterRecover({ ...roles }, '313131313131', async () => { throw new Error('Discord is down'); });
  await siteAfterRecover({ ...roles }, null, async () => { throw new Error('never asked'); });
});

test('PASSKEY one removed while its sign-in ran opens nothing', async () => {
  const stood = await standService(SITE);
  const who = await stood.registered('Removed');
  const key = await softAuthenticator({ rpId: RP });
  await add(stood, who.secret, key);
  const before = stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM sessions').get().n;
  const prepare = stood.env.DB.prepare.bind(stood.env.DB);
  // the passkey goes between the check of its answer and the session it would open
  stood.env.DB.prepare = (sql) => {
    if (sql.startsWith('INSERT INTO sessions')) stood.env.DB._raw.prepare('DELETE FROM passkeys WHERE id = ?').run(key.id);
    return prepare(sql);
  };
  assert.equal((await signIn(stood, key)).status, 401);
  stood.env.DB.prepare = prepare;
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM sessions').get().n, before, 'the session it opened is taken back');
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
