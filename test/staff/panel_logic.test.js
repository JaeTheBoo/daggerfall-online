// The Staff Panel's own logic: the browser's staff key, enrolling and signing in over the real service, the session a
// tab holds, the address it reads, and the bridge between the panel and a game page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standStaff, STAFF_PASSWORD } from '../staffRig.mjs';
import { memoryKeyStore, memoryStorage, pagesFake, gameEntryDrop } from '../panelRig.mjs';
import { staffWords as serverWords, STAFF_SESSION_HEADER, STAFF_KEYS_MAX, STAFF_SIG_S, STAFF_IDLE_S } from '../../server-account/src/staff.js';
import { staffWords, deviceKey, keysSupported, SIG_WINDOW_S } from '../../staff/app/panelKey.js';
import { createStaffApi, refusalText, SESSION_HEADER, SESSION_KEY, ACCOUNT_SERVICE, REFUSALS, NOT_TOLD } from '../../staff/app/panelApi.js';
import * as panelApi from '../../staff/app/panelApi.js';
import { readFileSync } from 'node:fs';
import { openSession, ENROL_AGAIN_AFTER } from '../../staff/app/panelSignIn.js';
import { readHash, hashFor } from '../../staff/app/panelRouter.js';
import { createPanelBridge, staffTags, TAGS_KEPT_MS, TAG_ROWS_MAX, CASE_PAGES_MAX } from '../../staff/app/panelBridge.js';
import { startStaffBridge, staffBridgeWanted, holdsCopiedSession, dropCopiedSession, STAFF_BRIDGE_MARK, BRIDGE_ECHO_MAX, STAFF_SESSION_KEY, STAFF_PANEL_TAB } from '../../src/net/staffBridge.js';
import { DEFAULT_ACCOUNT_SERVICE } from '../../src/net/accountClient.js';
import { DEFAULT_SERVER } from '../../src/net/online.js';
import { validTags, TAGS_MAX } from '../../src/net/staffHook.js';
import { CASES_PAGE } from '../../server-account/src/staffCases.js';

const { subtle } = globalThis.crypto;
const apiOf = (stood, storage = memoryStorage(), onEnded = () => {}) =>
  createStaffApi({ fetch: (url, init) => stood.fetch(url, { ...init, headers: { ...init.headers, 'cf-connecting-ip': '203.0.113.50' } }), base: 'https://accounts.invalid', storage, onEnded });

test('PANEL-KEY the panel signs what the service reads, with a key nobody can read out', async () => {
  assert.equal(staffWords('login', 'asynian', 1_800_000_000), serverWords('login', 'asynian', 1_800_000_000));
  assert.equal(staffWords('enroll', 'x', 5), serverWords('enroll', 'x', 5));
  assert.equal(SESSION_HEADER, STAFF_SESSION_HEADER);
  assert.equal(await keysSupported(subtle), true);
  assert.equal(await keysSupported({ generateKey: async () => Promise.reject(new Error('no')) }), false);

  const store = memoryKeyStore();
  let clock = 1_800_000_000_000;
  const key = deviceKey('  Asynian ', { store, subtle, now: () => clock });
  assert.equal(key.handle, 'asynian');
  assert.equal(await key.held(), false);
  assert.equal(await key.proof('login'), null, 'no key, no proof');
  const pub = await key.make();
  assert.equal(Buffer.from(pub, 'base64url').length, 32, 'a raw Ed25519 public key');
  assert.deepEqual([await key.held(), await key.enrolled()], [true, false]);
  const kept = store.kept.get('key:asynian');
  await assert.rejects(subtle.exportKey('pkcs8', kept.pair.privateKey), 'the private half cannot be exported');
  await assert.rejects(subtle.exportKey('jwk', kept.pair.privateKey));

  const first = await key.proof('login');
  const second = await key.proof('login');
  assert.equal(first.pub, pub);
  assert.equal(first.ts, 1_800_000_000);
  assert.equal(second.ts, first.ts + 1, 'two proofs in one second are a second apart');
  clock += 60_000;
  assert.equal((await key.proof('enroll')).ts, 1_800_000_060);
  const verify = await subtle.importKey('raw', Buffer.from(pub, 'base64url'), { name: 'Ed25519' }, false, ['verify']);
  assert.equal(await subtle.verify({ name: 'Ed25519' }, verify, Buffer.from(first.sig, 'base64url'), new TextEncoder().encode(serverWords('login', 'asynian', first.ts))), true);
  // what the service answered about a key is written to the record that still holds that key, and to no other
  await key.markEnrolled(first.ts, 'another key');
  assert.equal(await key.enrolled(), false, 'a record that holds another key is not marked');
  await key.markEnrolled(first.ts, pub);
  assert.equal(await key.enrolled(), true);
  const spare = deviceKey('asynian', { store, subtle, now: () => clock, spare: true });
  const spared = await spare.make();
  await spare.replaceOwn(5, pub);
  assert.deepEqual([store.kept.get('key:asynian').pub, store.kept.has('spare:asynian')], [pub, true], 'nor is the handle\'s key replaced by one the answer was not about');
  await spare.forget('another key');
  assert.equal(await spare.held(), true, 'nor forgotten');
  await spare.replaceOwn(5, spared);
  assert.deepEqual([store.kept.get('key:asynian').pub, store.kept.get('key:asynian').enrolled, store.kept.has('spare:asynian')], [spared, true, false]);
  await key.forget(spared);
  assert.equal(await key.held(), false);
  await key.make();
  await key.forget();
  assert.equal(await key.held(), false, 'with no key named, whatever the name holds is forgotten');
});

