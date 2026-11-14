// A dragon's fighter says its body in its own word (`vt`), so the cell's count believes a potion or a heal; a fighter
// the count has felled lands no blow while the count is enforced; and a fighter stands at the level its token signs.
// Over the wire, the session, the real Room in a real cell, and the dragon's host over fakes.
// tools/mutants/raidfixes.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  validDragonIn, parseClient, relaySupportsDragonBody, DRAGON_BODY_RELAY_MIN, DRAGON_KINDS, BODY_WORD_MAX, BODY_WORD_HZ_MAX, cellRoomOfWire, PIXEL_UNITS,
} from '../../../src/net/wire.js';
import { dragonTimes, dragonFightId, isDragonOmen, pixelCentreNative, DRAGON_BRAIN_V, DRAGON_NATIVE_PER_M } from '../../../src/net/dragon/dragonLaw.js';
import { RELAY_KEY, dragonOmenFrom, siteOf, aged } from '../../dragonOmen.mjs';
import { DRAGON_TICK_MS, DRAGON_TTK_S } from '../../../src/net/dragon/dragonBrain.js';
import { orbitLeg } from '../../../src/net/dragon/dragonBody.js';
import { dpsRef } from '../../../src/net/gate/gateBrain.js';
import { bodyStruck, BODY_DEFAULT, BODY_SAY_MS } from '../../../src/net/bossBody.js';
import { relayVersionAtLeast } from '../../relayVersion.mjs';
import { fakeRooms } from '../../fakeRoom.mjs';
import { fakeSocketClass } from '../../fakeSocket.mjs';
import { OnlineSession } from '../../../src/net/online.js';
import { createDragonHost } from '../../../src/scenes/dragonHost.js';
import { createDragonLink } from '../../../src/net/dragon/dragonLink.js';
import { installDwarvenDragon } from '../../../src/characters/dwarvenDragon.js';
import { validDragonOut } from '../../../src/net/wire.js';

const ENFORCE = JSON.stringify({ enforce: true });
const OMEN = await dragonOmenFrom(500_000), { w: W } = OMEN;
const TT = dragonTimes(OMEN);
const { px: PX, py: PY } = siteOf(OMEN);
const SX = (PX + 0.5) * PIXEL_UNITS, SZ = (499 - PY + 0.5) * PIXEL_UNITS;
const CELL = cellRoomOfWire(SX, SZ);
const ID = dragonFightId(W, SX, SZ);
const at = (mx, mz, extra = {}) => ({ x: SX + mx * DRAGON_NATIVE_PER_M, y: 0, z: SZ + mz * DRAGON_NATIVE_PER_M, yaw: 0, pitch: 0, ...extra });
const IN = (o = {}) => ({ k: 'in', w: W, bv: DRAGON_BRAIN_V, lv: 20, sx: SX, sz: SZ, ...o });
const fightIn = (r) => r.room._dg?.fights?.get(ID) ?? null;
async function withSky(fn, { env = {} } = {}) {
  const realNow = Date.now; let clock = TT.landAt + 60_000;
  try {
    Date.now = () => clock;
    const r = aged(fakeRooms({ now: () => clock }).room(CELL));
    r.env.GATE_SIGNING_KEY = RELAY_KEY.pkcs8;
    Object.assign(r.env, env);
    const tick = async (n = 1) => { for (let i = 0; i < n; i++) { clock += DRAGON_TICK_MS; if (r.alarm.at != null && clock >= r.alarm.at) await r.fire(); } };
    const say = (ws, o) => r.raw(ws, JSON.stringify({ t: 'dragon', ...o }));
    await fn({ r, tick, say, now: () => clock });
  } finally { Date.now = realNow; }
}

