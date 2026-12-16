// A restart told ahead and then told done (server/src/restartNotice.js, src/net/restartSoon.js). A deploy asks the
// relay's door under the vault's key; the door hands each word to the hub, which sends every named socket its frame,
// and keeps the done word for a socket that joins after it. The page's link puts the line in the chat and hands the
// word to whoever saves the character, which asks one checkpoint at once and shows the line. The done line is said
// once, on a page told the restart ahead. A caller with no key, the wrong key or no shape tells nobody.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { restartDoor, restartInternal, restartWord, sayRestartDone, RESTART_INTERNAL, RESTART_PATH, RESTART_DONE_HELD_MS } from '../../server/src/restartNotice.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { SOCIAL_ROOM, CHAT_WORLD_ROOM, RELAY_VERSION } from '../../src/net/wire.js';
import { restartHeard, restartDone, restartToldAhead, resetRestartTold, setRestartHeard, restartSecondsOk, restartWhatOk, restartSoonText, restartDoneText, RESTART_SECONDS_MIN, RESTART_SECONDS_MAX, RESTART_TOLD_KEEP_MS } from '../../src/net/restartSoon.js';
import { relayVersionSeen, resetUpdateNotice } from '../../src/net/updateNotice.js';
import { createOnlineCheckpointClock } from '../../src/systems/online/onlineCheckpointClock.js';
import { OnlineSession } from '../../src/net/online.js';
import { fakeRoom } from '../fakeRoom.mjs';

const KEY = 'k'.repeat(64);
const ask = (/** @type {any} */ body, /** @type {Record<string, string>} */ headers = { [VAULT_KEY_HEADER]: KEY }, method = 'POST') =>
  new Request(`https://relay${RESTART_PATH}`, { method, headers, ...(method === 'POST' ? { body: typeof body === 'string' ? body : JSON.stringify(body) } : {}) });
/** Runs `fn` with the console's log silenced, so the hub's own line does not crowd the test's output. @param {() => Promise<any>} fn */
async function quietly(fn) {
  const was = console.log;
  console.log = () => {};
  try {
    return await fn();
  } finally {
    console.log = was;
  }
}

/** A hub of sockets, some named and one not, behind the rooms binding the door asks through. */
function stood() {
  /** @type {[any, any][]} */
  const sockets = [[{ n: 1, got: [] }, { id: 'a' }], [{ n: 2, got: [] }, { id: 'b' }], [{ n: 3, got: [] }, {}]];
  const hub = { _all: () => sockets, _send: (/** @type {any} */ ws, /** @type {string} */ text) => ws.got.push(JSON.parse(text)) };
  /** @type {string[]} */
  const asked = [];
  const env = {
    VAULT_KEY: KEY,
    ROOMS: {
      idFromName: (/** @type {string} */ name) => name,
      get: (/** @type {string} */ name) => ({
        fetch: (/** @type {Request} */ req) => {
          asked.push(`${name} ${new URL(req.url).pathname}`);
          return restartInternal(hub, req);
        },
      }),
    },
  };
  return { sockets, env, asked, hub };
}

/** A socket class the session opens, whose frames a test hands in. */
function fakeSocketClass() {
  /** @type {any[]} */
  const sockets = [];
  class FakeWS {
    constructor(/** @type {string} */ url) {
      this.url = url;
      /** @type {any[]} */
      this.sent = [];
      sockets.push(this);
    }
    send(/** @type {string} */ s) {
      this.sent.push(JSON.parse(s));
    }
    close() {}
    open() {
      /** @type {any} */ (this).onopen?.();
    }
    receive(/** @type {any} */ o) {
      /** @type {any} */ (this).onmessage?.({ data: JSON.stringify(o) });
    }
  }
  return { FakeWS, sockets };
}

test('restart told: the door under the vault\'s key has the hub tell every named socket what restarts, and how soon (mutants: the key not asked; a socket with no name told)', async () => {
  const { sockets, env, asked } = stood();
  const lines = [];
  const was = console.log;
  console.log = (/** @type {any} */ l) => lines.push(String(l));
  let r;
  try {
    r = await restartDoor(ask({ s: 60, w: 'relay' }), env);
  } finally {
    console.log = was;
  }
  assert.deepEqual([r.status, await r.json()], [200, { ok: true, n: 2 }]);
  assert.deepEqual(asked, [`${SOCIAL_ROOM} ${RESTART_INTERNAL}`], 'asked of the hub');
  for (const [ws] of sockets.slice(0, 2)) assert.deepEqual(ws.got, [{ t: 'restart', s: 60, w: 'relay' }], 'the frame alone: each page says the line in its own language');
  assert.deepEqual(sockets[2][0].got, [], 'a socket that named nobody is told nothing');
  assert.deepEqual(lines, ['restart: told 2 socket(s), 60 s ahead, of the relay']);
});

