// The Staff Panel's own logic: the browser's staff key, enrolling and signing in over the real service, the session a
// tab holds, the address it reads, and the bridge between the panel and a game page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standStaff, STAFF_PASSWORD } from '../staffRig.mjs';
import { memoryKeyStore, memoryStorage, channelHub, gameWindow } from '../panelRig.mjs';
import { staffWords as serverWords, STAFF_SESSION_HEADER, STAFF_KEYS_MAX } from '../../server-account/src/staff.js';
import { staffWords, deviceKey, keysSupported } from '../../staff/app/panelKey.js';
import { createStaffApi, refusalText, serviceBase, SESSION_HEADER, SESSION_KEY, ACCOUNT_SERVICE, SERVICE_KEY, REFUSALS } from '../../staff/app/panelApi.js';
import { openSession } from '../../staff/app/panelSignIn.js';
import { readHash, hashFor } from '../../staff/app/panelRouter.js';
import { createPanelBridge, staffTags, TAGS_KEPT_MS } from '../../staff/app/panelBridge.js';
import { startStaffBridge, staffBridgeWanted, STAFF_CHANNEL, STAFF_BRIDGE_KEY, BRIDGE_ECHO_MAX } from '../../src/net/staffBridge.js';
import { DEFAULT_ACCOUNT_SERVICE, SERVICE_KEY as GAME_SERVICE_KEY } from '../../src/net/accountClient.js';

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
  await key.markEnrolled();
  assert.equal(await key.enrolled(), true);
  await key.forget();
  assert.equal(await key.held(), false);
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
  assert.equal(SERVICE_KEY, GAME_SERVICE_KEY);
  assert.equal(serviceBase(memoryStorage({ [SERVICE_KEY]: 'https://other.example' })), 'https://other.example');
  assert.equal(serviceBase(memoryStorage({ [SERVICE_KEY]: 'javascript:alert(1)' })), ACCOUNT_SERVICE);
});

test('PANEL-ROUTER an address is a path and its own query, and back', () => {
  assert.deepEqual(readHash(''), { path: '/home', parts: ['home'], query: {} });
  assert.deepEqual(readHash('#/case/abc?from=reports'), { path: '/case/abc', parts: ['case', 'abc'], query: { from: 'reports' } });
  assert.deepEqual(readHash('#/tool/v1/staff/notes?target=x%20y').parts, ['tool', 'v1', 'staff', 'notes']);
  assert.equal(readHash('#/tool/v1/staff/notes?target=x%20y').query.target, 'x y');
  assert.equal(hashFor('/players', { q: 'a b', from: null, empty: '' }), '#/players?q=a+b');
  assert.equal(hashFor('/home'), '#/home');
});