test('the dragon’s wire: a body’s word is its share in whole thousandths, 0 to the whole, and nothing else rides it; the first relay that hears it is named, and this tree’s relay is one', () => {
  assert.ok(DRAGON_KINDS.includes('vt'));
  assert.deepEqual(validDragonIn({ k: 'vt', v: 640, junk: 1 }), { k: 'vt', v: 640 });
  assert.deepEqual(validDragonIn({ k: 'vt', v: 0 }), { k: 'vt', v: 0 });
  assert.deepEqual(validDragonIn({ k: 'vt', v: BODY_WORD_MAX }), { k: 'vt', v: BODY_WORD_MAX });
  for (const v of [-1, BODY_WORD_MAX + 1, 1.5, '5', null, undefined]) assert.equal(validDragonIn({ k: 'vt', v }), null, `v ${String(v)}`);
  assert.deepEqual(parseClient(JSON.stringify({ t: 'dragon', k: 'vt', v: 7 }), { hasHello: true }), { t: 'dragon', k: 'vt', v: 7 });
  assert.equal(relaySupportsDragonBody(`world${DRAGON_BODY_RELAY_MIN - 1}`), false);
  assert.equal(relaySupportsDragonBody(`world${DRAGON_BODY_RELAY_MIN}`), true);
  assert.equal(relaySupportsDragonBody('nonsense'), false);
  assert.equal(relaySupportsDragonBody(`world${334}`), false, 'the last relay that takes the word for junk');
  assert.ok(relayVersionAtLeast(DRAGON_BODY_RELAY_MIN), 'the relay this tree builds hears it');
});

test('the session: my body’s word goes down the dragon’s cell’s socket on the body’s own bucket, and to no relay older than the first that hears it', () => {
  const link = (v) => {
    const { FakeWS, sockets } = fakeSocketClass();
    let t = 1e6;
    const o = new OnlineSession({ url: 'wss://relay.test', name: 'Mac', id: 'peer-me', secret: 'secret-of-peer-me', WebSocketImpl: FakeWS, now: () => t, presence: false, acct: 'acct-me', asecret: 'secret-of-acct-me' });
    o.join(CELL, null);
    const ws = sockets[0]; ws.open();
    ws.receive({ t: 'welcome', id: 'peer-me', peers: [], n: 1, v });
    return { o, pass: (ms) => { t += ms; }, sent: () => ws.sent.map((x) => JSON.parse(x)).filter((m) => m.t === 'dragon') };
  };
  const a = link(`world${DRAGON_BODY_RELAY_MIN}`);
  assert.equal(a.o.sendDragon({ k: 'vt', v: 500 }, CELL), true);
  assert.deepEqual(a.sent(), [{ t: 'dragon', k: 'vt', v: 500 }]);
  // the body's bucket, never the dragon frames': a second's worth of body words passes, the next is held, and a blow
  // still goes
  let passed = 1;
  for (let i = 0; i < BODY_WORD_HZ_MAX + 3; i++) if (a.o.sendDragon({ k: 'vt', v: 400 + i }, CELL)) passed++;
  assert.equal(passed, BODY_WORD_HZ_MAX, 'the body word’s own rate');
  assert.equal(a.o.sendDragon({ k: 'hit', d: 10, r: 1 }, CELL), true, 'a blow is not held by it');
  assert.equal(a.o.sendDragon({ k: 'vt', v: 100 }, cellRoomOfWire(SX + 40 * PIXEL_UNITS, SZ)), false, 'a cell I hold no socket of');
  const old = link(`world${DRAGON_BODY_RELAY_MIN - 1}`);
  assert.equal(old.o.sendDragon({ k: 'vt', v: 500 }, CELL), false, 'an older relay takes it for junk');
  assert.equal(old.o.sendDragon({ k: 'hit', d: 10, r: 1 }, CELL), true, 'its blows still go');
  assert.deepEqual(old.sent().map((m) => m.k), ['hit']);
});

