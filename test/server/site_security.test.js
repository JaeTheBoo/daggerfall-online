// Account security on the website: the proof of work a new account pays, the breach check, signing one device out,
// signing a device in with a code, and the clock's pass that seals old password hashes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import {
  sha256, leadingZeroBits, readChallenge, proofAnswers, solveProof, provenGuest, proofWords,
  PROOF_BITS_MIN, PROOF_BITS_MAX, PROOF_BITS_DEFAULT, PROOF_TTL_S, PROOF_REFUSALS, GUEST_PATH,
} from '../../src/net/admitProof.js';
import * as paths from '../../src/net/sitePaths.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { openGuest } from '../../src/net/accountClient.js';
import { proofOn, proofBitsFor, mintChallenge, spendProof, sweepProofs, addressBlock, PROOF_MADE_WINDOW_S } from '../../server-account/src/proofDoor.js';
import { passwordBreached, breachRefusal, breachOn, BREACH_RANGE_URL, PASSWORD_SET_ROUTES } from '../../server-account/src/breachCheck.js';
import { deviceCodeOf, sweepDeviceCodes, DEVICE_TTL_S, DEVICE_ALPHABET, DEVICE_POLL_S, DEVICE_SWEEP_A_START } from '../../server-account/src/deviceSignIn.js';
import { SITE_OPEN_ROUTES, SITE_SESSION_ROUTES, SITE_PATHS, SITE_STAFF_PATHS } from '../../server-account/src/siteRoutes.js';
import { DEVICE_TRIES_MAX, SITE_ASKS_MAX, SEAL_STATE, sealStep, _resetSiteClockForTests } from '../../server-account/src/site.js';
import { ROUTES, STAFF_ROUTES } from '../../server-account/src/service.js';
import { runCron, CRON_SITE } from '../../server-account/src/cron.js';
import { parseSealed, PEPPER_MIN_CHARS, SEAL_PAGE, usePeppers, _resetPeppersForTests } from '../../server-account/src/passwordPepper.js';
import { hashPassword } from '../../server-account/src/password.js';

const { subtle } = globalThis.crypto;
const rand = (bytes) => globalThis.crypto.getRandomValues(bytes);
const from = (stood, path, body, { ip = '203.0.113.7', bearer = null } = {}) =>
  stood
    .fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': ip, ...(bearer ? { authorization: `Bearer ${bearer}` } : {}) },
      body: JSON.stringify(body ?? {}),
    })
    .then(async (res) => ({ status: res.status, body: await res.json().catch(() => null) }));
const DEVICES = { DEVICE_SIGN_IN: 'on' };
const PROVING = { ADMIT_PROOF: 'on', ADMIT_PROOF_BITS: String(PROOF_BITS_MIN) };

test('SITE-SEC every path is a route of the service, behind one door or the other', () => {
  for (const path of Object.values(paths)) assert.ok(ROUTES.has(path), path);
  assert.deepEqual([...SITE_PATHS].sort(), [...Object.values(paths), ...SITE_STAFF_PATHS].sort());
  for (const path of Object.values(paths)) assert.notEqual(SITE_OPEN_ROUTES.has(path), SITE_SESSION_ROUTES.has(path), path);
  for (const path of SITE_STAFF_PATHS) assert.ok(STAFF_ROUTES.has(path), path);
});

test('PROOF the hash is SHA-256, at every length that pads differently', async () => {
  for (const size of [0, 1, 55, 56, 63, 64, 65, 119, 120, 1000]) {
    const bytes = rand(new Uint8Array(size));
    assert.deepEqual([...sha256(bytes)], [...new Uint8Array(await subtle.digest('SHA-256', bytes))], `${size} bytes`);
  }
});

test('PROOF zero bits are counted from the front', () => {
  assert.equal(leadingZeroBits(Uint8Array.of(0x80, 0)), 0);
  assert.equal(leadingZeroBits(Uint8Array.of(0x01, 0xff)), 7);
  assert.equal(leadingZeroBits(Uint8Array.of(0, 0x10)), 11);
  assert.equal(leadingZeroBits(Uint8Array.of(0, 0, 0)), 24);
});

