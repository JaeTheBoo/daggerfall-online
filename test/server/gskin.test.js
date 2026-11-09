// The game server's ask of the relay about its seats' partners (src/net/gsKinLaw.js, server/src/gsKin.js,
// game-server/src/seatKin.js kinAskerOf): sealed under GS_PASS_KEY, answered by the hub's parties, and the pupil
// state the relay verified told to each seat's home.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sealGsKin, openGsKin, gsKinValid, GS_KIN_PATH, GS_KIN_SIG_HEADER, GS_KIN_STALE_MS, GS_KIN_MAX_BYTES, GS_KIN_ASKS_MAX, GS_KIN_NEAR_MAX } from '../../src/net/gsKinLaw.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { gsKinDoor } from '../../server/src/gsKin.js';
import { kinAskerOf } from '../../game-server/src/seatKin.js';
import { pupilMentorLevel } from '../../src/systems/mentorMode.js';
import { GATE_INTERNAL_PARTY } from '../../src/net/wire.js';

const SECRET = 'ab'.repeat(32);
const OTHER = 'cd'.repeat(32);
const ANN = `r${'a'.repeat(20)}`;
const BEN = `r${'b'.repeat(20)}`;
const ask = (s, ci, pl, near) => ({ s, ci, pl, near });

test('gs kin: an ask sealed under GS_PASS_KEY opens; a body changed, another key, a stale time or no ask opens none', async () => {
  const key = await importGsPassKey(SECRET);
  const asks = [ask('acct-ann', ANN, 3, [['acct-ben', 40]])];
  const now = 1_800_000_000_000;
  const { body, sig } = await sealGsKin(key, asks, now);
  assert.deepEqual((await openGsKin(key, body, sig, now + 1000))?.asks, asks);
  const changed = new TextEncoder().encode(new TextDecoder().decode(body).replace('"pl":3', '"pl":9'));
  assert.equal(await openGsKin(key, changed, sig, now), null, 'a body changed');
  assert.equal(await openGsKin(await importGsPassKey(OTHER), body, sig, now), null, 'another key');
  assert.equal(await openGsKin(key, body, sig, now + GS_KIN_STALE_MS + 1), null, 'a stale time');
  assert.equal(await openGsKin(key, body, 'zz', now), null, 'no seal');
  assert.equal(await openGsKin(null, body, sig, now), null, 'no key');
  assert.ok(gsKinValid({ v: 1, at: now, asks }));
  const bad = [
    [],
    Array.from({ length: GS_KIN_ASKS_MAX + 1 }, () => asks[0]),
    [ask('acct-ann', 'not a character', 3, [])],
    [ask('acct-ann', ANN, 0, [])],
    [ask('acct-ann', ANN, 3, Array.from({ length: GS_KIN_NEAR_MAX + 1 }, () => ['acct-ben', 40]))],
    [ask('acct-ann', ANN, 3, [['acct-ben', 1001]])],
  ];
  for (const b of bad) assert.equal(gsKinValid({ v: 1, at: now, asks: b }), false, JSON.stringify(b).slice(0, 80));
});

/** The relay's env: the hub's parties by account, and the homes' asks it heard. */
function relayEnv(parties, more = {}) {
  const homes = [];
  const hub = [];
  const env = {
    GS_PASS_KEY: SECRET,
    ROOMS: {
      idFromName: (n) => n,
      get: () => ({
        fetch: async (req) => {
          const url = new URL(req.url);
          assert.equal(url.pathname, GATE_INTERNAL_PARTY);
          const { a } = await req.json();
          hub.push(a);
          if (!parties.has(a)) return new Response('{"error":"down"}', { status: 503 });
          return new Response(JSON.stringify({ m: parties.get(a) }));
        },
      }),
    },
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => ({
        fetch: async (req) => {
          homes.push([n, await req.json()]);
          return new Response(JSON.stringify({ ok: true, applied: 1 }));
        },
      }),
    },
    ...more,
  };
  return { env, homes, hub };
}
const post = async (env, body, sig, method = 'POST') =>
  gsKinDoor(new Request(`https://relay${GS_KIN_PATH}`, method === 'POST' ? { method, headers: { [GS_KIN_SIG_HEADER]: sig }, body } : { method }), env);