test('PANEL-KEY a second signed while the clock ran ahead is not counted from once the clock is right', async () => {
  assert.equal(SIG_WINDOW_S, STAFF_SIG_S, 'the window is the service\'s own');
  const store = memoryKeyStore();
  let clock = 1_800_000_000_000;
  const key = deviceKey('asynian', { store, subtle, now: () => clock });
  await key.make();
  clock += 5 * 3600 * 1000;
  assert.equal((await key.proof('login')).ts, 1_800_018_000, 'signed on the wrong clock: the service refuses it');
  clock -= 5 * 3600 * 1000;
  assert.equal((await key.proof('login')).ts, 1_800_000_000, 'the clock set right, the next proof is of now');
  assert.equal((await key.proof('login')).ts, 1_800_000_001, 'and each after it a second later, as before');
  // a second inside the window may be one the service took: the next still counts on from it
  clock += SIG_WINDOW_S * 1000;
  const ahead = (await key.proof('login')).ts;
  clock -= SIG_WINDOW_S * 1000;
  assert.equal((await key.proof('login')).ts, ahead + 1);
  // the last second the service took is never signed again, whatever the clock did between
  await key.markEnrolled(ahead + 1, store.kept.get('key:asynian').pub);
  clock += 5 * 3600 * 1000;
  await key.proof('login');
  clock -= 5 * 3600 * 1000;
  assert.equal((await key.proof('login')).ts, ahead + 2);
});

test('PANEL-SIGNIN a browser whose clock ran ahead once signs in again when the clock is right', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const api = apiOf(stood);
  let skew = 0;
  const io = { api, store: memoryKeyStore(), subtle, now: () => Date.now() + skew };
  const invite = (await stood.staff('/v1/staff/invite', { handle: 'Asynian' }, stood.chief.session)).body.invite;
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, invite })).ok, true);
  await api.close();
  skew = 5 * 3600 * 1000;
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD })).error, 'staff-login', 'a second that far ahead is refused');
  skew = 0;
  const back = await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD });
  assert.equal(back.ok, true, 'the wrong clock left nothing behind');
  await api.close();
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD })).ok, true);
});

test('PANEL-SIGNIN a new browser enrols once with an owner\'s invite, then signs in with its key alone', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const store = memoryKeyStore();
  const storage = memoryStorage();
  const api = apiOf(stood, storage);
  const io = { api, store, subtle };

  assert.deepEqual(await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD }), { ok: false, error: 'need-invite' });
  assert.equal(store.kept.size, 0, 'no key is made before an invite is given');
  assert.deepEqual(await openSession(io, { handle: '', password: 'x' }), { ok: false, error: 'staff-login' });

  const wrong = await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, invite: 'AAAAA-BBBBB-CCCCC-DDDDD' });
  assert.equal(wrong.error, 'staff-login');
  assert.equal(api.session(), null);
  const invite = (await stood.staff('/v1/staff/invite', { handle: 'Asynian' }, stood.chief.session)).body.invite;
  const made = await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, invite, label: 'Web panel (test)' });
  assert.equal(made.ok, true, JSON.stringify(made));
  assert.equal(store.kept.size, 1, 'the key made for the refused try is the one enrolled');
  const session = api.session();
  assert.deepEqual([session.handle, session.role, session.owner], ['Asynian', 'moderator', false]);
  assert.equal(JSON.parse(storage.getItem(SESSION_KEY)).token, session.token);
  assert.equal(stood.raw.prepare("SELECT label FROM staff_keys WHERE label LIKE 'Web panel%'").get().label, 'Web panel (test)');
  assert.equal((await api.call('/v1/staff/me')).data.handle, 'Asynian');

  await api.close();
  assert.equal(api.session(), null);
  assert.equal(storage.getItem(SESSION_KEY), null);
  assert.equal((await openSession(io, { handle: 'asynian', password: 'not it at all' })).error, 'staff-login');
  const again = await openSession(io, { handle: 'asynian', password: STAFF_PASSWORD });
  assert.equal(again.ok, true, 'no invite the second time');
  assert.equal((await api.call('/v1/staff/me')).data.keyId, again.data.keyId);
  assert.ok(STAFF_KEYS_MAX >= 2);

  const other = apiOf(stood, storage);
  assert.equal(other.session().token, api.session().token, 'the tab\'s session outlives a reload');

  // an owner forgets this browser's key: the service tells the browser that holds it, by the key's own word, for
  // good. An invite entered with "enrol again" replaces the key once the service has taken the new one, and the
  // browser is in.
  await api.close();
  stood.raw.prepare("UPDATE staff_keys SET revoked_at = ? WHERE label = 'Web panel (test)'").run(Math.floor(Date.now() / 1000));
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD })).error, 'staff-key');
  assert.equal((await openSession(io, { handle: 'Asynian', password: 'not it at all' })).error, 'staff-key', 'the word is the key\'s, whatever the password');
  const fresh = (await stood.staff('/v1/staff/invite', { handle: 'Asynian' }, stood.chief.session)).body.invite;
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, invite: fresh })).error, 'staff-key', 'an invite alone signs with the dead key still');
  const before = [...store.kept.values()][0].pub;
  const next = (await stood.staff('/v1/staff/invite', { handle: 'Asynian' }, stood.chief.session)).body.invite;
  const back = await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, invite: next, again: true, label: 'Web panel (again)' });
  assert.equal(back.ok, true, JSON.stringify(back));
  assert.notEqual([...store.kept.values()][0].pub, before, 'a new key, made on this browser');
  assert.deepEqual([...store.kept.keys()], ['key:asynian'], 'in the place of the old one, and nothing beside it');
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, again: true })).ok, true, '"again" with no invite forgets nothing');
});

/** A panel's door to the stood service that keeps the routes it asked, and loses the answer of the next ask of `lose`. */
function countedApi(stood, ip) {
  const sent = [];
  const door = { lose: '' };
  const api = createStaffApi({
    base: 'https://accounts.invalid',
    storage: memoryStorage(),
    fetch: async (url, init) => {
      const answer = await stood.fetch(url, { ...init, headers: { ...init.headers, 'cf-connecting-ip': ip } });
      const path = new URL(url).pathname;
      sent.push(path);
      if (door.lose && path.endsWith(door.lose)) {
        door.lose = '';
        throw new Error('connection reset');
      }
      return answer;
    },
  });
  return { api, sent, door };
}

