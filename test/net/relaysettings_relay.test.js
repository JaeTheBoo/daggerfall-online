// The relay's settings, the hub's half (server/src/relaySettings.js): the staff page's order ('rcfg') read and set
// through the Worker's law door into the real hub, the six settings the frame used to refuse as a Discord role now taken
// by their own law through the frame and the order alike, a refused value answered in the law's own words, a replay and
// a forged order taking nothing.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server/src/index.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { SOCIAL_ROOM, SAFE_LAW_PATH } from '../../src/net/wire.js';
import { mintRelayCfgOrder, relayCfgOrderValueOk, orderValid, RELAY_CFG_ORDER_VALUE_BYTES } from '../../src/net/identityToken.js';
import { RELAY_CFG_KEYS, RELAY_CFG_VALUE_MAX } from '../../src/net/relayCfg.js';
import { relayCfgRefusal, RELAY_CFG_SET_BURST } from '../../server/src/relaySettings.js';

const subtle = globalThis.crypto.subtle;
const STAFF = 'acct-chief-000000001';
const nowS = () => Math.floor(Date.now() / 1000);

/** The hub, a developer at it, and the Worker's law door over it; the clock the test's own. */
async function stand() {
  const world = fakeRooms();
  const hub = world.room(SOCIAL_ROOM);
  hub.env.GATE_DISCORD_ROLE = '111111111111111111';
  hub.env.GRANT_MODE = 'measure';
  const keys = await hub.signer();
  const developer = hub.connect();
  await hub.hello(developer, 'dev-0001', null, { glyphs: ['dev'] });
  const env = { ROOMS: world.ROOMS, IDENTITY_PUBLIC_KEY: hub.env.IDENTITY_PUBLIC_KEY };
  const post = async (order) => {
    const response = await worker.fetch(new Request(`https://relay.example${SAFE_LAW_PATH}`, { method: 'POST', body: JSON.stringify({ order }) }), env);
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const order = (claims, privateKey = keys.privateKey) => mintRelayCfgOrder({ s: STAFF, ...claims }, privateKey, { subtle, nowS: nowS() });
  /** A frame from the developer, its answer the last `cfg` frame it heard. */
  const frame = async (k, v) => {
    await hub.raw(developer, JSON.stringify({ t: 'cfg', k, v }));
    return developer.sent.filter((sent) => sent.t === 'cfg').at(-1);
  };
  const stored = async () => (await hub.state.storage.get('relaycfg')) ?? {};
  return { world, hub, developer, post, order, frame, stored };
}

/** Runs `fn` on a clock of its own, a step at a time, so the frame's bucket refills between settings. */
async function onClock(fn) {
  const realNow = Date.now;
  let clock = 1_800_000_000_000;
  Date.now = () => clock;
  try {
    return await fn((ms) => {
      clock += ms;
    });
  } finally {
    Date.now = realNow;
  }
}

/** Every setting the frame used to refuse as a Discord role, with a value its own law takes and one it refuses. */
const SIX = Object.freeze({
  claims: ['log', 'maybe'],
  moves: ['on', 'yes'],
  eventKills: ['server', 'everyone'],
  arenaPvp: ['queue', 'shut'],
  stockLaw: ['sales,buys', 'sales,gifts'],
  bossBlows: ['log', 'player'],
});

test('the order: a look carries no setting, a set names one the relay knows with a value the door can carry, and no other kind carries either', async () => {
  const base = { o: 'rcfg', s: STAFF, i: 100, e: 160 };
  assert.equal(orderValid({ ...base, rw: 'look' }), true);
  assert.equal(orderValid({ ...base, rw: 'look', rk: 'claims' }), false, 'a look names no setting');
  assert.equal(orderValid({ ...base, rw: 'set', rk: 'claims', rv: 'log' }), true);
  assert.equal(orderValid({ ...base, rw: 'set', rk: 'claims', rv: null }), true, 'null hands it back to its var');
  assert.equal(orderValid({ ...base, rw: 'set', rk: 'notASetting', rv: 'on' }), false);
  assert.equal(orderValid({ ...base, rw: 'set', rk: 'claims' }), false, 'a set names its value');
  assert.equal(orderValid({ ...base, rw: 'shout' }), false);
  assert.equal(orderValid({ o: 'mute', s: STAFF, mu: 0, rk: 'claims', i: 100, e: 160 }), false, 'a mute carries no setting');
  assert.equal(relayCfgOrderValueOk('x'.repeat(RELAY_CFG_ORDER_VALUE_BYTES)), true);
  assert.equal(relayCfgOrderValueOk('x'.repeat(RELAY_CFG_ORDER_VALUE_BYTES + 1)), false, "past the door's bytes");
  assert.equal(relayCfgOrderValueOk('"'.repeat(RELAY_CFG_ORDER_VALUE_BYTES / 2 + 1)), false, 'a quote is two bytes in the order');
  assert.equal(relayCfgOrderValueOk('x'.repeat(RELAY_CFG_VALUE_MAX + 1)), false);
  assert.equal(relayCfgOrderValueOk('   '), false, 'no words');
  const keys = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  for (const value of ['x'.repeat(RELAY_CFG_ORDER_VALUE_BYTES), '"'.repeat(RELAY_CFG_ORDER_VALUE_BYTES / 2), 'é'.repeat(RELAY_CFG_ORDER_VALUE_BYTES / 2)]) {
    const sealed = await mintRelayCfgOrder({ s: 'x'.repeat(40), rw: 'set', rk: 'stockLaw', rv: value }, keys.privateKey, { subtle, nowS: nowS() });
    assert.ok(sealed.length <= 1024, `the longest set fits the law door (${sealed.length})`);
  }
});

test("the six settings the frame refused as a Discord role are taken by their own law, and refused in that law's words", async () => {
  for (const [k, [good, bad]] of Object.entries(SIX)) {
    assert.equal(relayCfgRefusal(k, good), null, `${k} ${good}`);
    const refusal = relayCfgRefusal(k, bad);
    assert.equal(typeof refusal, 'string', `${k} ${bad} refused`);
    assert.ok(refusal.startsWith(`${k} is `) && !/Discord/.test(refusal), `${k}'s own words: ${refusal}`);
  }
  assert.equal(relayCfgRefusal('stockLaw', 'none'), null);
  assert.equal(relayCfgRefusal('stockLaw', 'all'), null);
  assert.equal(relayCfgRefusal('arenaPvp', 'open'), null);
  assert.equal(relayCfgRefusal('gateRole', 'log'), "gateRole is a Discord role's id, 15 to 21 digits - not its name or its mention", 'a role is still a role');

  await onClock(async (tick) => {
    const { frame, stored } = await stand();
    for (const [k, [good, bad]] of Object.entries(SIX)) {
      tick(5000);
      assert.deepEqual(await frame(k, good), { t: 'cfg', k, v: good }, `/relay ${k} ${good}`);
      tick(5000);
      const refused = await frame(k, bad);
      assert.equal(typeof refused.error, 'string', `/relay ${k} ${bad} refused`);
      assert.ok(!/Discord/.test(refused.error));
    }
    assert.deepEqual(await stored(), Object.fromEntries(Object.entries(SIX).map(([k, [good]]) => [k, good])), 'each good one kept, no bad one');
  });
});

test('the order through the law door: a look reads each setting the hub holds and its var, a set keeps one by the same walk as the frame', async () => {
  await onClock(async (tick) => {
    const { post, order, frame, stored } = await stand();
    const look = await post(await order({ rw: 'look' }));
    assert.equal(look.status, 200, JSON.stringify(look.body));
    assert.deepEqual(Object.keys(look.body.settings).sort(), [...RELAY_CFG_KEYS].sort());
    assert.deepEqual(look.body.settings.gateRole, { held: null, fromVar: '111111111111111111' });
    assert.deepEqual(look.body.settings.claims, { held: null, fromVar: null });

    for (const [k, [good]] of Object.entries(SIX)) {
      tick(2000);
      const set = await post(await order({ rw: 'set', rk: k, rv: good }));
      assert.deepEqual([set.status, set.body], [200, { ok: true, k, v: good }], `${k} by the order`);
    }
    tick(2000);
    const refused = await post(await order({ rw: 'set', rk: 'moves', rv: 'sideways' }));
    assert.equal(refused.status, 409);
    assert.deepEqual([refused.body.why, refused.body.k], ['refused', 'moves']);
    assert.match(refused.body.refusal, /^moves is log, on, off/);
    assert.equal((await stored()).moves, 'on', 'the refused value kept nothing');

    tick(2000);
    const handedBack = await post(await order({ rw: 'set', rk: 'gateRole', rv: '222222222222222222' }));
    assert.equal(handedBack.body.v, '222222222222222222');
    tick(2000);
    const back = await post(await order({ rw: 'set', rk: 'gateRole', rv: null }));
    assert.deepEqual(back.body, { ok: true, k: 'gateRole', v: '111111111111111111' }, 'null hands it back to its var');
    const after = await post(await order({ rw: 'look' }));
    assert.deepEqual(after.body.settings.gateRole, { held: null, fromVar: '111111111111111111' });
    assert.deepEqual(after.body.settings.stockLaw, { held: 'sales,buys', fromVar: null });

    // the frame and the order keep one store: a developer's /relay reads what the page set
    tick(5000);
    assert.deepEqual(await frame('claims', 'on'), { t: 'cfg', k: 'claims', v: 'on' });
    const read = await post(await order({ rw: 'look' }));
    assert.equal(read.body.settings.claims.held, 'on');
  });
});

test('a set said twice is taken once, the hub bounds how many sets a second, and a forged order wakes no room', async () => {
  await onClock(async (tick) => {
    const { post, order, stored } = await stand();
    const sealed = await order({ rw: 'set', rk: 'egDrain', rv: 'on' });
    assert.equal((await post(sealed)).status, 200);
    const again = await post(sealed);
    assert.deepEqual([again.status, again.body.why], [409, 'again'], 'a replay takes nothing');

    tick(10_000);
    const answers = [];
    // each its own setting: a signature is the same for the same claims in the same second, which reads as a replay
    const switches = ['grantRoll', 'grantStrip', 'grantDoor', 'lootDoor', 'leaseDoor', 'groundGate'];
    for (let index = 0; index < RELAY_CFG_SET_BURST + 2; index++) answers.push((await post(await order({ rw: 'set', rk: switches[index], rv: 'on' }))).body);
    assert.ok(answers.slice(0, RELAY_CFG_SET_BURST).every((answer) => answer.ok === true));
    assert.equal(answers.at(-1).why, 'rate', 'past the burst, held back');

    const forger = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const before = JSON.stringify(await stored());
    const forged = await post(await order({ rw: 'set', rk: 'egDrain', rv: 'off' }, forger.privateKey));
    assert.equal(forged.status, 403);
    assert.equal(JSON.stringify(await stored()), before, 'nothing kept');
  });
});
