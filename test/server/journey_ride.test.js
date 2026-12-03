// A wagon rider's free seat (server/src/journeyRide.js): the hub keeps a leader's journey for JOURNEY_RIDE_MS and
// vouches it to a member of the leader's party bound for the same pixel; the home hands the judge `rp` only on that
// word (homeActs.js actArgs), and believes a journey's minutes only within their bound (askJudge).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { journeyHubInternal, journeyLed, journeyRode, JOURNEY_LED_PATH, JOURNEY_RODE_PATH } from '../../server/src/journeyRide.js';
import { actArgs, askJudge } from '../../server/src/homeActs.js';
import { JOURNEY_RIDE_MS, JOURNEY_MINUTES_MOST, JOURNEY_WAYS, JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';

const LEADER = 'acct-leader';
const RIDER = 'acct-rider';
const STRANGER = 'acct-stranger';

/** A hub whose one party holds `members`. */
function hub(members = [LEADER, RIDER]) {
  return {
    _acct: async (/** @type {string} */ a) => ({ party: members.includes(a) ? 'p1' : null }),
    _myParty: async (/** @type {string} */ a) => [members.includes(a) ? { members } : null],
  };
}
const ask = (room, path, body, now) =>
  journeyHubInternal(room, path, new Request('https://relay.internal' + path, { method: 'POST', body: JSON.stringify(body) }), now).then((r) => r.json());

/** An env whose ROOMS reach `room` as the hub, counting the asks. */
function envOf(room, clock = () => Date.now()) {
  const asks = /** @type {string[]} */ ([]);
  return {
    asks,
    ROOMS: {
      idFromName: (/** @type {string} */ n) => n,
      get: () => ({
        fetch: async (/** @type {Request} */ req) => {
          const path = new URL(req.url).pathname;
          asks.push(path);
          return journeyHubInternal(room, path, req, clock());
        },
      }),
    },
  };
}

test('JOURNEY-RIDE the hub vouches a leader\'s journey to a rider of its party bound for the same pixel, within the hold (mutants: the wagon rider\'s party check)', async () => {
  const room = hub();
  const t0 = 1_000_000;
  assert.deepEqual(await ask(room, JOURNEY_LED_PATH, { a: LEADER, to: [420, 160] }, t0), { ok: true });
  assert.equal((await ask(room, JOURNEY_RODE_PATH, { a: RIDER, to: [420, 160] }, t0 + 1000)).rode, true, 'in the party');
  assert.equal((await ask(room, JOURNEY_RODE_PATH, { a: RIDER, to: [421, 160] }, t0 + 1000)).rode, false, 'another pixel');
  assert.equal((await ask(room, JOURNEY_RODE_PATH, { a: LEADER, to: [420, 160] }, t0 + 1000)).rode, false, 'not its own word');
  assert.equal((await ask(hub([LEADER, RIDER]), JOURNEY_RODE_PATH, { a: RIDER, to: [420, 160] }, t0)).rode, false, "another hub's");
  const strangers = hub([STRANGER, RIDER]);
  await ask(strangers, JOURNEY_LED_PATH, { a: LEADER, to: [420, 160] }, t0);
  assert.equal((await ask(strangers, JOURNEY_RODE_PATH, { a: RIDER, to: [420, 160] }, t0 + 1000)).rode, false, 'out of the party');
  assert.equal((await ask(room, JOURNEY_RODE_PATH, { a: RIDER, to: [420, 160] }, t0 + JOURNEY_RIDE_MS)).rode, true, 'at the hold');
  assert.equal((await ask(room, JOURNEY_RODE_PATH, { a: RIDER, to: [420, 160] }, t0 + JOURNEY_RIDE_MS + 1)).rode, false, 'past it');
  for (const bad of [{ a: '', to: [1, 2] }, { a: LEADER, to: [1.5, 2] }, { a: LEADER }, null])
    assert.equal((await ask(room, JOURNEY_LED_PATH, bad, t0)).error, 'ask');
});

test("JOURNEY-RIDE a leader's home tells the hub only a journey with riders aboard; a rider's home asks only a rider's", async () => {
  let now = 5_000_000;
  const env = envOf(hub(), () => now);
  const leader = { player: LEADER };
  const rider = { player: RIDER };
  await journeyLed(env, leader, { to: [420, 160], w: JOURNEY_WAYS.fast });
  assert.deepEqual(env.asks, [], 'no riders, no word');
  await journeyLed(env, leader, { to: [420, 160], w: JOURNEY_WAYS.rider, rd: 1 });
  assert.deepEqual(env.asks, [], "a rider's journey leads none");
  assert.equal(await journeyRode(env, rider, { k: 'journey', a: { to: [420, 160], w: JOURNEY_WAYS.rider } }), false, 'nothing led yet');
  await journeyLed(env, leader, { to: [420, 160], w: JOURNEY_WAYS.fast, rd: 1 });
  assert.equal(await journeyRode(env, rider, { k: 'journey', a: { to: [420, 160], w: JOURNEY_WAYS.rider } }), true);
  const asked = env.asks.length;
  assert.equal(await journeyRode(env, rider, { k: 'journey', a: { to: [420, 160], w: JOURNEY_WAYS.fast } }), false);
  assert.equal(await journeyRode(env, rider, { k: 'deposit', a: { to: [420, 160], w: JOURNEY_WAYS.rider } }), false);
  assert.equal(env.asks.length, asked, 'any other act asks nothing');
  now += JOURNEY_RIDE_MS + 1;
  assert.equal(await journeyRode(env, rider, { k: 'journey', a: { to: [420, 160], w: JOURNEY_WAYS.rider } }), false, 'the word lapsed');
  assert.equal(await journeyRode({}, rider, { k: 'journey', a: { to: [420, 160], w: JOURNEY_WAYS.rider } }), false, 'no hub');
  const broken = { ROOMS: { idFromName: () => 'x', get: () => ({ fetch: async () => { throw new Error('down'); } }) } };
  assert.equal(await journeyRode(broken, rider, { k: 'journey', a: { to: [420, 160], w: JOURNEY_WAYS.rider } }), false, 'a hub that fails');
});

test("JOURNEY-RIDE the home hands the judge `rp` on the hub's word alone: the page's is struck", async () => {
  const a = { i: '00000000000000a1', to: [420, 160], o: [200, 150], w: JOURNEY_WAYS.rider, rp: 1, at: 'world:0,0' };
  const home = { ts: 0, at: 'world:12,9' };
  assert.deepEqual(await actArgs({}, 'c', 'journey', a, home), { i: a.i, to: a.to, o: a.o, w: a.w, at: 'world:12,9' });
  assert.deepEqual(await actArgs({}, 'c', 'journey', { ...a, rp: undefined }, { ...home, rode: true }), { i: a.i, to: a.to, o: a.o, w: a.w, rp: 1, at: 'world:12,9' });
  assert.equal((await actArgs({}, 'c', 'deposit', { r: 1, g: 2, i: a.i, rp: 1 }, { ...home, rode: true })).rp, 1, 'another act is left as it came');
});

test("JOURNEY-RIDE a judge's journey minutes are believed within their bound and passed on; past it the judge is not believed", async () => {
  const judge = (body) => ({
    GS_JUDGE_KEY: 'k',
    JUDGE: { fetch: async (/** @type {Request} */ req) => (req.headers.get(JUDGE_KEY_HEADER) === 'k' ? Response.json(body) : new Response('{}', { status: 404 })) },
  });
  const a = { i: '00000000000000a1', to: [420, 160], o: [200, 150] };
  const ok = await askJudge(judge({ ok: true, set: {}, own: { c: -13 }, hm: 6240 }), 'c', 'journey', a, '{}');
  assert.deepEqual(ok, { ok: true, set: {}, own: { c: -13 }, hm: 6240 });
  assert.equal((await askJudge(judge({ ok: true, set: {}, hm: JOURNEY_MINUTES_MOST }), 'c', 'journey', a, '{}')).ok, true);
  for (const hm of [-1, 1.5, JOURNEY_MINUTES_MOST + 1, '60'])
    assert.deepEqual(await askJudge(judge({ ok: true, set: {}, hm }), 'c', 'journey', a, '{}'), { ok: false, why: 'judge' }, String(hm));
});