test('PANEL-SIGNIN an enrolment the service made, whose answer never came, is signed in on the next try and spends no new invite', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  await stood.registered('Newmod');
  await stood.staff('/v1/staff/mod/add', { handle: 'Newmod' }, stood.chief.session);
  const { api, sent, door } = countedApi(stood, '203.0.113.77');
  const store = memoryKeyStore();
  const io = { api, store, subtle };
  const invite = (await stood.staff('/v1/staff/invite', { handle: 'Newmod' }, stood.chief.session)).body.invite;
  door.lose = '/v1/staff/enroll';
  assert.deepEqual(await openSession(io, { handle: 'Newmod', password: STAFF_PASSWORD, invite }), { ok: false, error: 'offline' });
  const liveKeys = () => stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_keys k JOIN players p ON p.id = k.player_id WHERE p.handle = ? AND k.revoked_at IS NULL').get('Newmod').n;
  assert.deepEqual([liveKeys(), store.kept.get('key:newmod').enrolled], [1, false], 'the service holds the key; this browser does not know it');
  // a mistyped password on the way: one submit is one request, and the service counts one try for it
  sent.length = 0;
  for (let i = 0; i < 2; i++) assert.equal((await openSession(io, { handle: 'Newmod', password: 'not it at all', invite })).error, 'staff-login');
  assert.deepEqual(sent, ['/v1/staff/enroll', '/v1/staff/enroll'], 'no sign-in is sent after a refused enrolment');
  // the member presses again, the same invite still in the form: the invite is spent, the key is this account's
  // already, and the service opens its session on it in the one call
  const again = await openSession(io, { handle: 'Newmod', password: STAFF_PASSWORD, invite });
  assert.equal(again.ok, true, JSON.stringify(again));
  assert.deepEqual(sent.slice(2), ['/v1/staff/enroll']);
  assert.equal(api.session().handle, 'Newmod');
  assert.deepEqual([store.kept.get('key:newmod').enrolled, liveKeys()], [true, 1]);
  await api.close();
  sent.length = 0;
  assert.equal((await openSession(io, { handle: 'Newmod', password: STAFF_PASSWORD })).ok, true, 'and it signs in by its key from then on');
  assert.deepEqual(sent, ['/v1/staff/login']);

  // a refused enrolment on a new browser is one request too: a mistyped invite costs one try
  const plain = memoryKeyStore();
  sent.length = 0;
  for (let i = 0; i < 2; i++) assert.equal((await openSession({ api, store: plain, subtle }, { handle: 'Asynian', password: STAFF_PASSWORD, invite: 'AAAAA-BBBBB-CCCCC-DDDDD' })).error, 'staff-login');
  assert.deepEqual(sent, ['/v1/staff/enroll', '/v1/staff/enroll']);
  assert.deepEqual([...plain.kept.keys()], ['key:asynian'], 'and the key made for it is kept for the next try');
});

test('PANEL-SIGNIN a key the service will never enrol is forgotten, so the next try makes a new one', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  for (const handle of ['Lostmod', 'Sparemod']) {
    await stood.registered(handle);
    await stood.staff('/v1/staff/mod/add', { handle }, stood.chief.session);
  }
  const inviteFor = async (handle) => (await stood.staff('/v1/staff/invite', { handle }, stood.chief.session)).body.invite;
  const invitesOf = (handle) => stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_invites i JOIN players p ON p.id = i.player_id WHERE p.handle = ?').get(handle).n;
  /** An owner cuts the member off, which forgets every key of theirs, and invites them back. Answers the invite. */
  const startOver = async (handle) => {
    assert.equal((await stood.staff('/v1/staff/cut', { handle }, stood.chief.session)).status, 200);
    return inviteFor(handle);
  };
  // the enrolment's answer is lost, and an owner, asked to start the member over, forgets the key the service made
  const { api, sent, door } = countedApi(stood, '203.0.113.78');
  const store = memoryKeyStore();
  const io = { api, store, subtle };
  door.lose = '/v1/staff/enroll';
  assert.equal((await openSession(io, { handle: 'Lostmod', password: STAFF_PASSWORD, invite: await inviteFor('Lostmod') })).error, 'offline');
  const dead = store.kept.get('key:lostmod').pub;
  const fresh = await startOver('Lostmod');
  sent.length = 0;
  assert.equal((await openSession(io, { handle: 'Lostmod', password: STAFF_PASSWORD, invite: fresh })).error, 'key-taken', 'the service enrols that key never again');
  assert.deepEqual([store.kept.has('key:lostmod'), invitesOf('Lostmod'), sent], [false, 1, ['/v1/staff/enroll']], 'the browser forgets it, in the one request, and the invite is not spent');
  const back = await openSession(io, { handle: 'Lostmod', password: STAFF_PASSWORD, invite: fresh });
  assert.equal(back.ok, true, JSON.stringify(back));
  assert.notEqual(store.kept.get('key:lostmod').pub, dead, 'the next try enrols a new key');
  assert.deepEqual([store.kept.get('key:lostmod').enrolled, invitesOf('Lostmod')], [true, 0]);

  // the same for a spare: enrolled again, the answer lost, and every key forgotten once more
  const second = countedApi(stood, '203.0.113.79');
  const spareStore = memoryKeyStore();
  const spareIo = { api: second.api, store: spareStore, subtle };
  assert.equal((await openSession(spareIo, { handle: 'Sparemod', password: STAFF_PASSWORD, invite: await inviteFor('Sparemod') })).ok, true);
  await second.api.close();
  const invited = await startOver('Sparemod');
  assert.equal((await openSession(spareIo, { handle: 'Sparemod', password: STAFF_PASSWORD })).error, 'staff-key');
  second.door.lose = '/v1/staff/enroll';
  assert.equal((await openSession(spareIo, { handle: 'Sparemod', password: STAFF_PASSWORD, invite: invited, again: true })).error, 'offline');
  const own = spareStore.kept.get('key:sparemod').pub;
  const next = await startOver('Sparemod');
  assert.equal((await openSession(spareIo, { handle: 'Sparemod', password: STAFF_PASSWORD, invite: next, again: true })).error, 'key-taken');
  assert.deepEqual([[...spareStore.kept.keys()], spareStore.kept.get('key:sparemod').pub], [['key:sparemod'], own], 'the spare is forgotten, and the handle\'s own key is left');
  assert.equal((await openSession(spareIo, { handle: 'Sparemod', password: STAFF_PASSWORD, invite: next, again: true })).ok, true, 'and a new spare is enrolled');
  assert.deepEqual([[...spareStore.kept.keys()], spareStore.kept.get('key:sparemod').enrolled], [['key:sparemod'], true]);
});