test('the dragon’s cell: a fighter’s own word of its body mends its count out of its budget, so blows that would have felled it leave it standing; a word from one in no fight is not heard', async () => {
  await withSky(async ({ r, tick, say, now }) => {
    const a = r.connect(), b = r.connect();
    await r.hello(a, 'peer-0001', at(40, 0)); await r.hello(b, 'peer-0002', at(45, 0));
    await say(b, { k: 'vt', v: 1000 });
    assert.equal(fightIn(r), null, 'no fight: nothing made of it');
    await say(a, IN()); await say(b, IN());
    await tick(2);
    const f = fightIn(r), pa = f.players['acct-peer-0001'], pb = f.players['acct-peer-0002'];
    const line = BODY_DEFAULT.body;
    // each takes six tenths of a body; one drinks a potion and says so, the other says nothing
    assert.equal(bodyStruck(pa, 0.6, now(), line), false);
    assert.equal(bodyStruck(pb, 0.6, now(), line), false);
    await say(a, { k: 'vt', v: 800 });
    assert.ok(Math.abs(pa.bd.v - 0.8) < 1e-9, `its mend believed, to the share it said: ${pa.bd.v}`);
    assert.ok(Math.abs(pa.bd.h - 0.4) < 1e-9, 'and counted as believed');
    assert.ok(Math.abs(pb.bd.v - 0.4) < 1e-9, 'the silent one’s count stands where the blows left it');
    assert.equal(bodyStruck(pa, 0.6, now(), line), false, 'the one who said its mend stands a second blow');
    assert.equal(bodyStruck(pb, 0.6, now(), line), true, 'the silent one falls by the count');
    assert.equal(a.meters.junk ?? 0, 0, 'a body’s word is no junk');
  }, { env: { BOSS_BODY: ENFORCE } });
});

test('the dragon’s cell: a fighter the count has felled lands no blow while the count is enforced, and lands it while the count only measures', async () => {
  for (const [env, lands] of [[{ BOSS_BODY: ENFORCE }, false], [{}, true]]) {
    await withSky(async ({ r, tick, say, now }) => {
      const a = r.connect(); await r.hello(a, 'peer-0001', at(40, 0));
      await say(a, IN());
      await tick(2);
      const p = fightIn(r).players['acct-peer-0001'];
      await say(a, { k: 'hit', d: 30, r: 1 });
      assert.equal(p.dealt, 30, 'standing, its blow lands');
      assert.equal(bodyStruck(p, 1, now(), BODY_DEFAULT.body), true, 'the count takes it to nothing');
      await tick(4);
      await say(a, { k: 'hit', d: 30, r: 1 });
      assert.equal(p.dealt, lands ? 60 : 30, lands ? 'measured only: it strikes on' : 'felled by the count: it strikes nothing');
      if (lands) return;
      await say(a, { k: 'vt', v: 1000 });
      await tick(4);
      await say(a, { k: 'hit', d: 30, r: 1 });
      assert.equal(p.bd.dn, true, 'its own word stands a felled body up no more');
      assert.equal(p.dealt, 30, 'and it still strikes nothing');
    }, { env });
  }
});

test('the dragon’s cell: a body’s words are metered on the body’s own bucket, so a second’s worth of them holds back no blow', async () => {
  await withSky(async ({ r, tick, say }) => {
    const a = r.connect(); await r.hello(a, 'peer-0001', at(40, 0));
    await say(a, IN());
    await tick(2);
    for (let i = 0; i < 8; i++) await say(a, { k: 'vt', v: 900 + i });
    await say(a, { k: 'hit', d: 30, r: 1 });
    assert.equal(fightIn(r).players['acct-peer-0001'].dealt, 30, 'the blow after them lands');
  });
});

test('the dragon’s cell: a fighter stands at the level its token signs, above or below the level its page says; the page’s word stands where the token signs none', async () => {
  await withSky(async ({ r, say }) => {
    const a = r.connect(), b = r.connect(), c = r.connect();
    await r.hello(a, 'peer-0001', at(40, 0), { charLevel: 3 });
    await r.hello(b, 'peer-0002', at(45, 0), { charLevel: 40 });
    await r.hello(c, 'peer-0003', at(50, 0));
    await say(a, IN({ lv: 60 })); await say(b, IN({ lv: 12 })); await say(c, IN({ lv: 25 }));
    const f = fightIn(r);
    assert.deepEqual(['acct-peer-0001', 'acct-peer-0002', 'acct-peer-0003'].map((s) => f.players[s].lv), [3, 40, 25]);
    assert.equal(f.max, DRAGON_TTK_S * (dpsRef(3) + dpsRef(40) + dpsRef(25)), 'each share at that level');
  });
});

