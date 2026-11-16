// A registration gives its session a new secret. A call sent just before it is refused for the old one, and that
// refusal says nothing of the session the device holds now: nobody is signed out for it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SESSION_KEY, DEFAULT_ACCOUNT_SERVICE, forgetSession, sessionMoved, storedSession, keepSession, accountLamp, accountQuestlines, _resetBusyForTests } from '../../src/net/accountClient.js';
import { accountTokenMinter } from '../../src/net/accountClient.js';
import { MailBox } from '../../src/net/mail.js';
import { PostBox } from '../../src/net/serverPost.js';
import { cloudIo, cloudList } from '../../src/systems/cloudSaves.js';
import { realmIo, realmList } from '../../src/systems/realmSaves.js';
import { AccountFlow } from '../../src/ui/accountFlow.js';

const OLD = { id: 'acct-aaaaaaaaaaaa', name: 'Mithriil Stormaire', kind: 'guest', sessionId: 's1', secret: 'sec-old' };
const NEW = { ...OLD, name: 'Nystul', kind: 'linked', secret: 'sec-new' };
const VIEW = { account: { id: OLD.id, name: 'Nystul', kind: 'linked', handle: 'Nystul', guestName: OLD.name }, devices: [] };

function fakeStorage(seed = null) {
  const kept = new Map();
  if (seed) kept.set(SESSION_KEY, JSON.stringify(seed));
  return { getItem: (key) => (kept.has(key) ? kept.get(key) : null), setItem: (key, value) => kept.set(key, String(value)), removeItem: (key) => kept.delete(key) };
}
const answerOf = (status, body) => ({ ok: status < 400, status, json: async () => body, headers: { get: () => null } });
const REFUSED = answerOf(401, { error: 'auth' });
/** A service whose every call waits until it is let go, then answers what the test hands it. */
function heldService() {
  const waiting = [];
  const fetch = (url, init) => new Promise((done) => waiting.push({ path: String(url).replace(DEFAULT_ACCOUNT_SERVICE, ''), bearer: init.headers?.authorization ?? null, done }));
  return { fetch, waiting };
}
const tick = () => new Promise((done) => setImmediate(done));

test('SESSION-MOVED a refusal of a secret the device has replaced forgets nothing; a refusal of the one it holds does', () => {
  _resetBusyForTests();
  const storage = fakeStorage(OLD);
  assert.equal(sessionMoved(storage, 'sec-old'), false);
  assert.equal(sessionMoved(storage, null), false, 'a call that named no secret says nothing either way');
  keepSession(storage, NEW);
  assert.equal(sessionMoved(storage, 'sec-old'), true);
  assert.equal(forgetSession(storage, 'sec-old'), false);
  assert.equal(storedSession(storage).secret, 'sec-new', 'the session that moved on is kept');
  assert.equal(forgetSession(storage, 'sec-new'), true);
  assert.equal(storedSession(storage), null);
  keepSession(storage, NEW);
  assert.equal(forgetSession(storage), true, 'a sign-out names no secret and always forgets');
  assert.equal(storedSession(storage), null);
  assert.equal(sessionMoved(storage, 'sec-old'), false, 'a device that holds nothing has not moved to anything');
});

test('SESSION-MOVED the letterbox: a look refused for the old secret keeps the session and looks again', async () => {
  _resetBusyForTests();
  const storage = fakeStorage(OLD);
  const { fetch, waiting } = heldService();
  const box = new MailBox({ ioOf: () => { const held = storedSession(storage); return held ? { fetch, storage, secret: held.secret } : null; }, now: () => 5000 });
  const look = box.refresh();
  await tick();
  assert.equal(waiting[0].bearer, 'Bearer sec-old');
  keepSession(storage, NEW);
  waiting[0].done(REFUSED);
  await look;
  assert.equal(storedSession(storage).secret, 'sec-new');
  assert.notEqual(box.state, 'signed-out');
  assert.equal(box.at, 0, 'the box is due again at once, under the secret held now');
  assert.equal(box.due(5000), true);

  // the same look riding a heartbeat
  const part = box.heartbeatPart();
  assert.equal(part.body(), true);
  keepSession(storage, { ...NEW, secret: 'sec-newer' });
  part.take({ ok: false, error: 'auth' });
  assert.equal(storedSession(storage).secret, 'sec-newer');
  assert.notEqual(box.state, 'signed-out');
  assert.equal(box.at, 0);

  // a refusal of the secret the device does hold is the session's end, as before
  assert.equal(part.body(), true);
  part.take({ ok: false, error: 'auth' });
  assert.equal(storedSession(storage), null);
  assert.equal(box.state, 'signed-out');
});