test('PANEL-SIGNIN two tabs that enrol at once mark only the key the service took, and a record that is wrong has a way out', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  await stood.registered('Twotabs');
  await stood.staff('/v1/staff/mod/add', { handle: 'Twotabs' }, stood.chief.session);
  const inviteFor = async () => (await stood.staff('/v1/staff/invite', { handle: 'Twotabs' }, stood.chief.session)).body.invite;
  // one browser, so one key store. The first tab's enrolment is on its way when the second tab, which saw no key
  // either, makes its own under the same name.
  const store = memoryKeyStore();
  let release = () => {};
  const gate = new Promise((go) => {
    release = go;
  });
  const first = createStaffApi({
    base: 'https://accounts.invalid',
    storage: memoryStorage(),
    fetch: async (url, init) => {
      await gate;
      return stood.fetch(url, { ...init, headers: { ...init.headers, 'cf-connecting-ip': '203.0.113.80' } });
    },
  });
  const sending = openSession({ api: first, store, subtle }, { handle: 'Twotabs', password: STAFF_PASSWORD, invite: await inviteFor() });
  while (!store.kept.get('key:twotabs')?.last) await new Promise((go) => setTimeout(go, 5));
  const taken = store.kept.get('key:twotabs').pub;
  const other = await deviceKey('Twotabs', { store, subtle }).make();
  release();
  assert.equal((await sending).ok, true, 'the service took the first tab\'s key');
  assert.equal(stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_keys WHERE pub = ? AND revoked_at IS NULL').get(taken).n, 1);
  assert.deepEqual([store.kept.get('key:twotabs').pub, store.kept.get('key:twotabs').enrolled], [other, false], 'the record holds the second tab\'s key, which nobody enrolled: it is not marked');
  // so the browser asks for an invite again, and enrols the key it holds
  const api = apiOf(stood);
  const io = { api, store, subtle };
  assert.equal((await openSession(io, { handle: 'Twotabs', password: STAFF_PASSWORD })).error, 'need-invite');
  assert.equal((await openSession(io, { handle: 'Twotabs', password: STAFF_PASSWORD, invite: await inviteFor() })).ok, true);
  await api.close();

  // a record that says enrolled for a key the service does not hold: the sign-in is refused as a wrong password is,
  // and enrolling again, offered after that word too, is the way out
  assert.deepEqual([...ENROL_AGAIN_AFTER], ['staff-key', 'staff-login']);
  const wrong = memoryKeyStore();
  const stray = deviceKey('Twotabs', { store: wrong, subtle });
  await stray.markEnrolled(0, await stray.make());
  const lost = { api, store: wrong, subtle };
  const refused = await openSession(lost, { handle: 'Twotabs', password: STAFF_PASSWORD });
  assert.equal(refused.error, 'staff-login');
  assert.equal(ENROL_AGAIN_AFTER.includes(refused.error), true);
  assert.equal((await openSession(lost, { handle: 'Twotabs', password: STAFF_PASSWORD, invite: await inviteFor() })).error, 'staff-login', 'an invite alone signs with the key the record holds');
  const out = await openSession(lost, { handle: 'Twotabs', password: STAFF_PASSWORD, invite: await inviteFor(), again: true });
  assert.equal(out.ok, true, JSON.stringify(out));
  assert.deepEqual([[...wrong.kept.keys()], wrong.kept.get('key:twotabs').enrolled], [['key:twotabs'], true]);
});

test('PANEL-SIGNIN enrolling again keeps the old key until the service takes the new one', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const store = memoryKeyStore();
  const api = apiOf(stood);
  const io = { api, store, subtle };
  const invite = (await stood.staff('/v1/staff/invite', { handle: 'Asynian' }, stood.chief.session)).body.invite;
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, invite })).ok, true);
  await api.close();
  const pub = store.kept.get('key:asynian').pub;
  // a mistyped password, then "enrol again" with an invite that is no good: the service agrees to nothing
  assert.equal((await openSession(io, { handle: 'Asynian', password: 'a good long onee' })).error, 'staff-login');
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, invite, again: true })).error, 'staff-login');
  assert.deepEqual([store.kept.get('key:asynian').pub, store.kept.get('key:asynian').enrolled], [pub, true], 'the key the service knows is still this browser\'s');
  assert.notEqual(store.kept.get('spare:asynian').pub, pub, 'the new key waits beside it');
  assert.equal(stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_keys WHERE pub = ? AND revoked_at IS NULL').get(pub).n, 1);
  const back = await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD });
  assert.equal(back.ok, true, 'the right password signs in with the old key, and no invite');
  // with a good invite the waiting key is the one enrolled, and it takes the old one's place
  await api.close();
  const spare = store.kept.get('spare:asynian').pub;
  const fresh = (await stood.staff('/v1/staff/invite', { handle: 'Asynian' }, stood.chief.session)).body.invite;
  assert.equal((await openSession(io, { handle: 'Asynian', password: STAFF_PASSWORD, invite: fresh, again: true })).ok, true);
  assert.deepEqual([[...store.kept.keys()], store.kept.get('key:asynian').pub, store.kept.get('key:asynian').enrolled], [['key:asynian'], spare, true]);
});

