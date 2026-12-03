// The game server's ask of the relay about its seats' partners (src/net/gsKinLaw.js, server/src/gsKin.js,
// game-server/src/seatKin.js kinAskerOf): sealed under GS_PASS_KEY, answered by the hub's parties, and the pupil
// state the relay verified told to each seat's home.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sealGsKin, openGsKin, gsKinValid, gsKinPupilOk, GS_KIN_PATH, GS_KIN_SIG_HEADER, GS_KIN_STALE_MS, GS_KIN_MAX_BYTES, GS_KIN_ASKS_MAX, GS_KIN_NEAR_MAX } from '../../src/net/gsKinLaw.js';
import { importGsPassKey } from '../../src/net/gsPass.js';
import { gsKinDoor } from '../../server/src/gsKin.js';
import { kinAskerOf } from '../../game-server/src/seatKin.js';
import { pupilMentorLevel } from '../../src/systems/mentorMode.js';
import { GATE_INTERNAL_PARTY, SOCIAL_ROOM } from '../../src/net/wire.js';
import { fakeRooms } from '../fakeRoom.mjs';

const SECRET = 'ab'.repeat(32);
const OTHER = 'cd'.repeat(32);
const ANN = `r${'a'.repeat(20)}`;
const BEN = `r${'b'.repeat(20)}`;
const ask = (s, ci, pl, near, pu) => ({ s, ci, pl, near, ...(pu ? { pu } : {}) });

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
  assert.ok(gsKinValid({ v: 1, at: now, asks: [ask('acct-ann', ANN, 3, [], [3, 0])] }), 'a pupil state its home took');
  assert.ok(gsKinPupilOk([3, 1000]));
  const bad = [
    [],
    Array.from({ length: GS_KIN_ASKS_MAX + 1 }, () => asks[0]),
    [ask('acct-ann', 'not a character', 3, [])],
    [ask('acct-ann', ANN, 0, [])],
    [ask('acct-ann', ANN, 3, Array.from({ length: GS_KIN_NEAR_MAX + 1 }, () => ['acct-ben', 40]))],
    [ask('acct-ann', ANN, 3, [['acct-ben', 1001]])],
    ...[[3], [0, 0], [3, -1], [3, 1001], [3, 0.5], 'x', [3, 0, 0]].map((pu) => [{ ...ask('acct-ann', ANN, 3, []), pu }]),
  ];
  for (const b of bad) assert.equal(gsKinValid({ v: 1, at: now, asks: b }), false, JSON.stringify(b).slice(0, 80));
});