installDwarvenDragon({ fetchBytes: async () => new Uint8Array(0) });
let HW = 500_000;
while (!isDragonOmen({ w: HW, s: 0x5eed1234 })) HW++;
const HT = dragonTimes({ w: HW, s: 0x5eed1234 });
const SITE = { w: HW, lane: 0, px: 205, py: 214, ...pixelCentreNative(205, 214), near: 'Here' };
const M = 40;
function screen() {
  const S = { t: HT.landAt + 1000, sent: [], P: { health: 100, maxHealth: 200, level: 20 } };
  const link = createDragonLink({ now: () => S.t, site: () => S.host.site(), say: () => {} });
  S.host = createDragonHost({
    now: () => S.t, link, sites: { of: (o) => (o.w === HW ? SITE : null) },
    online: { ready: () => true, send: (w, cell) => { S.sent.push({ ...w, cell }); return true; } },
    local: (nx, nz) => [nx / M, nz / M], native: (x, z) => [x * M, z * M],
    ground: () => 0, feet: () => [SITE.sx / M, 0, SITE.sz / M - 100], eye: () => [SITE.sx / M, 1.6, SITE.sz / M - 100], level: () => 20,
    player: () => S.P, hurt: () => {}, save: () => 50, mid: () => {}, say: () => {}, audio: { play3d: () => {} },
  });
  S.st = (x = {}) => link.word(validDragonOut({ t: 'dragon', w: HW, sx: SITE.sx, sz: SITE.sz, k: 'st', b: 0, ph: 1, h: 1000, m: 1000, md: 0, mu: 0, sh: 0, legs: [orbitLeg(HT.landAt, 0, 0, 55, 0, 1, 30)], blows: [], n: 1, lv: HT.leaveAt, op: 0, fell: null, gone: null, ...x }));
  S.run = (ms, step = 50) => { for (let k = 0; k < ms; k += step) { S.host.frame(); S.t += step; } };
  S.host.omen({ w: HW, s: 0x5eed1234 });
  S.host.frame();
  return S;
}
const bodies = (S) => S.sent.filter((w) => w.k === 'vt');

test('the dragon’s host: in its fight and alive I say my body’s share to its site’s cell, again when it moves and no sooner than the count’s pace; never before the fight is mine, dead, or once it has fallen', () => {
  const S = screen();
  S.run(1000);
  assert.equal(bodies(S).length, 0, 'not in its fight yet');
  S.st();
  S.run(100);
  assert.deepEqual(bodies(S), [{ k: 'vt', v: 500, cell: cellRoomOfWire(SITE.sx, SITE.sz) }], 'half my health, in thousandths');
  S.P.health = 150;
  S.run(BODY_SAY_MS + 100);
  assert.deepEqual(bodies(S).map((w) => w.v), [500, 750], 'a potion drunk, said');
  S.P.health = 0;
  S.run(BODY_SAY_MS * 3);
  assert.equal(bodies(S).length, 2, 'the dead say nothing');
  S.P.health = 60;
  S.st({ fell: { at: S.t, top: [], n: 1 } });
  S.run(BODY_SAY_MS * 3);
  assert.equal(bodies(S).length, 2, 'nor once it has fallen');
  const G = screen();
  G.st();
  G.run(100);
  G.P.health = 150;
  G.st({ gone: G.t });
  G.run(BODY_SAY_MS * 3);
  assert.deepEqual(bodies(G).map((w) => w.v), [500], 'nor once it has gone');
});