test('restart told: no key, another key, a relay that holds none, another method and no shape tell nobody', async () => {
  const { sockets, env, asked } = stood();
  const code = async (/** @type {Request} */ req, /** @type {any} */ e = env) => (await restartDoor(req, e)).status;
  assert.equal(await code(ask({ s: 60, w: 'server' }, {})), 403);
  assert.equal(await code(ask({ s: 60, w: 'server' }, { [VAULT_KEY_HEADER]: 'x'.repeat(64) })), 403);
  assert.equal(await code(ask({ s: 60, w: 'server' }, { [VAULT_KEY_HEADER]: KEY.slice(1) })), 403);
  assert.equal(await code(ask({ s: 60, w: 'server' }, { [VAULT_KEY_HEADER]: '' }), { ...env, VAULT_KEY: '' }), 403, 'a relay with no key answers nobody');
  assert.equal(await code(ask(null, { [VAULT_KEY_HEADER]: KEY }, 'GET')), 405);
  const shapes = [{}, { s: 60 }, { s: 60, w: 'game' }, { s: 0, w: 'server' }, { s: RESTART_SECONDS_MIN - 1, w: 'server' }, { s: RESTART_SECONDS_MAX + 1, w: 'server' }, { s: 60.5, w: 'server' }, { s: '60', w: 'server' }, { done: true }, { done: 1, w: 'server' }, { done: true, w: 'gs' }, { done: true, s: 60, w: 'server' }, 'not json', 'x'.repeat(400)];
  for (const body of shapes) assert.equal(await code(ask(body)), 400, JSON.stringify(body).slice(0, 40));
  assert.deepEqual([asked, sockets.flatMap(([ws]) => ws.got)], [[], []]);
  assert.equal((await restartDoor(ask({ s: 60, w: 'server' }), { VAULT_KEY: KEY })).status, 503, 'no hub to ask');
  assert.deepEqual([restartWord({ s: 60, w: 'both' }), restartWord({ done: true, w: 'server' })], [{ s: 60, w: 'both' }, { done: true, w: 'server' }]);
});

test('restart said done: the hub tells every named socket, and says it again to a socket that joins while it holds the word (mutants: no word held)', async () => {
  const { sockets, env, hub } = stood();
  const r = await quietly(() => restartDoor(ask({ done: true, w: 'both' }), env));
  assert.deepEqual(await r.json(), { ok: true, n: 2 });
  for (const [ws] of sockets.slice(0, 2)) assert.deepEqual(ws.got, [{ t: 'restarted', w: 'both' }]);
  assert.deepEqual(sockets[2][0].got, []);
  const late = { got: [] };
  sayRestartDone(hub, late, Date.now() + RESTART_DONE_HELD_MS - 1_000);
  assert.deepEqual(late.got, [{ t: 'restarted', w: 'both' }], 'a page that came back after the deploy asked still hears it');
  const later = { got: [] };
  sayRestartDone(hub, later, Date.now() + RESTART_DONE_HELD_MS + 1_000);
  assert.deepEqual(later.got, [], 'past the hold: nothing');
  const other = { got: [] };
  sayRestartDone({ _send: hub._send }, other, Date.now());
  assert.deepEqual(other.got, [], 'a hub never told a restart is done holds no word');
});