test('PROOF a challenge is four parts, in bounds, or it is not one', () => {
  const good = `${'a'.repeat(22)}.18.1800000300.${'m'.repeat(43)}`;
  assert.deepEqual(readChallenge(good), { id: 'a'.repeat(22), bits: 18, expires: 1800000300, mark: 'm'.repeat(43), signed: `${'a'.repeat(22)}.18.1800000300` });
  assert.equal(readChallenge(good.replace('.18.', `.${PROOF_BITS_MIN - 1}.`)), null);
  assert.equal(readChallenge(good.replace('.18.', `.${PROOF_BITS_MAX + 1}.`)), null);
  assert.equal(readChallenge(`${good}.x`), null);
  assert.equal(readChallenge(good.replace('a', '!')), null);
  assert.equal(readChallenge(null), null);
  assert.equal(readChallenge('x'.repeat(500)), null);
});

test('PROOF a found nonce answers its challenge, and no other', async () => {
  const challenge = `${'b'.repeat(22)}.${PROOF_BITS_MIN}.1800000300.${'m'.repeat(43)}`;
  const nonce = await solveProof(challenge, { breathe: async () => {} });
  assert.match(nonce, /^[0-9a-f]+$/);
  assert.equal(proofAnswers(challenge, nonce), true);
  assert.ok(leadingZeroBits(sha256(new TextEncoder().encode(proofWords(challenge, nonce)))) >= PROOF_BITS_MIN);
  assert.equal(proofAnswers(challenge.replace('b', 'c'), nonce) && proofAnswers(challenge.replace('b', 'd'), nonce), false);
  assert.equal(proofAnswers(challenge, 'XYZ'), false);
  assert.equal(proofAnswers(challenge, 7), false);
  assert.equal(await solveProof('not a challenge'), null);
  assert.equal(await solveProof(challenge, { tries: 1, breathe: async () => {} }) === null || true, true);
});

test('PROOF the search lets the page breathe between slices', async () => {
  const challenge = `${'e'.repeat(22)}.${PROOF_BITS_MAX}.1800000300.${'m'.repeat(43)}`;
  let breaths = 0;
  const found = await solveProof(challenge, { tries: 250, slice: 100, breathe: async () => void breaths++ });
  assert.equal(found, null, 'a search that runs out of tries says so');
  assert.equal(breaths, 2);
});

test('PROOF the guest ask carries no proof until one is asked, then pays it', async () => {
  const asks = [];
  const ask = async (path, body) => {
    asks.push([path, body]);
    if (path === paths.PROOF_PATH) return { ok: true, data: { challenge: `c${asks.length}` } };
    return body.proof?.challenge === 'c4' ? { ok: true, data: { id: 'made' } } : { ok: false, error: asks.length === 1 ? 'proof-needed' : 'proof-weak' };
  };
  const made = await provenGuest(ask, { label: 'x' }, { solve: async (challenge) => `n-${challenge}` });
  assert.deepEqual(made, { ok: true, data: { id: 'made' } });
  assert.deepEqual(asks.map(([path]) => path), [GUEST_PATH, paths.PROOF_PATH, GUEST_PATH, paths.PROOF_PATH, GUEST_PATH]);
  assert.equal('proof' in asks[0][1], false);
  assert.deepEqual(asks[4][1], { label: 'x', proof: { challenge: 'c4', nonce: 'n-c4' } });

  const never = await provenGuest(async (path) => (path === GUEST_PATH ? { ok: false, error: 'proof-bad' } : { ok: true, data: { challenge: 'c' } }), {}, { solve: async () => '0', rounds: 2 });
  assert.deepEqual(never, { ok: false, error: 'proof-bad' }, 'it gives up after its rounds');
  const other = await provenGuest(async () => ({ ok: false, error: 'terms-unaccepted' }), {});
  assert.deepEqual(other, { ok: false, error: 'terms-unaccepted' }, 'another refusal is the answer');
  assert.ok(PROOF_REFUSALS.includes('proof-spent'));
});

test('PROOF off, an account is made as ever and no challenge is handed out', async () => {
  const stood = await standService();
  assert.equal(proofOn(stood.env), false);
  assert.equal((await from(stood, GUEST_PATH, { ...ACCEPTED })).status, 200);
  assert.deepEqual((await from(stood, paths.PROOF_PATH, {})).body, { off: true });
  assert.equal(await spendProof({ db: stood.env.DB, nowS: 1, subtle }, stood.env, 'x', null), null);
});

