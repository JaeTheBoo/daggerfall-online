// The staff page's chat box, the account service's doors (server-account/src/staffChat.js), through the real Worker on
// the node:sqlite database every account pin stands on (test/accountDb.mjs), their orders taken by a stand-in hub running
// the relay's real law (server/src/staffChat.js): an Admin reads World chat and says a red line, a Moderator is refused
// both, each red line waits its gap, its words are bounded, the audit row holds its length and never its words, and a
// relay that did not answer is said so.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { staffWords, STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { STAFF_RED_GAP_S, CHAT_ROUTES } from '../../server-account/src/staffChat.js';
import { STAFF_ROUTES } from '../../server-account/src/service.js';
import { takeStaffChatLaw, keepWorldLine } from '../../server/src/staffChat.js';
import { CHAT_MAX, SAFE_LAW_PATH } from '../../src/net/wire.js';

const { subtle } = globalThis.crypto;
const enc = new TextEncoder();
const PASSWORD = 'a good long one';
const RELAY = `https://relay.invalid${SAFE_LAW_PATH}`;
const nowSeconds = () => Math.floor(Date.now() / 1000);
const base64url = (bytes) => Buffer.from(bytes).toString('base64url');

async function extensionKey() {
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = base64url(new Uint8Array(await subtle.exportKey('raw', pair.publicKey)));
  let last = 0;
  const proof = async (what, handle) => {
    const ts = Math.max(nowSeconds(), last + 1);
    last = ts;
    const sig = base64url(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, enc.encode(staffWords(what, handle.toLowerCase(), ts)))));
    return { pub, ts, sig };
  };
  return { pub, proof };
}

/** A stand-in hub: two sockets, the relay's real chat law, and the service's own public key to check its orders by. */
function standInHub(publicKey) {
  const sockets = new Map([
    [{ got: [] }, { id: 'p1' }],
    [{ got: [] }, { id: 'p2' }],
  ]);
  return {
    sockets,
    _vper: new Map(),
    _verifyKey: publicKey,
    _loadKey: async () => {},
    _all: () => sockets.entries(),
    _send: (socket, frame) => {
      socket.got.push(JSON.parse(frame));
      return true;
    },
  };
}

/** The Worker with an Admin (Chief) and a Moderator (Asynian) signed in to the panel, its relay the stand-in hub. */
async function stand() {
  const chiefKey = await extensionKey();
  const service = await standService({ DEVELOPER_HANDLES: 'Chief', MODERATOR_HANDLES: 'Asynian', OWNER_HANDLES: 'Chief', OWNER_KEYS: `Chief:${chiefKey.pub}`, RELAY_LAW_URL: RELAY });
  const hub = standInHub(service.identityPublic);
  const door = { up: true };
  const realFetch = globalThis.fetch;
  // the audit log is append-only, so a gap is waited out on a clock moved forward rather than on a row made older
  const realNow = Date.now;
  let moved = 0;
  Date.now = () => realNow() + moved;
  const advance = (seconds) => { moved += seconds * 1000; };
  globalThis.fetch = async (url, init) => {
    if (String(url) !== RELAY) return realFetch(url, init);
    if (!door.up) throw new Error('down');
    const said = await takeStaffChatLaw(hub, JSON.parse(init.body).order, Date.now());
    return Response.json(said.ok ? said : { ...said, error: 'not taken' }, { status: said.ok ? 200 : 409 });
  };
  const call = async (path, body = {}, token = null) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.9', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  for (const handle of ['Chief', 'Asynian']) await service.registered(handle);
  const chief = (await call('/v1/staff/login', { handle: 'Chief', password: PASSWORD, ...(await chiefKey.proof('login', 'Chief')) })).body;
  const invite = await call('/v1/staff/invite', { handle: 'Asynian' }, chief.session);
  const moderatorKey = await extensionKey();
  const moderator = (await call('/v1/staff/enroll', { handle: 'Asynian', password: PASSWORD, invite: invite.body.invite, ...(await moderatorKey.proof('enroll', 'Asynian')) })).body;
  assert.ok(chief.session && moderator.session);
  const database = service.env.DB._raw;
  const audits = (act) => database.prepare('SELECT detail, outcome FROM staff_audit WHERE act = ? ORDER BY id').all(act).map((row) => ({ ...row }));
  return { ...service, hub, door, call, chief, moderator, database, audits, advance, restore: () => { globalThis.fetch = realFetch; Date.now = realNow; } };
}