test('restart said done, a real hub: a socket that says hello after the word hears it (mutants: the hub\'s hello says none)', async () => {
  const room = fakeRoom(SOCIAL_ROOM);
  const realNow = Date.now;
  let clock = 1e12;
  Date.now = () => clock;
  try {
    const join = async (/** @type {string} */ n) => {
      const ws = room.connect();
      await room.hello(ws, `peer-${n}`, null, { name: n, acct: `acct-${n}`, asecret: `secret-of-acct-${n}` });
      clock += 10;
      return ws;
    };
    const restarted = (/** @type {any} */ ws) => ws.sent.filter((/** @type {any} */ f) => f.t === 'restarted');
    const a = await join('a');
    const env = { VAULT_KEY: KEY, ROOMS: { idFromName: (/** @type {string} */ n) => n, get: () => ({ fetch: (/** @type {Request} */ req) => room.room.fetch(req) }) } };
    const r = await quietly(() => restartDoor(ask({ done: true, w: 'relay' }), env));
    assert.deepEqual(await r.json(), { ok: true, n: 1 });
    assert.deepEqual(restarted(a), [{ t: 'restarted', w: 'relay' }]);
    clock += RESTART_DONE_HELD_MS - 1_000;
    assert.deepEqual(restarted(await join('b')), [{ t: 'restarted', w: 'relay' }], 'joined inside the hold');
    clock += 2_000;
    assert.deepEqual(restarted(await join('c')), [], 'joined after it');
  } finally {
    Date.now = realNow;
  }
});

test('restart told and done, the page: the lines, the save at once, and the done line said once and only after a word ahead (mutants: no save asked; the done line said with no word ahead)', () => {
  resetRestartTold();
  assert.deepEqual([restartSecondsOk(60), restartSecondsOk(RESTART_SECONDS_MIN), restartSecondsOk(4), restartSecondsOk(901), restartSecondsOk('60')], [true, true, false, false, false]);
  assert.deepEqual([restartWhatOk('server'), restartWhatOk('relay'), restartWhatOk('both'), restartWhatOk('gs'), restartWhatOk(undefined)], [true, true, true, false, false]);
  assert.equal(restartSoonText('server'), 'The Server is being updated, there may be a disruption in service.');
  assert.equal(restartSoonText('relay'), 'The Relay is being updated, there may be a disruption in service.');
  assert.equal(restartSoonText('both'), 'The Server and Relay are being updated, there may be a disruption in service.');
  assert.equal(restartDoneText('server'), 'The Server has been updated.');
  assert.equal(restartDoneText('relay'), 'The Relay has been updated.');
  assert.equal(restartDoneText('both'), 'The Server and Relay have been updated.');
  assert.equal(restartSoonText(undefined), restartSoonText('server'), 'a relay that names nothing restarts the server');
  // nobody listens: the word is taken, and a listener's fault is not the link's
  setRestartHeard(null);
  assert.equal(restartDone('relay'), null, 'no word ahead: nothing to say');
  assert.equal(restartHeard(60, 'relay'), restartSoonText('relay'));
  assert.equal(restartDone('relay'), restartDoneText('relay'));
  assert.equal(restartDone('relay'), null, 'once');
  setRestartHeard({
    soon: () => {
      throw new Error('no');
    },
    done: () => {},
  });
  const warn = console.warn;
  console.warn = () => {};
  try {
    assert.equal(restartHeard(60, 'server'), restartSoonText('server'));
  } finally {
    console.warn = warn;
  }
  assert.equal(restartHeard(2, 'server'), null, 'no count of seconds: no word');
  // a word ahead waits for its done word a while, and no longer
  resetRestartTold();
  restartHeard(60, 'server', 1_000);
  assert.equal(restartToldAhead(1_000 + RESTART_TOLD_KEEP_MS), true);
  assert.equal(restartDone('server', 1_001 + RESTART_TOLD_KEEP_MS), null, 'waited past the keep: nothing');
  // a done word naming nothing this build knows says what the word ahead named
  restartHeard(60, 'both');
  assert.equal(restartDone('gs'), restartDoneText('both'));
  // the clock of a realm character: one checkpoint on the next standing frame, due or not, and both lines shown
  /** @type {string[]} */
  const said = [];
  const told = () => said.filter((l) => /^The (Server|Relay)/.test(l));
  let saved = 0;
  let last = 1_000;
  const session = { lost: false };
  try {
    const clock = createOnlineCheckpointClock({ session: /** @type {any} */ (session), checkpoint: () => { saved++; last += 1; }, lastAt: () => last, say: (l) => said.push(l), now: () => 5_000 });
    clock.frame(5_000);
    assert.equal(saved, 0, 'nothing is due yet (guard)');
    restartHeard(60, 'relay');
    assert.deepEqual(told(), [restartSoonText('relay')]);
    clock.frame(5_016);
    assert.equal(saved, 1, 'saved at once');
    clock.frame(5_032);
    assert.equal(saved, 1, 'once');
    restartDone('relay');
    assert.deepEqual(told(), [restartSoonText('relay'), restartDoneText('relay')]);
    // a slot save, with no realm session, shows none
    createOnlineCheckpointClock({ session: null, checkpoint: () => { saved++; }, lastAt: () => last, say: (l) => said.push(l) });
    restartHeard(60, 'relay');
    restartDone('relay');
    assert.equal(told().length, 2);
  } finally {
    setRestartHeard(null);
    resetRestartTold();
  }
});