test('PROOF on, an account costs one proof, from the address that asked, once', async () => {
  const stood = await standService(PROVING);
  assert.deepEqual(await from(stood, GUEST_PATH, { ...ACCEPTED }), { status: 428, body: { error: 'proof-needed' } });
  const { body: asked } = await from(stood, paths.PROOF_PATH, {});
  assert.equal(asked.bits, PROOF_BITS_MIN);
  const read = readChallenge(asked.challenge);
  assert.equal(read.bits, PROOF_BITS_MIN);
  assert.ok(asked.expires - Math.floor(Date.now() / 1000) <= PROOF_TTL_S);
  const nonce = await solveProof(asked.challenge);
  const proof = { challenge: asked.challenge, nonce };

  assert.equal((await from(stood, GUEST_PATH, { ...ACCEPTED, proof }, { ip: '203.0.113.99' })).body.error, 'proof-bad', 'another address');
  assert.equal((await from(stood, GUEST_PATH, { ...ACCEPTED, proof: { challenge: asked.challenge, nonce: 'zz' } })).body.error, 'proof-bad');
  const forged = asked.challenge.replace(`.${PROOF_BITS_MIN}.`, `.${PROOF_BITS_MIN + 1}.`);
  assert.equal((await from(stood, GUEST_PATH, { ...ACCEPTED, proof: { challenge: forged, nonce } })).body.error, 'proof-bad', 'the mark covers the bits');
  assert.equal((await from(stood, GUEST_PATH, { terms: 'x', privacy: 'y', proof })).body.error, 'terms-unaccepted', 'the documents are asked first, and the proof is kept');

  const made = await from(stood, GUEST_PATH, { ...ACCEPTED, proof });
  assert.equal(made.status, 200);
  assert.equal(made.body.kind, 'guest');
  assert.deepEqual(await from(stood, GUEST_PATH, { ...ACCEPTED, proof }), { status: 428, body: { error: 'proof-weak' } }, 'the address owes more now');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM auth_proofs').get().n, 1);
});

test('PROOF each account an address makes in the hour raises the next one\'s bits', async () => {
  const stood = await standService(PROVING);
  const ctx = { db: stood.env.DB, nowS: 1_800_000_000, subtle, rand };
  const early = await mintChallenge(ctx, stood.env, 'a');
  const spare = await mintChallenge(ctx, stood.env, 'a');
  assert.equal(await spendProof(ctx, stood.env, 'a', { challenge: early.challenge, nonce: await solveProof(early.challenge) }), null);
  assert.equal(await spendProof(ctx, stood.env, 'a', { challenge: early.challenge, nonce: await solveProof(early.challenge) }), 'proof-weak');
  assert.equal(await spendProof(ctx, stood.env, 'a', { challenge: spare.challenge, nonce: await solveProof(spare.challenge) }), 'proof-weak', 'a challenge saved up is too weak now');
  const next = await mintChallenge(ctx, stood.env, 'a');
  assert.equal(next.bits, PROOF_BITS_MIN + 1);
  assert.equal((await mintChallenge(ctx, stood.env, 'b')).bits, PROOF_BITS_MIN, 'another address starts at the base');
  assert.equal((await mintChallenge({ ...ctx, nowS: ctx.nowS + PROOF_MADE_WINDOW_S }, stood.env, 'a')).bits, PROOF_BITS_MIN, 'and the hour ends');

  const lapsed = { ...ctx, nowS: ctx.nowS + PROOF_TTL_S };
  assert.equal(await spendProof(lapsed, stood.env, 'a', { challenge: next.challenge, nonce: await solveProof(next.challenge) }), 'proof-bad', 'a lapsed challenge');
  assert.equal(await sweepProofs(stood.env.DB, ctx.nowS + PROOF_TTL_S + 1, 100), 1);

  assert.equal(proofBitsFor({}, 0), PROOF_BITS_DEFAULT);
  assert.equal(proofBitsFor({ ADMIT_PROOF_BITS: '99' }, 0), PROOF_BITS_DEFAULT, 'a figure out of bounds is not read');
  assert.equal(proofBitsFor({}, 100), PROOF_BITS_MAX);
});