test('SESSION-MOVED a claim refused for the old secret signs nobody out', async () => {
  _resetBusyForTests();
  for (const claimOf of [(io) => accountLamp(io).claim(), (io) => accountQuestlines(io).claim({ line: 'x', step: 1, phase: 'open' })]) {
    const storage = fakeStorage(OLD);
    const { fetch, waiting } = heldService();
    const asked = claimOf({ fetch, storage });
    await tick();
    keepSession(storage, NEW);
    waiting[0].done(REFUSED);
    assert.equal((await asked).error, 'auth');
    assert.equal(storedSession(storage).secret, 'sec-new');
    const again = claimOf({ fetch, storage });
    await tick();
    waiting[1].done(REFUSED);
    await again;
    assert.equal(storedSession(storage), null, 'refused under the secret it holds, the session is forgotten');
  }
});

test('SESSION-MOVED the account window: its call is asked once more under the new secret, and only once', async () => {
  _resetBusyForTests();
  const storage = fakeStorage(OLD);
  const calls = [];
  const fetch = async (url, init) => {
    calls.push(init.headers.authorization);
    // another window registers while this call is on its way: the service refuses the secret it was sent with
    if (calls.length === 1) keepSession(storage, NEW);
    return init.headers.authorization === 'Bearer sec-new' ? answerOf(200, VIEW) : REFUSED;
  };
  const flow = AccountFlow({ io: { fetch }, storage });
  await flow.start();
  assert.deepEqual(calls.slice(0, 2), ['Bearer sec-old', 'Bearer sec-new']);
  assert.notEqual(flow.stage, 'out');
  assert.equal(storedSession(storage).secret, 'sec-new');

  // refused again under the secret it holds, the window is signed out: there is no third try
  const dead = fakeStorage(OLD);
  const asked = [];
  const refusing = AccountFlow({ io: { fetch: async (url, init) => { asked.push(init.headers.authorization); if (asked.length === 1) keepSession(dead, NEW); return REFUSED; } }, storage: dead });
  await refusing.start();
  assert.deepEqual(asked, ['Bearer sec-old', 'Bearer sec-new']);
  assert.equal(refusing.stage, 'out');
  assert.equal(storedSession(dead), null);
});

test('SESSION-MOVED the saves, the sign-in token and the post box: each refused for the old secret keeps the session', async () => {
  _resetBusyForTests();
  const asks = [
    ['the cloud saves', (fetch, storage) => cloudList(cloudIo({ fetch, storage }))],
    ['the realm characters', (fetch, storage) => realmList(realmIo({ fetch, storage }))],
    ['the sign-in token', (fetch, storage) => accountTokenMinter({ fetch, storage })()],
    ['a piece of post opened', (fetch, storage) => new PostBox({ ioOf: () => { const held = storedSession(storage); return held ? { fetch, storage, secret: held.secret } : null; } }).open('p1')],
  ];
  for (const [what, ask] of asks) {
    const storage = fakeStorage(OLD);
    const { fetch, waiting } = heldService();
    const asked = ask(fetch, storage);
    await tick();
    assert.equal(waiting[0].bearer, 'Bearer sec-old', what);
    keepSession(storage, NEW);
    waiting[0].done(REFUSED);
    await asked;
    assert.equal(storedSession(storage)?.secret, 'sec-new', `${what}: the session held now is kept`);
    const again = ask(fetch, storage);
    await tick();
    assert.equal(waiting[1].bearer, 'Bearer sec-new', what);
    waiting[1].done(REFUSED);
    await again;
    assert.equal(storedSession(storage), null, `${what}: refused under the secret it holds, the session is forgotten`);
  }
});

test('SESSION-MOVED the account card acts only for the account it shows: another account signed in elsewhere is read, never acted for', async () => {
  _resetBusyForTests();
  const storage = fakeStorage({ ...NEW, kind: 'linked' });
  const OTHER = { id: 'acct-bbbbbbbbbbbb', name: 'Brin', kind: 'linked', sessionId: 's2', secret: 'sec-other' };
  const asked = [];
  const fetch = async (url, init) => {
    const path = String(url).replace(DEFAULT_ACCOUNT_SERVICE, '');
    asked.push([path, init.headers?.authorization]);
    const who = init.headers?.authorization === 'Bearer sec-other' ? OTHER : NEW;
    if (path === '/v1/account') return answerOf(200, { account: { id: who.id, name: who.name, kind: 'linked', handle: who.name }, devices: [], discord: { linked: true, name: 'd', canLink: true } });
    return answerOf(200, { unlinked: 1, name: who.name });
  };
  const flow = AccountFlow({ io: { fetch }, storage });
  await flow.start();
  assert.equal(flow.account.name, 'Nystul');
  // the launcher or the account page signs this device in as Brin; the card still shows Nystul and is pressed
  keepSession(storage, OTHER);
  asked.length = 0;
  assert.equal(await flow.unlinkDiscord(), false);
  assert.ok(!asked.some(([path]) => path === '/v1/discord/unlink'), 'nothing is done for Brin on Nystul\'s card');
  for (let i = 0; i < 5 && flow.account?.name !== 'Brin'; i++) await tick();
  assert.equal(flow.account.name, 'Brin', 'the card reads the account signed in now');
});