test('restart told and done, the link: each word is a line in the chat, the done line once, on a page told ahead (mutants: the link puts no line in the chat)', () => {
  resetRestartTold();
  const { FakeWS, sockets } = fakeSocketClass();
  const link = new OnlineSession({ url: 'wss://relay.test', name: 'a', id: 'aaaa-0001', secret: 'secret-of-aaaa-0001', presence: false, WebSocketImpl: FakeWS, now: () => 1_000_000 });
  /** @type {string[]} */
  const reds = [];
  link.onRed = (/** @type {any} */ line) => reds.push(line.text);
  const info = console.info;
  console.info = () => {};
  try {
    link.join(CHAT_WORLD_ROOM);
    sockets[0].open();
    sockets[0].receive({ t: 'welcome', id: 'aaaa-0001', peers: [], host: null, world: null, v: RELAY_VERSION });
    sockets[0].receive({ t: 'restarted', w: 'server' });
    assert.deepEqual(reds, [], 'a page that opened after the restart was never told it ahead');
    sockets[0].receive({ t: 'restart', s: 60, w: 'server' });
    sockets[0].receive({ t: 'restarted', w: 'server' });
    sockets[0].receive({ t: 'restarted', w: 'server' });
    assert.deepEqual(reds, [restartSoonText('server'), restartDoneText('server')], 'the hub says the done word again to a page that joins: one line');
    sockets[0].receive({ t: 'restart', s: 60 });
    assert.equal(reds.at(-1), restartSoonText('server'), 'a relay that names nothing restarts the server');
  } finally {
    console.info = info;
    resetRestartTold();
  }
});

test('restart told ahead: the relay\'s new version heard as its sockets come back is not a line of its own (mutants: the version change said over the deploy\'s word)', () => {
  resetRestartTold();
  resetUpdateNotice();
  const t0 = 10_000_000;
  assert.equal(relayVersionSeen('world1', t0), 'first');
  restartHeard(60, 'relay', t0);
  assert.equal(relayVersionSeen('world2', t0 + 120_000), 'ahead', 'the deploy says it is done');
  restartDone('relay', t0 + 200_000);
  assert.equal(relayVersionSeen('world3', t0 + 400_000), 'changed', 'a restart nobody was told of is said as it was');
  resetUpdateNotice();
  resetRestartTold();
});

test('restart told: the link\'s branches, the hub\'s two hellos and the relay\'s two doors, by their source', () => {
  const online = readFileSync(new URL('../../src/net/online.js', import.meta.url), 'utf8');
  assert.match(online, /\} else if \(m\.t === 'restart'\) \{[^}]*if \(!primary \|\| !isSocialRoom\(room\)\) return;\n\s*this\._deliver\('restart', \(\) => \{ const text = restartHeard\(m\.s, m\.w\); if \(text && this\._lineIn\(room, null, now\)\) this\.onRed\?\.\(\{ text, at: now \}\); \}\);/);
  assert.match(online, /\} else if \(m\.t === 'restarted'\) \{[^}]*if \(!primary \|\| !isSocialRoom\(room\)\) return;\n\s*this\._deliver\('restart', \(\) => \{ const text = restartDone\(m\.w\); if \(text\) this\.onRed\?\.\(\{ text, at: now \}\); \}\);/);
  const relay = readFileSync(new URL('../../server/src/index.js', import.meta.url), 'utf8');
  assert.ok(relay.includes('if (url.pathname === RESTART_PATH) return restartDoor(request, env);'));
  assert.ok(relay.includes('if (path === RESTART_INTERNAL) return restartInternal(this, request);'));
  assert.ok(relay.includes('    sayRestartDone(this, vws, now);'), 'a shard\'s joiner hears it from the bus');
  assert.ok(relay.includes('{ await sayStaffBook(this, ws, now); sayRestartDone(this, ws, now); }'), 'a joiner of the hub itself');
});