test("gs kin: the relay's door keeps each seat's near accounts its hub party holds, tells its home the pupil state, and says which", async () => {
  const party = ['acct-ann', 'acct-ben'];
  const { env, homes, hub } = relayEnv(new Map([['acct-ann', party], ['acct-ben', party]]));
  const key = await importGsPassKey(SECRET);
  const asks = [
    ask('acct-ann', ANN, 3, [['acct-ben', 40], ['acct-cat', 60]]),
    ask('acct-ben', BEN, 40, [['acct-ann', 3]]),
    ask('acct-dan', `r${'d'.repeat(20)}`, 5, [['acct-ann', 3]]),
  ];
  const { body, sig } = await sealGsKin(key, asks, Date.now());
  const res = await post(env, body, sig);
  assert.equal(res.status, 200);
  assert.deepEqual((await res.json()).kin, [[ANN, ['acct-ben']], [BEN, ['acct-ann']], [`r${'d'.repeat(20)}`, null]], 'a stranger near is no partner; a hub that does not say is null');
  assert.deepEqual(hub, ['acct-ann', 'acct-ben', 'acct-dan']);
  assert.deepEqual(homes, [
    [ANN, { t: 'rel', evs: [{ ci: ANN, k: 'pupil', pl: 3, ml: pupilMentorLevel(3, [40]) }] }],
    [BEN, { t: 'rel', evs: [{ ci: BEN, k: 'pupil', pl: 40, ml: 0 }] }],
  ], 'each home hears the pupil state the relay verified, and none for a seat it could not');
  assert.ok(pupilMentorLevel(3, [40]) > 0);
});

test("gs kin: the door opens to the game server's seal alone, and to no relay without the key", async () => {
  const { env, hub, homes } = relayEnv(new Map());
  const asks = [ask('acct-ann', ANN, 3, [])];
  const forged = await sealGsKin(await importGsPassKey(OTHER), asks, Date.now());
  assert.equal((await post(env, forged.body, forged.sig)).status, 403);
  assert.equal((await post(env, null, null, 'GET')).status, 405);
  const { body, sig } = await sealGsKin(await importGsPassKey(SECRET), asks, Date.now());
  assert.equal((await post({ ...env, GS_PASS_KEY: '' }, body, sig)).status, 404, 'no key, no door');
  assert.equal((await post(env, new Uint8Array(GS_KIN_MAX_BYTES + 1), sig)).status, 413);
  assert.deepEqual([hub, homes], [[], []], 'nothing asked of the hub or the homes');
});

test("gs kin: the game server's asker reaches the door, and a relay that does not answer is said once until it does", async () => {
  const party = ['acct-ann', 'acct-ben'];
  const { env } = relayEnv(new Map([['acct-ann', party]]));
  let down = false;
  const fetch = async (url, init) => {
    if (down) throw new Error('connection refused');
    assert.equal(url, `https://relay${GS_KIN_PATH}`);
    return gsKinDoor(new Request(url, init), env);
  };
  const logs = [];
  const asker = await kinAskerOf({ url: 'https://relay', secret: SECRET, fetch, log: (l) => logs.push(l) });
  const verdict = await asker([ask('acct-ann', ANN, 3, [['acct-ben', 40]])]);
  assert.deepEqual([...verdict], [[ANN, new Set(['acct-ben'])]]);
  down = true;
  assert.equal(await asker([ask('acct-ann', ANN, 3, [])]), null);
  assert.equal(await asker([ask('acct-ann', ANN, 3, [])]), null);
  assert.equal(logs.length, 1, logs.join('\n'));
  assert.match(logs[0], /^kin: the relay did not say the seats' parties \(connection refused\)/);
  assert.equal(await kinAskerOf({ url: 'https://relay', secret: null, fetch }), null, 'no key, no asker');
  assert.equal(await kinAskerOf({ url: null, secret: SECRET, fetch }), null, 'no relay, no asker');
});