test('PANEL-BRIDGE the game\'s staff words reach the panel, and the panel\'s are spoken on the game\'s own window', async () => {
  const hub = channelHub();
  const win = gameWindow();
  const asked = [];
  const call = async (path, body) => {
    asked.push([path, body]);
    if (path === '/v1/staff/follow') return { ok: true, data: { token: 'tok-1' } };
    if (path === '/v1/staff/hide') return { ok: true, data: { hidden: body.on } };
    if (path === '/v1/staff/cases') return { ok: true, data: { cases: [{ target: 'a'.repeat(24), level: 'high', why: ['threat', 'wave'] }] } };
    if (path === '/v1/staff/watch') return { ok: true, data: { watch: [{ target: 'b'.repeat(24) }] } };
    return { ok: false, error: 'server' };
  };
  const storage = memoryStorage();
  const panel = createPanelBridge({ call, Channel: hub.Channel, storage });
  assert.equal(storage.getItem(STAFF_BRIDGE_KEY), '1', 'game pages on this device are told to start their bridge');
  const hooks = [];
  panel.on('hook', (said, tab) => hooks.push([said.v, tab]));
  const stop = startStaffBridge(win, { Channel: hub.Channel, tab: 'tab-1' });
  await hub.settle();
  assert.deepEqual(panel.tabs(), ['tab-1']);

  panel.send({ dfoStaff: 'hook?' });
  await hub.settle();
  assert.deepEqual(win.heard.at(-1), { dfoStaff: 'hook?' }, 'spoken on the game\'s window, to its own origin');
  win.postMessage({ dfoStaff: 'hook', v: 1 }, win.location.origin);
  await hub.settle();
  assert.deepEqual(hooks, [[1, 'tab-1']]);

  win.postMessage({ dfoStaff: 'token', sub: 's'.repeat(24), room: 'cell:1,2' }, win.location.origin);
  await hub.settle();
  assert.deepEqual(asked.at(-1), ['/v1/staff/follow', { sub: 's'.repeat(24), room: 'cell:1,2' }], 'minted on the staff session, by the panel');
  assert.deepEqual(win.heard.at(-1), { dfoStaff: 'token', sub: 's'.repeat(24), room: 'cell:1,2', tok: 'tok-1' });
  assert.equal(asked.filter(([path]) => path === '/v1/staff/follow').length, 1, 'the answer is not carried back as a new ask');

  win.postMessage({ dfoStaff: 'hide', on: true }, win.location.origin);
  await hub.settle();
  assert.deepEqual(asked.at(-1), ['/v1/staff/hide', { on: true }]);
  assert.deepEqual(win.heard.slice(-2), [{ dfoStaff: 'hide', on: true, ok: true }, { dfoStaff: 'relink' }]);

  win.postMessage({ dfoStaff: 'tags?' }, win.location.origin);
  await hub.settle();
  const tags = win.heard.at(-1);
  assert.equal(tags.dfoStaff, 'tags');
  assert.deepEqual(tags.list, [{ sub: 'a'.repeat(24), level: 'high', why: 'threat,wave', watch: false }, { sub: 'b'.repeat(24), level: null, why: '', watch: true }]);
  const before = asked.length;
  win.postMessage({ dfoStaff: 'tags?' }, win.location.origin);
  await hub.settle();
  assert.equal(asked.length, before, `the tags are kept ${TAGS_KEPT_MS / 1000} s`);

  win.postMessage({ other: 'word' }, win.location.origin);
  win.postMessage({ dfoStaff: 'act', act: 'follow', sub: 'x' }, 'https://evil.example');
  await hub.settle();
  stop();
  await hub.settle();
  assert.deepEqual(panel.tabs(), []);
  panel.close();
  assert.equal(storage.getItem(STAFF_BRIDGE_KEY), null);
  assert.ok(BRIDGE_ECHO_MAX > 8);
  assert.equal(STAFF_CHANNEL, 'dfo-staff');
});

test('PANEL-BRIDGE one game tab is spoken to alone, and a page starts its bridge only where asked', async () => {
  const hub = channelHub();
  const one = gameWindow();
  const two = gameWindow();
  const panel = createPanelBridge({ call: async () => ({ ok: false }), Channel: hub.Channel });
  startStaffBridge(one, { Channel: hub.Channel, tab: 'one' });
  startStaffBridge(two, { Channel: hub.Channel, tab: 'two' });
  await hub.settle();
  panel.send({ dfoStaff: 'unlock' }, 'two');
  await hub.settle();
  assert.deepEqual([one.heard.length, two.heard.at(-1)], [0, { dfoStaff: 'unlock' }]);
  panel.send({ dfoStaff: 'relink' });
  await hub.settle();
  assert.deepEqual([one.heard.at(-1), two.heard.at(-1)], [{ dfoStaff: 'relink' }, { dfoStaff: 'relink' }]);

  assert.equal(staffBridgeWanted(gameWindow()), false);
  assert.equal(staffBridgeWanted(gameWindow({ search: '?staff=1' })), true);
  assert.equal(staffBridgeWanted(gameWindow({ storage: memoryStorage({ [STAFF_BRIDGE_KEY]: '1' }) })), true);
  assert.equal(staffBridgeWanted({ location: { search: '' }, get localStorage() { throw new Error('private'); } }), false);
  assert.equal(startStaffBridge(gameWindow({ origin: 'null' }), { Channel: hub.Channel }), null);
  assert.equal(startStaffBridge(gameWindow(), { Channel: null }), null);
  assert.equal(createPanelBridge({ call: async () => ({}), Channel: null }), null);
  assert.deepEqual((await staffTags(async () => ({ ok: false }))).list, []);
});