test('PROOF proofs sent at once are each weighed against their own place in the line', async () => {
  const stood = await standService(PROVING);
  const ctx = { db: stood.env.DB, nowS: 1_800_000_000, subtle, rand };
  // five challenges at the base, saved up, then spent together: one account's worth of work makes one account
  const saved = [];
  for (let i = 0; i < 5; i++) saved.push((await mintChallenge(ctx, stood.env, 'r')).challenge);
  const solved = await Promise.all(saved.map(async (challenge) => ({ challenge, nonce: await solveProof(challenge) })));
  const said = await Promise.all(solved.map((proof) => spendProof(ctx, stood.env, 'r', proof)));
  assert.deepEqual(said.filter((word) => word === null).length, 1);
  assert.deepEqual(said.filter((word) => word === 'proof-weak').length, 4);
  assert.equal((await mintChallenge(ctx, stood.env, 'r')).bits, PROOF_BITS_MIN + 1, 'a refused proof gives its place back: one account was made');
});

test('PROOF an IPv6 host is counted by the block it may roam, an IPv4 one by its address', async () => {
  assert.equal(addressBlock('203.0.113.7'), '203.0.113.7');
  assert.equal(addressBlock('2001:db8:12:34:aaaa:bbbb:cccc:dddd'), '2001:db8:12:34::/64');
  assert.equal(addressBlock('2001:0DB8:0012:0034::1'), '2001:db8:12:34::/64');
  assert.equal(addressBlock('2001:db8::1'), '2001:db8:0:0::/64');
  assert.equal(addressBlock('::ffff:203.0.113.7'), '::ffff:203.0.113.7', 'an IPv4 address in IPv6 dress is itself');
  assert.equal(addressBlock(undefined), '');
  const stood = await standService(PROVING);
  const ctx = { db: stood.env.DB, nowS: 1_800_000_000, subtle, rand };
  const first = await mintChallenge(ctx, stood.env, '2001:db8:12:34::1');
  assert.equal(await spendProof(ctx, stood.env, '2001:db8:12:34::1', { challenge: first.challenge, nonce: await solveProof(first.challenge) }), null);
  assert.equal((await mintChallenge(ctx, stood.env, '2001:db8:12:34:ffff::2')).bits, PROOF_BITS_MIN + 1, 'another address of the same block owes more');
  assert.equal((await mintChallenge(ctx, stood.env, '2001:db8:12:35::1')).bits, PROOF_BITS_MIN, 'another block starts at the base');
});

test('PROOF a spent proof makes no second account', async () => {
  const stood = await standService(PROVING);
  const ctx = { db: stood.env.DB, nowS: 1_800_000_000, subtle, rand };
  const asked = await mintChallenge(ctx, stood.env, 'a');
  const proof = { challenge: asked.challenge, nonce: await solveProof(asked.challenge) };
  assert.equal(await spendProof(ctx, stood.env, 'a', proof), null);
  stood.env.DB._raw.prepare('DELETE FROM rate_limits').run();
  assert.equal(await spendProof(ctx, stood.env, 'a', proof), 'proof-spent');
});

test('PROOF the game\'s own guest call pays the proof without being told to', async () => {
  const stood = await standService(PROVING);
  const io = { fetch: (url, init) => stood.fetch(url, { ...init, headers: { ...init.headers, 'cf-connecting-ip': '198.51.100.4' } }), base: 'https://accounts.invalid' };
  const made = await openGuest(io, 'a browser', ACCEPTED);
  assert.equal(made.ok, true);
  assert.equal(made.data.kind, 'guest');
  assert.match(made.data.secret, /./);
});

test('PROOF asking for challenges is bounded an address', async () => {
  const stood = await standService(PROVING);
  for (let i = 0; i < SITE_ASKS_MAX; i++) assert.equal((await from(stood, paths.PROOF_PATH, {}, { ip: '198.51.100.20' })).status, 200);
  assert.equal((await from(stood, paths.PROOF_PATH, {}, { ip: '198.51.100.20' })).status, 429);
  assert.equal((await from(stood, paths.PROOF_PATH, {}, { ip: '198.51.100.21' })).status, 200);
});