test('PANEL-API a session the service ends is dropped, and a refusal is a sentence', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  let ended = 0;
  const storage = memoryStorage({ [SESSION_KEY]: JSON.stringify({ token: stood.asy.session, handle: 'Asynian', role: 'moderator', owner: false, expiresAt: Math.floor(Date.now() / 1000) + 600 }) });
  const api = apiOf(stood, storage, () => { ended += 1; });
  assert.equal((await api.call('/v1/staff/me')).ok, true);
  assert.equal((await api.call('/v1/staff/team')).error, 'staff-owner');
  assert.equal(api.session() !== null, true, 'a refused door does not end the session');
  stood.raw.prepare('DELETE FROM staff_sessions').run();
  assert.deepEqual([(await api.call('/v1/staff/me')).error, api.session(), ended, storage.getItem(SESSION_KEY)], ['staff-session', null, 1, null]);

  const stale = memoryStorage({ [SESSION_KEY]: JSON.stringify({ token: 'x', expiresAt: 5 }) });
  assert.equal(apiOf(stood, stale).session(), null, 'a session past its end is not read');
  assert.equal(apiOf(stood, memoryStorage({ [SESSION_KEY]: '{bad' })).session(), null);
  const down = createStaffApi({ fetch: async () => Promise.reject(new Error('down')), storage: memoryStorage() });
  assert.deepEqual(await down.call('/v1/staff/me'), { ok: false, error: 'offline' });

  assert.equal(refusalText('staff-claimed'), REFUSALS['staff-claimed']);
  assert.equal(refusalText({ error: 'something-new' }), 'Refused: something-new.');
  assert.equal(ACCOUNT_SERVICE, DEFAULT_ACCOUNT_SERVICE);
  // the panel asks one service: no address kept on the device moves it, and the page lets it connect nowhere else
  assert.deepEqual(['serviceBase', 'SERVICE_KEY'].filter((name) => name in panelApi), []);
  assert.equal(createStaffApi({ storage: memoryStorage({ 'dagger.account.service': 'https://other.example' }) }).base, ACCOUNT_SERVICE);
  // ... and to the relay the map's link opens (test/staff/panel_views.test.js holds the map to the same address)
  const page = readFileSync(new URL('../../staff/index.html', import.meta.url), 'utf8');
  assert.ok(page.includes(`connect-src 'self' ${ACCOUNT_SERVICE} ${DEFAULT_SERVER};`), 'the page may connect to the service and the relay, and nowhere else');
  assert.match(DEFAULT_SERVER, /^wss:\/\/[a-z0-9.-]+$/, 'a host alone, so the policy names it whole');
  assert.ok(NOT_TOLD.includes(`${STAFF_IDLE_S / 60} minutes`), 'a session nobody uses ends when the service says it does');
  assert.equal(SESSION_KEY, STAFF_SESSION_KEY, 'the key the panel keeps is the one a game tab drops');
});

test('PANEL-API a sign-out the service never heard is said so, and the tab lets go of the session all the same', async () => {
  const storage = memoryStorage({ [SESSION_KEY]: JSON.stringify({ token: 'tok', handle: 'Asynian', role: 'moderator', owner: false, expiresAt: Math.floor(Date.now() / 1000) + 600 }) });
  const down = createStaffApi({ fetch: async () => Promise.reject(new Error('down')), storage });
  assert.deepEqual([await down.close(), down.session(), storage.getItem(SESSION_KEY)], [{ ok: false, error: 'offline' }, null, null]);
});

test('PANEL-ROUTER an address is a path and its own query, and back', () => {
  assert.deepEqual(readHash(''), { path: '/home', parts: ['home'], query: {} });
  assert.deepEqual(readHash('#/case/abc?from=reports'), { path: '/case/abc', parts: ['case', 'abc'], query: { from: 'reports' } });
  assert.deepEqual(readHash('#/tool/v1/staff/notes?target=x%20y').parts, ['tool', 'v1', 'staff', 'notes']);
  assert.equal(readHash('#/tool/v1/staff/notes?target=x%20y').query.target, 'x y');
  assert.equal(hashFor('/players', { q: 'a b', from: null, empty: '' }), '#/players?q=a+b');
  assert.equal(hashFor('/home'), '#/home');
  // an address that is no escaped text names no page, and reading it throws nothing
  for (const hash of ['#/case/%', '#/player/%E0%A4%A', '#/tool/v1/%zz/notes?target=x']) assert.deepEqual(readHash(hash).parts, [], hash);
  assert.equal(readHash('#/tool/v1/staff/notes?target=%zz').query.target, '%zz', 'a query is read as the browser reads it');
});