test('the chat doors are staff doors, an Admin\'s alone: a Moderator is refused each, written down, and nothing reaches the hub', async () => {
  const service = await stand();
  try {
    for (const route of CHAT_ROUTES) assert.ok(STAFF_ROUTES.has(route), route);
    for (const route of CHAT_ROUTES) {
      const refused = await service.call(route, { text: 'hello' }, service.moderator.session);
      assert.deepEqual([refused.status, refused.body], [403, { error: 'staff-admin' }], route);
      assert.equal((await service.call(route, { text: 'hello' })).status, 401, `${route} with no staff session`);
    }
    assert.equal([...service.hub.sockets.keys()].flatMap((socket) => socket.got).length, 0);
    assert.ok(service.audits('refused').length >= CHAT_ROUTES.length);
  } finally {
    service.restore();
  }
});

test("an Admin reads World chat's recent lines and says a red line to every socket; its audit row, words and all, is written before it goes out", async () => {
  const service = await stand();
  try {
    assert.deepEqual((await service.call('/v1/staff/chat/world', {}, service.chief.session)).body, { lines: [] });
    keepWorldLine(service.hub, { at: 1_700_000_000_000, name: 'Alice', sub: 'acct-alice', text: 'hello all' });
    const said = await service.call('/v1/staff/chat/red', { text: '  The server restarts soon.  ' }, service.chief.session);
    assert.deepEqual([said.status, said.body], [200, { ok: true, reached: 2 }]);
    for (const socket of service.hub.sockets.keys()) assert.deepEqual(socket.got.map((frame) => [frame.t, frame.text]), [['red', 'The server restarts soon.']]);
    const read = await service.call('/v1/staff/chat/world', { poll: true }, service.chief.session);
    assert.deepEqual(
      read.body.lines.map((line) => [line.name, line.sub, line.text, line.red]),
      [['Alice', 'acct-alice', 'hello all', false], [null, null, 'The server restarts soon.', true]],
    );
    const [row] = service.audits('chat-red');
    const detail = JSON.parse(row.detail);
    assert.deepEqual([detail.text, row.outcome], ['The server restarts soon.', 'ok'], 'the words are kept');
    assert.match(detail.line, /^[\w-]{16,}$/, 'each line its own id');
    assert.equal(service.audits('chat-read').length, 1, 'a read is written once in its window');
  } finally {
    service.restore();
  }
});

test('a red line waits its gap, its words are bounded, and a relay that did not answer is said so and written down failed', async () => {
  const service = await stand();
  try {
    const say = (text) => service.call('/v1/staff/chat/red', { text }, service.chief.session);
    assert.deepEqual((await say('')).body, { error: 'chat-text' });
    assert.deepEqual((await say('x'.repeat(CHAT_MAX + 1))).body.error, 'chat-text', "past chat's own bound");
    assert.deepEqual((await say('€'.repeat(200))).body.error, 'chat-text', 'past the bytes the relay door carries');
    assert.equal((await say('first')).status, 200);
    const tooSoon = await say('second');
    assert.deepEqual([tooSoon.status, tooSoon.body], [429, { error: 'rate' }]);
    assert.equal(service.audits('chat-red').at(-1).outcome, 'failed', 'a line inside the gap is written down too, failed');
    service.advance(STAFF_RED_GAP_S + 1);
    const both = await Promise.all([say('at once'), say('at once, again')]);
    assert.deepEqual(both.map((answer) => answer.status).sort(), [200, 429], 'two sent together: one passes the gap');
    service.advance(STAFF_RED_GAP_S + 1);
    assert.equal((await say('second, later')).status, 200);
    service.advance(STAFF_RED_GAP_S + 1);
    service.door.up = false;
    const down = await say('the relay is down');
    assert.deepEqual([down.status, down.body], [503, { error: 'chat-relay' }]);
    const unsaid = service.audits('chat-red-unsaid').at(-1);
    assert.equal(unsaid.outcome, 'failed', 'a line the relay did not take gets a second row');
    assert.equal(JSON.parse(unsaid.detail).line, JSON.parse(service.audits('chat-red').at(-1).detail).line);
    assert.deepEqual((await service.call('/v1/staff/chat/world', {}, service.chief.session)).body, { error: 'chat-relay' });
    service.door.up = true;
    assert.equal((await say('back again')).status, 200, 'a failed line holds no gap');
  } finally {
    service.restore();
  }
});