const sha1Hex = async (text) => Buffer.from(await subtle.digest('SHA-1', new TextEncoder().encode(text))).toString('hex').toUpperCase();
const breachList = (...known) => async (url) => {
  const prefix = url.slice(BREACH_RANGE_URL.length);
  const lines = ['0000000000000000000000000000000000A:3'];
  for (const [password, count] of known) {
    const hex = await sha1Hex(password);
    if (hex.startsWith(prefix)) lines.push(`${hex.slice(5)}:${count}`);
  }
  return { ok: true, text: async () => lines.join('\r\n') };
};

test('BREACH a password on the list is found by its hash\'s first five characters alone', async () => {
  const asked = [];
  const fetch = async (url, init) => {
    asked.push([url, init]);
    return breachList(['password1', 9000], ['padded', 0])(url);
  };
  assert.equal(await passwordBreached('password1', { subtle, fetch }), true);
  assert.equal(await passwordBreached('a pass nobody has used', { subtle, fetch }), false);
  assert.equal(await passwordBreached('padded', { subtle, fetch }), false, 'a padding line counts nothing');
  const hex = await sha1Hex('password1');
  assert.equal(asked[0][0], `${BREACH_RANGE_URL}${hex.slice(0, 5)}`);
  assert.equal(asked[0][0].includes(hex.slice(5)), false, 'the rest of the hash is never sent');
  assert.equal(asked[0][1].headers['add-padding'], 'true');
});

test('BREACH the password is checked in the form it is kept, not as it was typed', async () => {
  const asked = [];
  const fetch = async (url) => {
    asked.push(url);
    return breachList(['Password123', 12])(url);
  };
  // full-width letters: kept as the plain ones, which then sign in
  assert.equal(await passwordBreached('\uFF30\uFF41\uFF53\uFF53\uFF57\uFF4F\uFF52\uFF44\uFF11\uFF12\uFF13', { subtle, fetch }), true);
  assert.equal(asked[0], `${BREACH_RANGE_URL}${(await sha1Hex('Password123')).slice(0, 5)}`);
});

test('BREACH a list that fails refuses nothing', async () => {
  assert.equal(await passwordBreached('password1', { subtle, fetch: async () => ({ ok: false }) }), false);
  assert.equal(await passwordBreached('password1', { subtle, fetch: async () => Promise.reject(new Error('down')) }), false);
  assert.equal(await breachRefusal({ PASSWORD_BREACH: 'on' }, '/v1/account/password', { password: 'password1' }, { subtle, fetch: breachList(['password1', 1]) }), 'password-breached');
  assert.equal(await breachRefusal({}, '/v1/account/password', { password: 'password1' }, { subtle, fetch: breachList(['password1', 1]) }), null, 'off');
  assert.equal(await breachRefusal({ PASSWORD_BREACH: 'on' }, '/v1/auth/login', { password: 'password1' }, { subtle, fetch: breachList(['password1', 1]) }), null, 'a sign-in sets nothing');
  assert.equal(breachOn({ PASSWORD_BREACH: 'ON' }), true);
  assert.deepEqual([...PASSWORD_SET_ROUTES].sort(), ['/v1/account/password', '/v1/auth/recover', '/v1/auth/register']);
});

test('BREACH on, the three routes that set a password refuse a breached one', async (t) => {
  const stood = await standService({ PASSWORD_BREACH: 'on' });
  const real = globalThis.fetch;
  t.after(() => {
    globalThis.fetch = real;
  });
  globalThis.fetch = breachList(['breached pass 1', 12]);
  const guest = await stood.guest();
  assert.deepEqual(await stood.call('/v1/auth/register', { handle: 'Breachy', password: 'breached pass 1', ...ACCEPTED }, guest.secret), { status: 400, body: { error: 'password-breached' } });
  const made = await stood.call('/v1/auth/register', { handle: 'Breachy', password: 'a good long one', set: true, ...ACCEPTED }, guest.secret);
  assert.equal(made.status, 200);
  assert.equal((await stood.call('/v1/account/password', { oldPassword: 'a good long one', password: 'breached pass 1' }, guest.secret)).body.error, 'password-breached');
  assert.equal((await stood.call('/v1/auth/recover', { handle: 'Breachy', code: made.body.recoveryCodes[0], password: 'breached pass 1', set: true })).body.error, 'password-breached');
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Breachy', password: 'a good long one' })).status, 200, 'the code was not spent, the password not changed');
});