test('PANEL-BRIDGE the game\'s staff words reach the panel that framed it, and the panel\'s are spoken on the game\'s own window', async () => {
  const pages = pagesFake();
  const panelPage = pages.page();
  const game = pages.page({ search: '?staff=1', parent: panelPage });
  const origin = game.self.location.origin;
  const asked = [];
  const call = async (path, body) => {
    asked.push([path, body]);
    if (path === '/v1/staff/follow') return { ok: true, data: { token: 'tok-1' } };
    if (path === '/v1/staff/hide') return { ok: true, data: { hidden: body.on } };
    if (path === '/v1/staff/cases') return { ok: true, data: { cases: [{ target: 'a'.repeat(24), level: 'high', why: ['threat', 'wave'] }] } };
    if (path === '/v1/staff/watch') return { ok: true, data: { watch: [{ sub: 'b'.repeat(24), name: 'Watched', at: 5 }] } };
    return { ok: false, error: 'server' };
  };
  const panel = createPanelBridge({ call, win: panelPage.self });
  const tab = panel.frame({ contentWindow: pages.view(game, panelPage) });
  const hooks = [];
  panel.on('hook', (said, from) => hooks.push([said.v, from]));
  assert.equal(staffBridgeWanted(game.self), true);
  const stop = startStaffBridge(game.self);
  await pages.settle();
  assert.deepEqual(panel.tabs(), [tab]);

  panel.send({ dfoStaff: 'hook?' });
  await pages.settle();
  assert.deepEqual(game.spoken.at(-1), { dfoStaff: 'hook?' }, 'spoken on the game\'s window, to its own origin');
  game.self.postMessage({ dfoStaff: 'hook', v: 1 }, origin);
  await pages.settle();
  assert.deepEqual(hooks, [[1, tab]]);

  game.self.postMessage({ dfoStaff: 'token', sub: 's'.repeat(24), room: 'cell:1,2' }, origin);
  await pages.settle();
  assert.deepEqual(asked.at(-1), ['/v1/staff/follow', { sub: 's'.repeat(24), room: 'cell:1,2' }], 'minted on the staff session, by the panel');
  assert.deepEqual(game.spoken.at(-1), { dfoStaff: 'token', sub: 's'.repeat(24), room: 'cell:1,2', tok: 'tok-1' });
  assert.equal(asked.filter(([path]) => path === '/v1/staff/follow').length, 1, 'the answer is not carried back as a new ask');

  game.self.postMessage({ dfoStaff: 'hide', on: true }, origin);
  await pages.settle();
  assert.deepEqual(asked.at(-1), ['/v1/staff/hide', { on: true }]);
  assert.deepEqual(game.spoken.slice(-2), [{ dfoStaff: 'hide', on: true, ok: true }, { dfoStaff: 'relink' }]);

  game.self.postMessage({ dfoStaff: 'tags?' }, origin);
  await pages.settle();
  const tags = game.spoken.at(-1);
  assert.equal(tags.dfoStaff, 'tags');
  assert.deepEqual(tags.list, [{ sub: 'a'.repeat(24), level: 'high', why: 'threat,wave', watch: false }, { sub: 'b'.repeat(24), level: null, why: '', watch: true }]);
  const before = asked.length;
  game.self.postMessage({ dfoStaff: 'tags?' }, origin);
  await pages.settle();
  assert.equal(asked.length, before, `the tags are kept ${TAGS_KEPT_MS / 1000} s`);

  game.self.postMessage({ other: 'word' }, origin);
  await pages.settle();
  stop();
  await pages.settle();
  assert.deepEqual(panel.tabs(), []);
  panel.close();
  assert.ok(BRIDGE_ECHO_MAX > 8);
  assert.equal(STAFF_BRIDGE_MARK, 'dfoStaffBridge');
});

test('PANEL-BRIDGE a page the panel did not ask for is not heard, and is told nothing', async () => {
  const pages = pagesFake();
  const panelPage = pages.page();
  const game = pages.page({ search: '?staff=1', parent: panelPage });
  const origin = game.self.location.origin;
  const asked = [];
  const panel = createPanelBridge({ call: async (path, body) => (asked.push([path, body]), { ok: true, data: { token: 'tok', hidden: true } }), win: panelPage.self });
  panel.frame({ contentWindow: pages.view(game, panelPage) });
  startStaffBridge(game.self);
  await pages.settle();
  const spokenBefore = game.spoken.length;
  // another page of the same site, in a tab of its own: it asks the panel for a follow token and to unhide the staff
  // member, and it tells the game to let go, each in the bridge's own words
  const stranger = pages.page();
  const toPanel = pages.view(panelPage, stranger);
  toPanel.postMessage({ dfoStaffBridge: 1, said: { dfoStaff: 'token', sub: 'v'.repeat(24), room: 'cell:9,9' } }, origin);
  toPanel.postMessage({ dfoStaffBridge: 1, said: { dfoStaff: 'hide', on: false } }, origin);
  toPanel.postMessage({ dfoStaffBridge: 1, said: { dfoStaff: 'tags?' } }, origin);
  toPanel.postMessage({ dfoStaffBridge: 1, said: { dfoStaff: 'bridge', on: true } }, origin);
  pages.view(game, stranger).postMessage({ dfoStaffBridge: 1, said: { dfoStaff: 'unlock' } }, origin);
  pages.view(game, stranger).postMessage({ dfoStaff: 'unlock' }, origin);
  await pages.settle();
  assert.deepEqual(asked, [], 'the panel asks the service nothing for it');
  assert.equal(panel.tabs().length, 1, 'and it is no game page of the panel\'s');
  assert.equal(game.spoken.length, spokenBefore, 'the game speaks none of its words on its own window');
  // a page of another site that frames the game is its parent, and still learns nothing: its origin is not the game's
  const elsewhere = pages.page({ at: 'https://evil.example' });
  const framed = pages.page({ search: '?staff=1', parent: elsewhere });
  const heard = [];
  elsewhere.self.addEventListener('message', (event) => heard.push(event.data));
  startStaffBridge(framed.self);
  framed.self.postMessage({ dfoStaff: 'hook', v: 1 }, origin);
  await pages.settle();
  assert.deepEqual(heard, [], 'every word is posted to the game\'s own origin only');
});

test('PANEL-BRIDGE a tab the panel opened is spoken to alone, and a page nobody asked for starts no bridge', async () => {
  const pages = pagesFake();
  const panelPage = pages.page();
  const panel = createPanelBridge({ call: async () => ({ ok: false }), win: panelPage.self });
  const one = panel.open('../play/?staff=1');
  const two = panel.open('../play/?staff=1');
  const [first, second] = panelPage.opened;
  assert.deepEqual([first.self.location.search, staffBridgeWanted(first.self)], ['?staff=1', true]);
  startStaffBridge(first.self);
  startStaffBridge(second.self);
  await pages.settle();
  assert.deepEqual(panel.tabs(), [one, two]);
  panel.send({ dfoStaff: 'unlock' }, two);
  await pages.settle();
  assert.deepEqual([first.spoken.length, second.spoken.at(-1)], [0, { dfoStaff: 'unlock' }]);
  panel.send({ dfoStaff: 'relink' });
  await pages.settle();
  assert.deepEqual([first.spoken.at(-1), second.spoken.at(-1)], [{ dfoStaff: 'relink' }, { dfoStaff: 'relink' }]);
  second.self.closed = true;
  panel.send({ dfoStaff: 'relink' });
  assert.deepEqual(panel.tabs(), [one], 'a tab that was closed is forgotten');
  panel.drop(one);
  assert.deepEqual(panel.tabs(), []);

  assert.equal(staffBridgeWanted(pages.page().self), false);
  assert.equal(staffBridgeWanted(pages.page({ search: '?staff=1' }).self), false, 'the address alone starts nothing: a window must have asked for the page');
  assert.equal(staffBridgeWanted(pages.page({ parent: panelPage }).self), false, 'nor does a frame whose address does not ask');
  assert.equal(startStaffBridge(pages.page({ search: '?staff=1' }).self), null);
  assert.equal(startStaffBridge(pages.page({ search: '?staff=1', parent: panelPage, at: 'null' }).self), null);
  assert.equal(createPanelBridge({ call: async () => ({}), win: null }), null);
  panelPage.self.open = () => null;
  assert.equal(panel.open('../play/?staff=1'), null, 'a tab the browser would not open is no game page');
  assert.deepEqual((await staffTags(async () => ({ ok: false }))).list, []);
});

