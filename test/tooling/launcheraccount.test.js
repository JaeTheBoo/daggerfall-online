// The launcher's account (app/lib/launcherAccount.cjs) against the real account service and the app's real file store:
// a sign-in there is the game's sign-in, the page's view never carries a secret, and a session the service refuses is
// let go.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

import { standService } from '../accountDb.mjs';
import { DEFAULT_ACCOUNT_SERVICE, SERVICE_KEY, SESSION_KEY, serviceBase, storedSession } from '../../src/net/accountClient.js';
import { ACCOUNT_PAGE } from '../../src/ui/enhanced/signInElsewhere.js';

const require = createRequire(import.meta.url);
const launcherAccount = require('../../app/lib/launcherAccount.cjs');
const { createFileStorage } = require('../../app/lib/fileStorage.cjs');

/** The service, a fresh userData folder, and the launcher's account over both. */
async function standLauncher(vars = {}) {
  const service = await standService(vars);
  const root = mkdtempSync(join(tmpdir(), 'launcher-account-'));
  const opened = [];
  const asked = [];
  const account = launcherAccount.createLauncherAccount({
    storage: createFileStorage(root),
    fetchFn: (url, init) => {
      asked.push(url);
      return service.fetch(url, init);
    },
    openExternal: (url) => opened.push(url),
    sleep: async () => {},
  });
  /** The account read, as the game asks it: a GET with the session in its header. */
  const read = async (secret) => {
    const res = await service.fetch('https://accounts.invalid/v1/account', { headers: { authorization: `Bearer ${secret}` } });
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  return { service, root, account, opened, asked, read, done: () => rmSync(root, { recursive: true, force: true }) };
}

test('launcher account: the constants it restates are the game\'s own', () => {
  assert.equal(launcherAccount.SESSION_KEY, SESSION_KEY);
  assert.equal(launcherAccount.SERVICE_KEY, SERVICE_KEY);
  assert.equal(launcherAccount.DEFAULT_ACCOUNT_SERVICE, DEFAULT_ACCOUNT_SERVICE);
  assert.equal(launcherAccount.ACCOUNT_PAGE, ACCOUNT_PAGE, 'the game\'s account page, so a link begun there comes back where the player is signed in');
  for (const url of Object.values(launcherAccount.ACCOUNT_LINKS)) assert.ok(url.startsWith(ACCOUNT_PAGE), url);
});

test('launcher account: a sign-in writes the session the game reads, says who, and never shows the secret', async () => {
  const stand = await standLauncher();
  try {
    await stand.service.registered('Avel');
    await stand.account.check();
    assert.equal(stand.account.view().status, 'out');
    await stand.account.signIn('Avel', 'not the password');
    assert.equal(stand.account.view().status, 'out');
    assert.match(stand.account.view().error, /do not match/);
    await stand.account.signIn('  Avel ', 'a good long one');
    const view = stand.account.view();
    assert.equal(view.status, 'in');
    assert.equal(view.name, 'Avel');
    assert.equal(view.error, '');
    // the game's own reader, over a store of its own on the same folder, finds the session
    const session = storedSession(createFileStorage(stand.root));
    assert.ok(session?.secret);
    assert.equal(session.kind, 'linked');
    assert.ok(!JSON.stringify(view).includes(session.secret), 'the page never holds the session');
    assert.ok(!JSON.stringify(view).includes('a good long one'));
    const devices = await stand.read(session.secret);
    assert.ok(devices.body.devices.some((d) => d.label === launcherAccount.DEVICE_LABEL), 'the device list names the app');
  } finally {
    stand.done();
  }
});

test('launcher account: Link Discord opens the bot\'s address in the browser, only where the service offers it and the password is proved', async () => {
  const off = await standLauncher();
  try {
    await off.service.registered('Avel');
    await off.account.signIn('Avel', 'a good long one');
    assert.equal(off.account.view().discord.canLink, false, 'no BOT_URL: the launcher offers no link');
    await off.account.linkDiscord('a good long one');
    assert.deepEqual(off.opened, []);
    assert.match(off.account.view().error, /not ready yet/);
  } finally {
    off.done();
  }
  const on = await standLauncher({ BOT_URL: 'https://bot.test' });
  try {
    await on.service.registered('Avel');
    await on.account.signIn('Avel', 'a good long one');
    assert.equal(on.account.view().discord.canLink, true);
    // a link is a way in: the account proves its password first, and a wrong one opens nothing
    await on.account.linkDiscord('');
    assert.match(on.account.view().error, /Type your password/);
    await on.account.linkDiscord('not the password');
    assert.match(on.account.view().error, /do not match/);
    assert.deepEqual(on.opened, []);
    await on.account.linkDiscord('a good long one');
    assert.equal(on.opened.length, 1);
    assert.match(on.opened[0], /^https:\/\/bot\.test\/v1\/link\/discord\?state=/);
    assert.equal(on.account.view().linkOpened, true);
    assert.ok(!JSON.stringify(on.account.view()).includes('state='), 'the address is the browser\'s alone');
  } finally {
    on.done();
  }
});

test('launcher account: sign-out tells the service and forgets the session; a refused session is let go', async () => {
  const stand = await standLauncher();
  try {
    await stand.service.registered('Avel');
    await stand.account.signIn('Avel', 'a good long one');
    const secret = storedSession(createFileStorage(stand.root)).secret;
    await stand.account.signOut();
    assert.equal(stand.account.view().status, 'out');
    assert.equal(storedSession(createFileStorage(stand.root)), null);
    assert.equal((await stand.read(secret)).status, 401, 'the service ended the session');

    await stand.account.signIn('Avel', 'a good long one');
    const kept = storedSession(createFileStorage(stand.root)).secret;
    await stand.service.call('/v1/auth/logout', { all: true }, kept);   // signed out everywhere, from another device
    await stand.account.check();
    assert.equal(stand.account.view().status, 'out');
    assert.match(stand.account.view().note, /signed out/);
    assert.equal(storedSession(createFileStorage(stand.root)), null);
  } finally {
    stand.done();
  }
});

test('launcher account: the sign-in line is waited out; a service that does not answer keeps the session', async () => {
  const root = mkdtempSync(join(tmpdir(), 'launcher-account-'));
  try {
    const storage = createFileStorage(root);
    const waits = [];
    let busy = 2;
    const answer = (status, body) => ({ ok: status < 300, status, json: async () => body });
    let down = false;
    const account = launcherAccount.createLauncherAccount({
      storage,
      fetchFn: async (url) => {
        if (down) throw new TypeError('fetch failed');
        if (url.endsWith('/v1/auth/login')) return busy-- > 0 ? answer(503, { error: 'queue', position: 4, wait: 2500 }) : answer(200, { id: 'a', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'sec' });
        if (url.endsWith('/v1/account')) return answer(200, { account: { kind: 'linked', handle: 'Avel' }, discord: null });
        return answer(404, { error: 'not-found' });
      },
      openExternal: () => {},
      sleep: async (ms) => { waits.push(ms); },
    });
    await account.signIn('Avel', 'pw');
    assert.deepEqual(waits, [2500, 2500]);
    assert.equal(account.view().status, 'in');
    down = true;
    await account.check();
    assert.equal(account.view().status, 'in', 'the game still holds the session');
    assert.match(account.view().note, /did not answer/);
    assert.ok(storedSession(storage));
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('launcher account: a guest on this PC is named before a sign-in leaves it behind, and the first press only warns', async () => {
  const stand = await standLauncher();
  try {
    await stand.service.registered('Avel');
    const guest = await stand.service.guest();
    const storage = createFileStorage(stand.root);
    storage.setItem(SESSION_KEY, JSON.stringify({ id: guest.id, name: guest.name, kind: 'guest', sessionId: guest.sessionId, secret: guest.secret }));
    await stand.account.check();
    assert.equal(stand.account.view().status, 'out');
    assert.match(stand.account.view().note, /guest account/);
    await stand.account.signIn('Avel', 'a good long one');
    assert.match(stand.account.view().error, /leaves this PC's guest account behind/);
    assert.equal(storedSession(createFileStorage(stand.root)).secret, guest.secret, 'the guest is still here');
    await stand.account.signIn('Avel', 'a good long one');
    assert.equal(stand.account.view().status, 'in', 'the second press goes on');
  } finally {
    stand.done();
  }
});

test('launcher account: a read that began before a sign-out does not sign the launcher back in', async () => {
  const root = mkdtempSync(join(tmpdir(), 'launcher-account-'));
  try {
    const storage = createFileStorage(root);
    storage.setItem(SESSION_KEY, JSON.stringify({ id: 'a', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'sec' }));
    let answerRead = null;
    const answer = (status, body) => ({ ok: status < 300, status, json: async () => body });
    const account = launcherAccount.createLauncherAccount({
      storage,
      fetchFn: (url) => (url.endsWith('/v1/account') ? new Promise((resolve) => { answerRead = () => resolve(answer(200, { account: { kind: 'linked', handle: 'Avel' } })); }) : Promise.resolve(answer(200, { ok: true }))),
      openExternal: () => {},
    });
    const reading = account.check();
    await account.signOut();
    answerRead();
    await reading;
    assert.equal(account.view().status, 'out');
    assert.equal(storedSession(storage), null);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test('launcher account: the service address is read exactly as the game reads it', () => {
  const store = (value) => ({ getItem: () => value });
  assert.equal(launcherAccount.serviceOf(store('https://test.example/')), 'https://test.example/');
  assert.equal(launcherAccount.serviceOf(store('http://plain.example')), DEFAULT_ACCOUNT_SERVICE);
  assert.equal(launcherAccount.serviceOf(store(null)), DEFAULT_ACCOUNT_SERVICE);
  for (const value of ['https://test.example/', 'https://test.example', 'http://plain.example', '', null, 'https://a b']) {
    assert.equal(launcherAccount.serviceOf(store(value)), serviceBase(store(value)), `the game's own answer for ${value}`);
  }
});

/** A launcher over a store of its own and a fetch the test answers by hand. */
function standByHand(session = null, opts = {}) {
  const root = mkdtempSync(join(tmpdir(), 'launcher-account-'));
  const storage = createFileStorage(root);
  if (session) storage.setItem(SESSION_KEY, JSON.stringify(session));
  const asked = [];
  const answer = (status, body) => ({ ok: status < 300, status, json: async () => body });
  const waiting = [];
  const account = launcherAccount.createLauncherAccount({
    storage,
    fetchFn: (url, init) => {
      asked.push({ url, body: init?.body ? JSON.parse(init.body) : null });
      return new Promise((resolve) => waiting.push({ url, done: (status, body) => resolve(answer(status, body)) }));
    },
    openExternal: () => {},
    sleep: async () => {},
    ...opts,
  });
  return { storage, account, asked, waiting, done: () => rmSync(root, { recursive: true, force: true }) };
}
const until = async (fn) => {
  for (let i = 0; i < 50 && !fn(); i++) await new Promise((r) => setImmediate(r));
};

test('launcher account: once Play is pressed, a sign-in still on its way writes no session under the running game', async () => {
  const h = standByHand();
  try {
    const signing = h.account.signIn('Avel', 'a good long one');
    await until(() => h.waiting.length === 1);
    h.account.release();
    h.waiting[0].done(200, { id: 'a', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'late-secret' });
    await signing;
    assert.equal(storedSession(h.storage), null, 'the game started signed out, and stays so');
    await h.account.signIn('Avel', 'a good long one');
    assert.equal(h.waiting.length, 1, 'and no sign-in is begun after it');
  } finally {
    h.done();
  }
});

test('launcher account: a sign-out forgets the session first, so a game launched while the service answers starts signed out', async () => {
  const h = standByHand({ id: 'a', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'sec' });
  try {
    const leaving = h.account.signOut();
    await until(() => h.waiting.length === 1);
    assert.equal(storedSession(h.storage), null, 'gone before the service answered');
    h.waiting[0].done(200, { ok: true });
    await leaving;
    assert.equal(h.asked[0].url.endsWith('/v1/auth/logout'), true);
  } finally {
    h.done();
  }
});

test('launcher account: a packaged app sends a password only to its own service, never to the address in the game\'s Prefs', async () => {
  for (const [override, want] of [[false, DEFAULT_ACCOUNT_SERVICE], [true, 'https://elsewhere.example']]) {
    const h = standByHand(null, { override });
    try {
      h.storage.setItem(SERVICE_KEY, 'https://elsewhere.example');
      void h.account.signIn('Avel', 'a good long one');
      await until(() => h.asked.length === 1);
      assert.ok(h.asked[0].url.startsWith(`${want}/v1/auth/login`), h.asked[0].url);
    } finally {
      h.done();
    }
  }
  assert.equal(launcherAccount.serviceOf({ getItem: () => 'https://elsewhere.example' }, false), DEFAULT_ACCOUNT_SERVICE);
});

test('launcher account: another account\'s session is named as its own, and a guest\'s is never shown signed in while the service is away', async () => {
  const h = standByHand({ id: 'a', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'sec' });
  try {
    const first = h.account.check();
    await until(() => h.waiting.length === 1);
    h.waiting[0].done(200, { account: { kind: 'linked', handle: 'Avel' } });
    await first;
    assert.equal(h.account.view().name, 'Avel');
    // the game signed in as someone else meanwhile, and the service does not answer now
    h.storage.setItem(SESSION_KEY, JSON.stringify({ id: 'b', name: 'Brin', kind: 'linked', sessionId: 't', secret: 'sec2' }));
    const second = h.account.check();
    await until(() => h.waiting.length === 2);
    h.waiting[1].done(503, { error: 'server' });
    await second;
    assert.deepEqual([h.account.view().status, h.account.view().name], ['in', 'Brin'], 'never the last account\'s name');
    h.storage.setItem(SESSION_KEY, JSON.stringify({ id: 'g', name: 'Guest', kind: 'guest', sessionId: 'u', secret: 'sec3' }));
    const third = h.account.check();
    await until(() => h.waiting.length === 3);
    h.waiting[2].done(503, { error: 'server' });
    await third;
    assert.equal(h.account.view().status, 'out', 'a guest is not signed in here, whatever the service says');
  } finally {
    h.done();
  }
});