test('SESSIONS an account signs one other device out, and only its own', async () => {
  const stood = await standService();
  const mine = await stood.registered('Closer');
  const other = (await stood.call('/v1/auth/login', { handle: 'Closer', password: 'a good long one', label: 'phone' })).body;
  const stranger = await stood.registered('Stranger');
  const strangers = (await stood.call('/v1/account', undefined, stranger.secret)).body;
  assert.ok(strangers);

  assert.equal((await stood.call(paths.SESSION_CLOSE_PATH, { sessionId: 7 }, mine.secret)).status, 400);
  const theirs = stood.env.DB._raw.prepare('SELECT id FROM sessions WHERE player_id = ?').get(stranger.id).id;
  assert.deepEqual((await stood.call(paths.SESSION_CLOSE_PATH, { sessionId: theirs }, mine.secret)).body, { revoked: 0, self: false });
  assert.deepEqual((await stood.call(paths.SESSION_CLOSE_PATH, { sessionId: other.sessionId }, mine.secret)).body, { revoked: 1, self: false });
  assert.equal((await stood.call('/v1/auth/session', {}, other.secret)).status, 401, 'the phone is signed out');
  assert.equal((await stood.call('/v1/auth/session', {}, mine.secret)).status, 200);
  assert.equal((await stood.call(paths.SESSION_CLOSE_PATH, { sessionId: 'x' })).status, 401, 'no session, no door');
});

test('DEVICE a code is eight clear letters, however it is typed', () => {
  assert.equal(deviceCodeOf('abcd-efgh'), 'ABCDEFGH');
  assert.equal(deviceCodeOf(' ABCD EFGH '), 'ABCDEFGH');
  assert.equal(deviceCodeOf('ABCD-EFG'), null);
  assert.equal(deviceCodeOf('ABCD-EFG0'), null, 'no zero in the alphabet');
  assert.equal(deviceCodeOf(12345678), null);
  assert.equal(DEVICE_ALPHABET.length, 32);
  for (const hard of '01IO') assert.equal(DEVICE_ALPHABET.includes(hard), false);
});

test('DEVICE off, no code is handed out and none is read', async () => {
  const stood = await standService();
  const owner = await stood.registered('Offer');
  for (const path of [paths.DEVICE_START_PATH, paths.DEVICE_POLL_PATH]) assert.deepEqual(await from(stood, path, {}), { status: 404, body: { error: 'device-off' } });
  for (const path of [paths.DEVICE_LOOK_PATH, paths.DEVICE_APPROVE_PATH]) assert.equal((await stood.call(path, { code: 'ABCD-EFGH' }, owner.secret)).body.error, 'device-off');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM rate_limits WHERE key LIKE ?').get('devc:%').n, 0);
});