test('PANEL-BRIDGE the tags are read from what the service answers: every page of cases, the watchlist, and the member\'s view settings', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const asked = [];
  const call = async (path, body = {}) => {
    asked.push([path, body]);
    const answer = await stood.staff(path, body, stood.asy.session);
    return answer.status === 200 ? { ok: true, data: answer.body } : { ok: false, error: answer.body?.error ?? 'server', status: answer.status };
  };
  // more open cases than one page of the service's list holds, each on an account of its own
  const at = Math.floor(Date.now() / 1000);
  const reported = [];
  for (let i = 0; i < CASES_PAGE + 5; i++) {
    const who = await stood.registered(`Reported${i}`);
    reported.push(who.id);
    stood.raw.prepare("INSERT INTO mod_cases (id, target, source, status, opened_at, updated_at, reports, credible, ai_state, discord_state, kind) VALUES (?, ?, 'report', 'open', ?, ?, 1, 1, 'off', 'off', 'chat')").run(`case-${i}`, who.id, at - 300 - i, at - 60);
  }
  assert.equal((await call('/v1/staff/watch/add', { target: stood.sylvia.id })).ok, true);
  assert.equal((await call('/v1/staff/settings/save', { settings: { nameplates: { dist: 350, esp: false, lines: false } } })).ok, true);
  asked.length = 0;

  const tags = await staffTags(call);
  assert.deepEqual(tags.list.filter((row) => !row.watch).map((row) => row.sub).sort(), [...reported].sort(), 'every open case is tagged, past the first page');
  assert.deepEqual(tags.list.filter((row) => row.watch), [{ sub: stood.sylvia.id, level: null, why: '', watch: true }], 'a watched account is read by the name the service gives it');
  assert.deepEqual([tags.dist, tags.esp, tags.lines], [350, false, false], 'the view settings are the member\'s own, from where the service keeps them');
  assert.deepEqual(asked.filter(([path]) => path === '/v1/staff/cases').map(([, body]) => body), [{ poll: true }, { poll: true, from: CASES_PAGE }], 'each page asked as a poll');
  assert.ok(asked.every(([, body]) => body.poll === true), 'a read of the tags never keeps the session alive');
  // the game keeps what it was sent
  const kept = validTags({ dfoStaff: 'tags', ...tags });
  assert.deepEqual([kept.dist, kept.esp, kept.lines, kept.flags.size], [350, false, false, reported.length + 1]);
  assert.equal(kept.flags.get(stood.sylvia.id).watch, true);
  assert.ok(reported.every((sub) => kept.flags.get(sub)?.level), 'each case at its level');
  // a member with no settings kept sees the game's defaults, and the rows never pass what the game reads
  const other = async (path, body = {}) => {
    const answer = await stood.staff(path, body, stood.tab.session);
    return { ok: answer.status === 200, data: answer.body };
  };
  const plain = await staffTags(other);
  assert.deepEqual([plain.dist, plain.esp, plain.lines], [undefined, true, true]);
  assert.equal(TAG_ROWS_MAX, TAGS_MAX);
  assert.ok(CASE_PAGES_MAX * CASES_PAGE >= TAGS_MAX, 'the pages read hold every row the game reads');
});

test('PANEL-BRIDGE a tab the panel opens is born without the staff session, and the panel keeps its own', async () => {
  const pages = pagesFake();
  const session = JSON.stringify({ token: 'tok', handle: 'Asynian' });
  const panelPage = pages.page({ session: { [STAFF_SESSION_KEY]: session, other: 'kept' }, name: STAFF_PANEL_TAB });
  const panel = createPanelBridge({ call: async () => ({ ok: false }), win: panelPage.self });
  // a browser hands a tab opened from a page a copy of that page's tab storage, as it stands at the call
  const name = panel.open('../play/?staff=1');
  const tab = panelPage.opened[0];
  assert.equal(tab.self.sessionStorage.getItem(STAFF_SESSION_KEY), null, 'the tab holds no copy, from its first moment');
  assert.equal(tab.self.sessionStorage.getItem('other'), 'kept', 'the rest of the storage is copied as a browser copies it');
  assert.equal(panelPage.self.sessionStorage.getItem(STAFF_SESSION_KEY), session, 'the panel\'s own tab keeps its session');
  // the game starts there, and its bridge never does (no WebGL, a module that did not arrive, the panel's tab closed):
  // there was never a copy to drop, and the tab still has its opener for the bridge
  gameEntryDrop().run(tab.self);
  assert.equal(tab.self.sessionStorage.getItem(STAFF_SESSION_KEY), null);
  startStaffBridge(tab.self);
  await pages.settle();
  assert.deepEqual(panel.tabs(), [name], 'the tab kept its opener, so its bridge reaches the panel');
  assert.equal(panelPage.self.sessionStorage.getItem(STAFF_SESSION_KEY), session);
  // a tab the browser would not open, and an open that throws: the session is back in the panel's storage either way
  panelPage.self.open = () => null;
  assert.equal(panel.open('../play/?staff=1'), null);
  assert.equal(panelPage.self.sessionStorage.getItem(STAFF_SESSION_KEY), session);
  panelPage.self.open = () => {
    assert.equal(panelPage.self.sessionStorage.getItem(STAFF_SESSION_KEY), null, 'out of the storage for the length of the call');
    throw new Error('refused');
  };
  assert.throws(() => panel.open('../play/?staff=1'), /refused/);
  assert.equal(panelPage.self.sessionStorage.getItem(STAFF_SESSION_KEY), session);
  // a panel that holds no session puts none back, and one that reaches no storage opens its tab all the same
  const signedOut = pages.page();
  createPanelBridge({ call: async () => ({ ok: false }), win: signedOut.self }).open('../play/?staff=1');
  assert.deepEqual([[...signedOut.self.sessionStorage.kept.keys()], signedOut.opened.length], [[], 1]);
  const bare = pages.page();
  Object.defineProperty(bare.self, 'sessionStorage', { get: () => { throw new Error('denied'); } });
  assert.equal(typeof createPanelBridge({ call: async () => ({ ok: false }), win: bare.self }).open('../play/?staff=1'), 'string');
});