/** The relay's env: the hub's parties by account, the hub's asks, and the homes' asks it heard, each answered `homeSays`. */
function relayEnv(parties, more = {}, homeSays = () => ({ ok: true, applied: 1 })) {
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
          const { as } = await req.json();
          hub.push(as);
          if (!as.some((a) => parties.has(a))) return new Response('{"error":"down"}', { status: 503 });
          return new Response(JSON.stringify({ ms: as.map((a) => parties.get(a) ?? null) }));
        },
      }),
    },
    CHARACTERS: {
      idFromName: (n) => n,
      get: (n) => ({
        fetch: async (req) => {
          homes.push([n, await req.json()]);
          const says = homeSays(n);
          return says ? new Response(JSON.stringify(says)) : new Response('{"error":"down"}', { status: 500 });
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
  const ml = pupilMentorLevel(3, [40]);
  assert.deepEqual(
    (await res.json()).kin,
    [[ANN, ['acct-ben'], [3, ml]], [BEN, ['acct-ann'], [40, 0]], [`r${'d'.repeat(20)}`, null]],
    'a stranger near is no partner; a hub that does not say is null; each home holds the state named',
  );
  assert.deepEqual(hub, [['acct-ann', 'acct-ben', 'acct-dan']], 'one ask of the hub for every seat');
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
  assert.deepEqual([...verdict], [[ANN, { kin: new Set(['acct-ben']), pu: [3, pupilMentorLevel(3, [40])] }]]);
  down = true;
  assert.equal(await asker([ask('acct-ann', ANN, 3, [])]), null);
  assert.equal(await asker([ask('acct-ann', ANN, 3, [])]), null);
  assert.equal(logs.length, 1, logs.join('\n'));
  assert.match(logs[0], /^kin: the relay did not say the seats' parties \(connection refused\)/);
  const odd = await kinAskerOf({ url: 'https://relay', secret: SECRET, fetch: async () => new Response(JSON.stringify({ ok: true, kin: [[ANN, ['acct-ben'], [3, -1]], [BEN, ['acct-ann'], 'x']] })) });
  assert.deepEqual([...(await odd([ask('acct-ann', ANN, 3, [])])).values()].map((v) => v.pu), [null, null], 'a state that is none is not said back');
  assert.equal(await kinAskerOf({ url: 'https://relay', secret: null, fetch }), null, 'no key, no asker');
  assert.equal(await kinAskerOf({ url: null, secret: SECRET, fetch }), null, 'no relay, no asker');
});

test("gs kin: a home that holds the pupil state, as the ask says, is not told again; a home that did not take it is not named as holding it", async () => {
  const party = ['acct-ann', 'acct-ben'];
  let says = { ok: true, applied: 1 };
  const { env, homes, hub } = relayEnv(new Map([['acct-ann', party], ['acct-ben', party]]), {}, () => says);
  const key = await importGsPassKey(SECRET);
  const door = async (asks) => {
    const { body, sig } = await sealGsKin(key, asks, Date.now());
    return (await (await post(env, body, sig)).json()).kin;
  };
  const ml = pupilMentorLevel(3, [40]);
  assert.deepEqual(await door([ask('acct-ann', ANN, 3, [['acct-ben', 40]], [3, ml]), ask('acct-ben', BEN, 40, [['acct-ann', 3]], [40, 0])]), [
    [ANN, ['acct-ben'], [3, ml]],
    [BEN, ['acct-ann'], [40, 0]],
  ]);
  assert.deepEqual(homes, [], 'the same state: no home written');
  assert.equal(hub.length, 1);
  assert.deepEqual(await door([ask('acct-ann', ANN, 3, [], [3, ml])]), [[ANN, [], [3, 0]]], 'the mentor gone');
  assert.deepEqual(homes, [[ANN, { t: 'rel', evs: [{ ci: ANN, k: 'pupil', pl: 3, ml: 0 }] }]], 'a change is told');
  await door([ask('acct-ann', ANN, 4, [['acct-ben', 40]], [3, ml])]);
  assert.equal(homes.length, 2, 'an owed level moved is told');
  for (const answer of [null, { ok: true, held: false, applied: 0 }]) {
    says = answer;
    assert.deepEqual(await door([ask('acct-ann', ANN, 3, [['acct-ben', 40]])]), [[ANN, ['acct-ben']]], JSON.stringify(answer));
  }
  assert.equal(homes.length, 4, 'and told again at the next ask');
  const none = relayEnv(new Map([['acct-ann', party]]), { CHARACTERS: undefined });
  const { body, sig } = await sealGsKin(key, [ask('acct-ann', ANN, 3, [['acct-ben', 40]])], Date.now());
  assert.deepEqual((await (await post(none.env, body, sig)).json()).kin, [[ANN, ['acct-ben']]], 'no homes: none holds it');
});

test("gs kin: the hub answers every account an ask names in one request, each its party's members; past GS_KIN_ASKS_MAX it answers none", async () => {
  const world = fakeRooms();
  const hub = world.room(SOCIAL_ROOM);
  const sock = {};
  for (const n of ['ann', 'ben', 'cat']) {
    const ws = hub.connect();
    await hub.hello(ws, `peer-${n}`, null, { name: n, acct: `acct-${n}`, asecret: `secret-of-acct-${n}` });
    sock[n] = ws;
  }
  await hub.raw(sock.ann, JSON.stringify({ t: 'social', k: 'party.invite', peer: 'peer-ben' }));
  const pid = sock.ben.sent.filter((m) => m.t === 'social' && m.k === 'invite').at(-1)?.party;
  assert.ok(pid, 'invited');
  await hub.raw(sock.ben, JSON.stringify({ t: 'social', k: 'party.accept', party: pid }));
  const door = (body) => hub.room.fetch(new Request(`https://relay.internal${GATE_INTERNAL_PARTY}`, { method: 'POST', body: JSON.stringify(body) }));
  const r = await door({ as: ['acct-ann', 'acct-cat', 'acct-nobody'] });
  const { ms } = await r.json();
  assert.deepEqual(ms.map((m) => [...m].sort()), [['acct-ann', 'acct-ben'], [], []], 'a party, one in none, an account the hub never saw');
  assert.equal((await door({ as: Array.from({ length: GS_KIN_ASKS_MAX + 1 }, () => 'acct-ann') })).status, 400);
  assert.equal((await door({ as: ['acct-ann', 7] })).status, 400);
  assert.deepEqual([...(await (await door({ a: 'acct-ben' })).json()).m].sort(), ['acct-ann', 'acct-ben'], "the gate's book asks one");
  let asked = 0;
  const env = { GS_PASS_KEY: SECRET, ROOMS: { idFromName: world.ROOMS.idFromName, get: (id) => ({ fetch: (req) => (asked++, world.ROOMS.get(id).fetch(req)) }) } };
  const asks = [ask('acct-ann', ANN, 3, [['acct-ben', 40], ['acct-cat', 9]]), ask('acct-ben', BEN, 40, [['acct-ann', 3]]), ask('acct-cat', `r${'c'.repeat(20)}`, 9, [['acct-ann', 3]])];
  const { body, sig } = await sealGsKin(await importGsPassKey(SECRET), asks, Date.now());
  const kin = (await (await post(env, body, sig)).json()).kin;
  assert.deepEqual(kin.map((k) => k[1]), [['acct-ben'], ['acct-ann'], []]);
  assert.equal(asked, 1, 'three seats, one ask of the hub');
});