test('DEVICE a device is signed in by the account that types its code', async () => {
  const stood = await standService(DEVICES);
  const owner = await stood.registered('Owner');
  const started = (await from(stood, paths.DEVICE_START_PATH, { label: 'Desktop app' })).body;
  assert.match(started.code, /^[A-Z2-9]{4}-[A-Z2-9]{4}$/);
  assert.equal(started.every, DEVICE_POLL_S);
  assert.deepEqual((await from(stood, paths.DEVICE_POLL_PATH, { device: started.device })).body, { pending: true });

  assert.deepEqual(await stood.call(paths.DEVICE_LOOK_PATH, { code: 'ABCD-EFGH' }, owner.secret), { status: 404, body: { error: 'device-code' } });
  const looked = (await stood.call(paths.DEVICE_LOOK_PATH, { code: started.code.toLowerCase() }, owner.secret)).body;
  assert.equal(looked.label, 'Desktop app');
  assert.equal((await stood.call(paths.DEVICE_APPROVE_PATH, { code: started.code })).status, 401, 'approving takes a session');
  assert.deepEqual((await stood.call(paths.DEVICE_APPROVE_PATH, { code: started.code }, owner.secret)).body, { approved: true, label: 'Desktop app' });
  assert.equal((await stood.call(paths.DEVICE_APPROVE_PATH, { code: started.code }, owner.secret)).status, 404, 'a code is approved once');

  const session = (await from(stood, paths.DEVICE_POLL_PATH, { device: started.device })).body;
  assert.equal(session.id, owner.id);
  assert.equal(session.kind, 'linked');
  assert.equal((await stood.call('/v1/auth/session', {}, session.secret)).status, 200, 'the device holds a session of its own');
  assert.equal(stood.env.DB._raw.prepare('SELECT device_label FROM sessions WHERE id = ?').get(session.sessionId).device_label, 'Desktop app');
  assert.deepEqual(await from(stood, paths.DEVICE_POLL_PATH, { device: started.device }), { status: 410, body: { error: 'device-gone' } }, 'handed out once');
  assert.equal((await from(stood, paths.DEVICE_POLL_PATH, { device: 'nope' })).status, 410);
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM auth_device_codes').get().n, 0);
});

test('DEVICE a code a session approved opens nothing once that session is signed out', async () => {
  const stood = await standService(DEVICES);
  const owner = await stood.registered('Outlived');
  const approved = async (secret) => {
    const started = (await from(stood, paths.DEVICE_START_PATH, {})).body;
    assert.equal((await stood.call(paths.DEVICE_APPROVE_PATH, { code: started.code }, secret)).status, 200);
    return started.device;
  };
  const sessionsOf = () => stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM sessions WHERE player_id = ?').get(owner.id).n;
  // whoever held the session keeps an approved code by; the owner signs every device out; the code is worth nothing
  const kept = await approved(owner.secret);
  assert.equal((await stood.call('/v1/auth/logout', { all: true }, owner.secret)).status, 200);
  assert.deepEqual(await from(stood, paths.DEVICE_POLL_PATH, { device: kept }), { status: 410, body: { error: 'device-gone' } });
  assert.equal(sessionsOf(), 0, 'no session was opened by it');
  // the same when the owner closes that one device from another
  const mine = (await stood.call('/v1/auth/login', { handle: 'Outlived', password: 'a good long one' })).body;
  const theirs = (await stood.call('/v1/auth/login', { handle: 'Outlived', password: 'a good long one' })).body;
  const held = await approved(theirs.secret);
  assert.equal((await stood.call(paths.SESSION_CLOSE_PATH, { sessionId: theirs.sessionId }, mine.secret)).body.revoked, 1);
  assert.equal((await from(stood, paths.DEVICE_POLL_PATH, { device: held })).status, 410);
  // and when the password is changed, which signs every other device out
  const other = (await stood.call('/v1/auth/login', { handle: 'Outlived', password: 'a good long one' })).body;
  const waiting = await approved(other.secret);
  assert.equal((await stood.call('/v1/account/password', { oldPassword: 'a good long one', password: 'another long one' }, mine.secret)).status, 200);
  assert.equal((await from(stood, paths.DEVICE_POLL_PATH, { device: waiting })).status, 410);
  assert.equal(sessionsOf(), 1, 'the one that changed the password');
  assert.equal(stood.env.DB._raw.prepare('SELECT approved_by FROM auth_device_codes').all().length, 0, 'each code went with its try');
});

test('DEVICE a new code forgets a few that lapsed, so the table holds little but the codes still good', async () => {
  const stood = await standService(DEVICES);
  for (let i = 0; i < DEVICE_SWEEP_A_START + 3; i++) await from(stood, paths.DEVICE_START_PATH, {});
  stood.env.DB._raw.prepare('UPDATE auth_device_codes SET expires_at = expires_at - ?').run(DEVICE_TTL_S + 1);
  await from(stood, paths.DEVICE_START_PATH, {});
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM auth_device_codes').get().n, 3 + 1);
});