test('PANEL-BRIDGE the game drops a copied staff session first thing as it starts, and never the panel\'s own', async () => {
  const session = JSON.stringify({ token: 'tok', handle: 'Asynian' });
  const entry = gameEntryDrop();
  // the entry's lines run before anything that can fail: no canvas, no renderer, no module asked for, nothing waited on
  assert.match(entry.before, /^ {2}installFramePacer\(\);[^\n]*\n(?: {2}\/\/[^\n]*\n)*$/, 'only the frame pacer, which a browser tab does not install, runs ahead of them');
  for (const word of ['import(', 'await ', 'new Renderer(', 'getElementById']) assert.equal(entry.before.includes(word), false, word);
  assert.ok(entry.lines.includes(`'${STAFF_SESSION_KEY}'`) && entry.lines.includes(`'${STAFF_PANEL_TAB}'`), 'by the key and the tab name the panel and the bridge use');

  // each way a game page can stand, and whether a staff session in its tab's storage is a copy to drop
  const pages = pagesFake();
  const held = { [STAFF_SESSION_KEY]: session, other: 'kept' };
  const holder = () => pages.page({ session: held });
  const ways = [
    ['a tab opened from a tab that holds a session, by a page that took nothing out', (from) => {
      from.self.open('../play/?staff=1');
      return from.opened[0];
    }, true],
    ['a frame of the panel, which shares the panel\'s storage', (from) => pages.page({ search: '?staff=1', parent: from }), false],
    ['the panel\'s own tab, which another page opened, taken to the game by its address', () => {
      const tab = pages.page({ opener: pages.page(), name: STAFF_PANEL_TAB, session: held });
      tab.goTo('?staff=1');
      return tab;
    }, false],
    ['a tab nobody opened', () => pages.page({ search: '?staff=1', session: held }), false],
    ['a tab a page opened, whose address does not ask', (from) => pages.page({ opener: from }), false],
  ];
  for (const [what, make, dropped] of ways) {
    for (const [by, drop] of [['the entry', (win) => entry.run(win)], ['the bridge as it starts', (win) => startStaffBridge(win)], ['the bridge\'s own rule', (win) => dropCopiedSession(win)]]) {
      const from = holder();
      const page = make(from);
      assert.equal(page.self.sessionStorage.getItem(STAFF_SESSION_KEY), session, `${what}: it holds one to begin with`);
      assert.equal(holdsCopiedSession(page.self), dropped, what);
      drop(page.self);
      assert.equal(page.self.sessionStorage.getItem(STAFF_SESSION_KEY), dropped ? null : session, `${what}, by ${by}`);
      assert.equal(page.self.sessionStorage.getItem('other'), 'kept', 'nothing else in the tab\'s storage is touched');
      assert.equal(from.self.sessionStorage.getItem(STAFF_SESSION_KEY), session, 'and the tab it was copied from keeps its own');
    }
  }
  // the copy is gone before the bridge speaks its first word
  const opener = holder();
  opener.self.open('../play/?staff=1');
  const tab = opener.opened[0];
  const heard = [];
  opener.self.addEventListener('message', (event) => heard.push([tab.self.sessionStorage.getItem(STAFF_SESSION_KEY), event.data?.[STAFF_BRIDGE_MARK]]));
  startStaffBridge(tab.self);
  await pages.settle();
  assert.deepEqual(heard[0], [null, 1]);
  // a tab that reaches no storage starts, and starts its bridge, all the same
  const bare = pages.page({ search: '?staff=1', opener: holder() });
  Object.defineProperty(bare.self, 'sessionStorage', { get: () => { throw new Error('denied'); } });
  assert.doesNotThrow(() => entry.run(bare.self));
  assert.equal(typeof startStaffBridge(bare.self), 'function');
});

test('PANEL-EYES a game page the panel asked for is still one after it returns to the title menu', async () => {
  const { exitToTitleMenu } = await import('../../src/scenes/shared.js');
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  const log = console.log;
  console.log = () => {};
  try {
    const go = (search) => {
      globalThis.location = { pathname: '/play/', search, href: '' };
      exitToTitleMenu();
      return globalThis.location.href;
    };
    assert.equal(go('?staff=1&online&preset=3'), '/play/?staff=1', 'the staff word is kept, and nothing else of the query');
    assert.equal(go('?staff'), '/play/?staff=1');
    assert.equal(go('?online&preset=3'), '/play/', 'a player\'s page returns to the bare address, as before');
    assert.equal(go(''), '/play/');
    assert.equal(staffBridgeWanted({ location: { search: new URL(go('?staff=1'), 'https://play.example.test').search }, parent: {}, opener: null }), true, 'so the bridge starts again there');
    delete globalThis.location;
    assert.doesNotThrow(() => exitToTitleMenu(), 'a host with no address has nowhere to go, and says so');
  } finally {
    console.log = log;
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete globalThis.location;
  }
});
