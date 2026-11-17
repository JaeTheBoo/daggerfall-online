// A restart told ahead (server/src/restartNotice.js, src/net/restartSoon.js). A deploy asks the relay's door under
// the vault's key; the door hands the word to the hub, which sends every named socket the restart's frame and a line
// in the chat. The page's link hands the frame to whoever saves the character, which asks one checkpoint at once and
// tells the player. A caller with no key, the wrong key or no shape tells nobody.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { restartDoor, restartInternal, RESTART_INTERNAL, RESTART_PATH } from '../../server/src/restartNotice.js';
import { VAULT_KEY_HEADER } from '../../src/net/realm/vaultWire.js';
import { SOCIAL_ROOM } from '../../src/net/wire.js';
import { restartHeard, setRestartHeard, restartSecondsOk, restartSoonText, RESTART_SECONDS_MIN, RESTART_SECONDS_MAX } from '../../src/net/restartSoon.js';
import { createOnlineCheckpointClock } from '../../src/systems/online/onlineCheckpointClock.js';

const KEY = 'k'.repeat(64);
const ask = (/** @type {any} */ body, /** @type {Record<string, string>} */ headers = { [VAULT_KEY_HEADER]: KEY }, method = 'POST') =>
  new Request(`https://relay${RESTART_PATH}`, { method, headers, ...(method === 'POST' ? { body: typeof body === 'string' ? body : JSON.stringify(body) } : {}) });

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
  return { sockets, env, asked };
}

test('restart told: the door under the vault\'s key has the hub tell every named socket, with a line in the chat (mutants: the key not asked; a socket with no name told)', async () => {
  const { sockets, env, asked } = stood();
  const lines = [];
  const was = console.log;
  console.log = (/** @type {any} */ l) => lines.push(String(l));
  let r;
  try {
    r = await restartDoor(ask({ s: 60 }), env);
  } finally {
    console.log = was;
  }
  assert.deepEqual([r.status, await r.json()], [200, { ok: true, n: 2 }]);
  assert.deepEqual(asked, [`${SOCIAL_ROOM} ${RESTART_INTERNAL}`], 'asked of the hub');
  for (const [ws] of sockets.slice(0, 2)) {
    assert.deepEqual(ws.got.map((/** @type {any} */ f) => f.t), ['restart', 'red']);
    assert.equal(ws.got[0].s, 60);
    assert.equal(ws.got[1].text, restartSoonText(60));
  }
  assert.deepEqual(sockets[2][0].got, [], 'a socket that named nobody is told nothing');
  assert.deepEqual(lines, ['restart: told 2 socket(s), 60 s ahead']);
});

test('restart told: no key, another key, a relay that holds none, another method and no shape tell nobody', async () => {
  const { sockets, env, asked } = stood();
  const code = async (/** @type {Request} */ req, /** @type {any} */ e = env) => (await restartDoor(req, e)).status;
  assert.equal(await code(ask({ s: 60 }, {})), 403);
  assert.equal(await code(ask({ s: 60 }, { [VAULT_KEY_HEADER]: 'x'.repeat(64) })), 403);
  assert.equal(await code(ask({ s: 60 }, { [VAULT_KEY_HEADER]: KEY.slice(1) })), 403);
  assert.equal(await code(ask({ s: 60 }, { [VAULT_KEY_HEADER]: '' }), { ...env, VAULT_KEY: '' }), 403, 'a relay with no key answers nobody');
  assert.equal(await code(ask(null, { [VAULT_KEY_HEADER]: KEY }, 'GET')), 405);
  for (const body of [{}, { s: 0 }, { s: RESTART_SECONDS_MIN - 1 }, { s: RESTART_SECONDS_MAX + 1 }, { s: 60.5 }, { s: '60' }, 'not json', 'x'.repeat(400)]) assert.equal(await code(ask(body)), 400, JSON.stringify(body).slice(0, 40));
  assert.deepEqual([asked, sockets.flatMap(([ws]) => ws.got)], [[], []]);
  assert.equal((await restartDoor(ask({ s: 60 }), { VAULT_KEY: KEY })).status, 503, 'no hub to ask');
});

test('restart told, the page: the link hands the frame on, and the checkpoint clock saves at once and says so (mutants: no save asked)', () => {
  assert.deepEqual([restartSecondsOk(60), restartSecondsOk(RESTART_SECONDS_MIN), restartSecondsOk(4), restartSecondsOk(901), restartSecondsOk('60')], [true, true, false, false, false]);
  assert.equal(restartSoonText(60), 'The server restarts in about 1 minute. Your game is saved now. You can sign in again after the restart.');
  assert.ok(restartSoonText(300).includes('about 5 minutes'));
  // nobody listens: the word is taken and goes nowhere; a listener's fault is not the link's
  setRestartHeard(null);
  assert.equal(restartHeard(60), true);
  setRestartHeard(() => {
    throw new Error('no');
  });
  const warn = console.warn;
  console.warn = () => {};
  try {
    assert.equal(restartHeard(60), true);
  } finally {
    console.warn = warn;
  }
  assert.equal(restartHeard(2), false, 'no count of seconds: no word');
  // the clock of a realm character: one checkpoint on the next standing frame, due or not, and the line said
  /** @type {string[]} */
  const said = [];
  let saved = 0;
  let last = 1_000;
  const session = { lost: false };
  const clock = createOnlineCheckpointClock({ session: /** @type {any} */ (session), checkpoint: () => { saved++; last += 1; }, lastAt: () => last, say: (l) => said.push(l), now: () => 5_000 });
  clock.frame(5_000);
  assert.equal(saved, 0, 'nothing is due yet (guard)');
  assert.equal(restartHeard(60), true);
  const told = () => said.filter((l) => l.startsWith('The server restarts'));
  assert.deepEqual(told(), [restartSoonText(60)]);
  clock.frame(5_016);
  assert.equal(saved, 1, 'saved at once');
  clock.frame(5_032);
  assert.equal(saved, 1, 'once');
  // a slot save, with no realm session, hears none
  createOnlineCheckpointClock({ session: null, checkpoint: () => { saved++; }, lastAt: () => last, say: (l) => said.push(l) });
  assert.equal(restartHeard(60), true);
  assert.equal(told().length, 1);
  setRestartHeard(null);
  // the link's branch and the relay's two doors, by their source
  const online = readFileSync(new URL('../../src/net/online.js', import.meta.url), 'utf8');
  assert.match(online, /\} else if \(m\.t === 'restart'\) \{[^}]*if \(!primary \|\| !isSocialRoom\(room\)\) return;\n\s*this\._deliver\('restart', \(\) => restartHeard\(m\.s\)\);/);
  const relay = readFileSync(new URL('../../server/src/index.js', import.meta.url), 'utf8');
  assert.ok(relay.includes('if (url.pathname === RESTART_PATH) return restartDoor(request, env);'));
  assert.ok(relay.includes('if (path === RESTART_INTERNAL) return restartInternal(this, request);'));
});