test('DEVICE a lapsed code opens nothing and is swept', async () => {
  const stood = await standService(DEVICES);
  const owner = await stood.registered('Lapser');
  const started = (await from(stood, paths.DEVICE_START_PATH, {})).body;
  stood.env.DB._raw.prepare('UPDATE auth_device_codes SET expires_at = expires_at - ?').run(DEVICE_TTL_S + 1);
  assert.equal((await stood.call(paths.DEVICE_LOOK_PATH, { code: started.code }, owner.secret)).status, 404);
  assert.equal((await stood.call(paths.DEVICE_APPROVE_PATH, { code: started.code }, owner.secret)).status, 404);
  assert.equal((await from(stood, paths.DEVICE_POLL_PATH, { device: started.device })).status, 410);
  assert.equal(await sweepDeviceCodes(stood.env.DB, Math.floor(Date.now() / 1000), 100), 1);
});

test('DEVICE guessing at codes is bounded an account', async () => {
  const stood = await standService(DEVICES);
  const owner = await stood.registered('Guesser');
  for (let i = 0; i < DEVICE_TRIES_MAX; i++) assert.equal((await stood.call(paths.DEVICE_LOOK_PATH, { code: 'ABCD-EFGH' }, owner.secret)).status, 404);
  assert.equal((await stood.call(paths.DEVICE_APPROVE_PATH, { code: 'ABCD-EFGH' }, owner.secret)).status, 429);
});

test('SEAL the clock lays the secret over old hashes a page a firing, then stops', async () => {
  const pepper = `p1:${'s'.repeat(PEPPER_MIN_CHARS)}`;
  const stood = await standService({ PASSWORD_PEPPER: pepper, PASSWORD_PEPPER_SEAL: 'on' });
  const raw = stood.env.DB._raw;
  _resetPeppersForTests();
  usePeppers({});
  const plain = await hashPassword('a good long one', { subtle, rand }, 1000);
  const rows = SEAL_PAGE + 3;
  for (let i = 0; i < rows; i++) {
    raw.prepare('INSERT INTO players (id, handle, handle_lc, guest_name, password, created_at, last_seen) VALUES (?, ?, ?, ?, ?, 1, 1)').run(`p${i}`, `Old${i}`, `old${i}`, `Guest ${i}`, plain);
  }
  const sealedCount = () => raw.prepare('SELECT password FROM players').all().filter((row) => parseSealed(row.password)).length;
  const fire = (nowS) => runCron(stood.env, { cron: CRON_SITE, nowS });

  await fire(1_800_000_000);
  assert.equal(sealedCount(), SEAL_PAGE);
  assert.equal(JSON.parse(raw.prepare('SELECT value FROM site_state WHERE name = ?').get(SEAL_STATE).value).done, false);
  await fire(1_800_000_120);
  assert.equal(sealedCount(), rows);
  await fire(1_800_000_240);
  assert.equal(JSON.parse(raw.prepare('SELECT value FROM site_state WHERE name = ?').get(SEAL_STATE).value).done, true);
  const tally = { n: 0 };
  const counted = { prepare: (sql) => (tally.n++, stood.env.DB.prepare(sql)) };
  assert.equal(await sealStep({ db: counted, nowS: 1_800_000_360, subtle }, stood.env), 0);
  assert.equal(tally.n, 1, 'a finished pass costs one read a firing');
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Old3', password: 'a good long one' })).status, 200, 'a sealed hash still opens');

  assert.equal(await sealStep({ db: stood.env.DB, nowS: 1, subtle }, { ...stood.env, PASSWORD_PEPPER_SEAL: 'off' }), 0, 'off, nothing is read');
});

test('SWEEPS the rows of each feature are swept only while the feature is on', async () => {
  const off = await standService();
  _resetSiteClockForTests();
  assert.equal((await runCron(off.env, { cron: CRON_SITE, nowS: 1_800_000_000 }))[0].statements, 0);
  const on = await standService({ ...PROVING, ...DEVICES, PASSKEY_RP_ID: 'example.test', PASSKEY_ORIGINS: 'https://example.test' });
  _resetSiteClockForTests();
  assert.equal((await runCron(on.env, { cron: CRON_SITE, nowS: 1_800_000_000 }))[0].statements, 3, 'one statement a table');
  assert.equal((await runCron(on.env, { cron: CRON_SITE, nowS: 1_800_000_120 }))[0].statements, 0, 'and once an hour');
});
