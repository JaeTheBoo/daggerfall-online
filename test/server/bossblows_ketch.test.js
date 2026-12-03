// The Sky Ketch under BOSS_BLOWS (server/src/ketchBlows.js):
// honest and cheating crews over the real relay Room with the game server in this process, each against `page`. A blow
// on the Tonal Warden or a construct is rolled on the striker's own record against the page's stand-in, then judged by
// the voyage's law; the count's changes go to the game server's count of the character. tools/mutants/raid.json.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossBody } from '../../src/net/bossBlowLaw.js';
import { spellKey } from '../../src/net/gsWire.js';
import { SOCIAL_ROOM, validKetchIn, validKetchOut } from '../../src/net/wire.js';
import { instanceOwnerOf } from '../../src/net/instanceRoom.js';
import { ketchRoomKey, ketchVoyageOf, KT_STAGE } from '../../src/net/ketch/ketchLaw.js';
import { deckToDungeon } from '../../src/net/ketch/ketchDeck.js';
import { KETCH_SEAM, KW_ID, KW_FORK_ID0, KW_TRAITS_KEY } from '../../src/net/ketch/ketchWarden.js';
import { createKetchLink } from '../../src/net/ketch/ketchLink.js';
import { KT_KIND_BY_K } from '../../src/net/ketch/ketchConstructs.js';
import { newVoyage, voyageStateOf } from '../../src/net/ketch/ketchBrain.js';
import { KT_LOOKS, KT_WARDEN_LOOK, createKetchFight } from '../../src/scenes/ketch/ketchFight.js';
import { ketchKindName } from '../../src/systems/ketch/ketchWords.js';
import { createBossBlows, bossBodyOf, KT_STAND_INS } from '../../game-server/src/bossBlows.js';
import { bossCarried } from '../../game-server/src/bossCarry.js';
import { installRoomMods } from '../../game-server/src/mods.js';
import { bossTraitsOf, relayBossTraits } from '../../src/systems/bossTraits.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { bodyStruck } from '../../src/net/bossBody.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { SPELL } from '../../tools/lib/playKinds.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const HAVE = !!ARENA2 && existsSync(ARENA2);
const NO_DATA = HAVE ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const KEY = 'k'.repeat(40);
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);
const quiet = async (fn) => {
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, keep);
  }
};
const V1 = ketchVoyageOf(1);
/** A pose on the deck at `x, y, z` (its frame), in the dungeon's. */
const at = (x, y, z) => { const [a, b, c] = deckToDungeon(x, y, z); return { x: a, y: b, z: c, yaw: 0, pitch: 0, mv: 0 }; };
const SAVE = (kind, level) => characterSave(ARENA2, { name: 'Brakka', kind, level, spells: [SPELL.wizardsFire, SPELL.shock] });

test('the Sky Ketch as the game server rolls on it: the page\'s own stand-ins (the Warden with the traits her page gives her, a fork, each construct by its kind); its wire carries a miss, the terms and the welcome\'s `bb`; the link keeps it for the voyage (mutants: the stand-ins; the wire; the link)', async () => {
  installRoomMods();   // the constructs' rows, as the game server installs them at its boot
  const w = bossBodyOf(new Map(), { k: 'w', b: 'kt' });
  assert.deepEqual([w.mobileType, w.name], [KT_WARDEN_LOOK.mobile, KT_WARDEN_LOOK.name]);
  assert.deepEqual(bossTraitsOf(w).map((x) => x.id ?? x), relayBossTraits(KW_TRAITS_KEY, KT_WARDEN_LOOK.mobile).map((x) => x.id ?? x), 'her traits as her page rolls them, on her key');
  assert.equal(bossBodyOf(new Map(), { k: 'f', b: 'kt', m: 2 }).mobileType, KT_WARDEN_LOOK.mobile);
  for (const K of KT_KIND_BY_K) {
    assert.deepEqual(KT_STAND_INS.kinds[K.k], { mobile: KT_LOOKS[K.key].mobile, name: ketchKindName(K.key) }, K.key);
    const e = bossBodyOf(new Map(), { k: 'k', b: 'kt', m: K.k });
    assert.deepEqual([e.mobileType, e.name], [KT_LOOKS[K.key].mobile, ketchKindName(K.key)]);
  }
  // two constructs of one kind: each its own stand-in, by its own id, as the page makes them (ketchFight.js)
  const kept = new Map();
  const [c5, c6] = [5, 6].map((i) => bossBodyOf(kept, { k: 'k', b: 'kt', m: 1, i }));
  assert.notEqual(c5, c6, 'one stand-in a body');
  assert.deepEqual([c5.hostI, c6.hostI], [5, 6], 'each by its own id, never its kind');
  assert.deepEqual(readBossBody({ k: 'k', b: 'kt', m: 3 }), { k: 'k', b: 'kt', m: 3 });
  assert.deepEqual(readBossBody({ k: 'f', b: 'kt', m: 1 }), { k: 'f', b: 'kt', m: 1 });
  assert.equal(readBossBody({ k: 'k', b: 'kt' }), null, 'a construct by its kind');
  assert.deepEqual(validKetchIn({ k: 'hit', o: KW_ID, q: 3, d: 0, r: 0, sw: 2 }), { k: 'hit', o: KW_ID, q: 3, d: 0, r: 0, sw: 2 });
  assert.deepEqual(validKetchIn({ k: 'hit', o: 7, q: 3, d: 4, r: 2, sp: [0, 9] }), { k: 'hit', o: 7, q: 3, d: 4, r: 2, sp: [0, 9] });
  assert.equal(validKetchIn({ k: 'hit', o: 7, q: 3, d: -1, r: 0 }), null);
  assert.equal(validKetchIn({ k: 'hit', o: 7, q: 3, d: 4, r: 1, sp: [0, 9] }), null, 'a shaft names no spell');
  // the link and the page's doors: the welcome's word holds for the voyage; a miss goes out only where it rolls
  const st = JSON.parse(JSON.stringify(voyageStateOf(newVoyage(ketchRoomKey(1, await instanceOwnerOf('acct-alice')), V1.at + 1000), V1.at + 1000)));
  const raw = validKetchOut(st);
  assert.ok(raw, 'a plain state reads');
  assert.equal(validKetchOut({ ...st, bb: 1 })?.bb, 1);
  const sent = [];
  const L = createKetchLink({ now: () => 1 });
  const F = createKetchFight({ link: L, now: () => 1, sendHit: (h) => sent.push(h) });
  F.frame();
  L.word(raw);
  assert.equal(L.served(), false);
  L.word(validKetchOut({ ...st, bb: 1 }));
  L.word(raw);
  assert.equal(L.served(), true, 'the welcome holds for the voyage');
  // in her fight: a swing that reached her for nothing goes out with its way where the server rolls; else nowhere
  const f = KETCH_SEAM.new({ room: 'kt', fi: 1, now: 1 });
  KETCH_SEAM.join(f, 'acct-alice', 'alice', 20, 1);
  f.op = 0;
  const mine = validKetchOut(JSON.parse(JSON.stringify({ ...KETCH_SEAM.stateOf(f), me: 1 })));
  L.word(mine);
  // her page's stand-in rolls her traits on her key in every language, as the game server does
  assert.equal(F.bossTarget()?.entity.traitsKey, KW_TRAITS_KEY);
  assert.equal(F.bossHit({ d: 0, r: HIT_KINDS.Melee, how: { sw: 2 } }), true);
  assert.deepEqual(sent.map((h) => [h.o, h.d, h.r, h.sw]), [[KW_ID, 0, HIT_KINDS.Melee, 2]]);
  L.leave();
  assert.equal(L.served(), false);
  L.word(raw);
  L.word(mine);
  assert.equal(F.bossHit({ d: 0, r: HIT_KINDS.Melee, how: { sw: 2 } }), false, 'under the page\'s numbers a blow for nothing is none');
  assert.equal(F.bossHit({ d: 30, r: HIT_KINDS.Melee, how: { sw: 2 } }), true);
  assert.deepEqual(sent.at(-1), { o: KW_ID, d: 30, r: HIT_KINDS.Melee, q: sent.at(-1).q }, 'and carries no terms');
});

/** The captain's ship over the real Room with `mode`, its game server in this process: the captain (a `kind` record
 *  whose token signs `cl`) standing at `pose`, in the Tonal Warden's fight, its ward down. */
async function ship(mode, { kind = 'ranger', level = 20, cl = level, judge = true, vits = null, rolls = seeded(11), pose = at(0, 0, 200) } = {}) {
  let clock = V1.at + 60_000;
  Date.now = () => clock;   // the caller puts the real clock back
  const vitals = vits ? { read: (s, ci) => bossCarried(vits.get(ci), false), write: (s, ci, c) => bossCarried(vits.get(ci), false, c) } : null;
  const boss = createBossBlows({ arena2: ARENA2, rolls, vitals });
  const save = await SAVE(kind, level);
  const ci = CI(77);
  const world = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const hub = world.room(SOCIAL_ROOM), members = ['acct-alice', 'acct-bobby'];
  for (const m of members) hub.store.set(`acct:${m}`, { name: m.slice(5), party: 'p1' });
  hub.store.set('party:p1', { id: 'p1', leader: members[0], members, invites: [], away: {} });
  const r = world.room(ketchRoomKey(1, await instanceOwnerOf('acct-alice')));
  const asked = [];
  Object.assign(r.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    ...(judge ? { JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); return new Response(JSON.stringify(ask ? await boss.answer(ask) : { ok: false })); } } } : {}),
  });
  const me = r.connect();
  await r.hello(me, 'alice', pose, { charLevel: cl, rc: 1, ci });
  const V = r.room._kt;
  V.sg = KT_STAGE.bridge; V.bridge = { at: clock, by: 'alice' };
  V.wf = KETCH_SEAM.new({ room: V.key, fi: 1, now: clock });
  KETCH_SEAM.join(V.wf, 'acct-alice', 'alice', V.players['acct-alice'].lv, clock);
  V.wf.op = 0;
  let q = 1;
  const say = (o) => r.raw(me, JSON.stringify({ t: 'kt', ...o }));
  /** `n` blows of kind `r` on body `o`, `gap` ms apart, each saying `d`: what the Warden took (or `took()`). */
  const strike = async (n, rk, d, gap, extra = () => ({}), o = KW_ID, took = () => V.wf.players['acct-alice'].dealt) => {
    const was = took();
    for (let i = 0; i < n; i++) {
      clock += gap;
      V.wf.ward = null; V.wf.outUntil = 0;
      await r.pose(me, r.room._all().get(me).pose ?? pose);
      await say({ k: 'hit', o, q: q++, d, r: rk, ...extra() });
    }
    return took() - was;
  };
  return { r, V, me, say, boss, ci, asked, strike, sub: 'acct-alice', step: (ms) => (clock += ms), now: () => clock, fire: () => r.fire() };
}

/** A `kind` record's book at `level`, folded as the game server folds it. */
async function bookOf(kind, level) {
  const b = createBossBlows({ arena2: ARENA2 });
  await b.answer({ f: 't', saves: [{ ci: CI(43), rev: REV(43), save: await SAVE(kind, level), firm: null }], blows: [], hurts: [] });
  return b.sheets.get(CI(43)).sheet.spells;
}

test('the Sky Ketch under BOSS_BLOWS=server: the welcome says `bb`; a page that claims the cap every shaft lands what its record rolls, where under `page` it lands the purse; a level-1 record lands a level-1\'s; a burst faster than its bow lands its bank; a shaft from off the bridge, and one from a crewmate not in the fight, nothing; no game server, nothing (mutants: the roll asked; the answer landed; the welcome)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const page = await ship(null);
      assert.equal(page.me.sent.find((m) => m.t === 'kt' && m.k === 'st').bb, undefined, 'the page\'s numbers: no word');
      const capped = await page.strike(20, HIT_KINDS.Shaft, 5000, 2500);
      const server = await ship('server');
      assert.equal(server.me.sent.find((m) => m.t === 'kt' && m.k === 'st').bb, 1);
      const rolled = await server.strike(20, HIT_KINDS.Shaft, 5000, 2500);
      t.diagnostic(`20 shafts claiming 5,000: the page's ${capped}, the server's ${rolled}`);
      assert.ok(rolled > 0 && rolled < capped / 3, `the record's rolls (${rolled}), not the cap the page claimed (${capped})`);
      assert.ok(server.asked.length >= 20 && server.asked[0].f.startsWith('kt:'), 'asked each blow in the voyage\'s name');
      assert.ok(server.asked.some((a) => a.blows.some((b) => b.hs > 0 && b.hs < 1)), 'the body\'s share of its health, once struck, rides a shaft');
      const lowPage = await ship(null, { kind: 'mage', level: 1, cl: 1 });
      const lowCapped = await lowPage.strike(20, HIT_KINDS.Spell, 5000, 2500);
      const low = await ship('server', { kind: 'mage', level: 1, cl: 1 });
      const lowBook = await bookOf('mage', 1);
      const lowGot = await low.strike(20, HIT_KINDS.Spell, 5000, 2500, () => ({ sp: [0, spellKey(lowBook[0])] }));
      assert.ok(lowGot > 0 && lowGot < lowCapped / 3, `a level-1 record's (${lowGot}), not the cap its page claimed (${lowCapped})`);
      const quick = await ship('server');
      const burst = [];
      for (let i = 0; i < 8; i++) burst.push(await quick.strike(1, HIT_KINDS.Shaft, 5000, 30));
      assert.ok(burst.filter((d) => d > 0).length <= 2, `a burst lands its bank at most: ${burst}`);
      const far = await ship('server', { pose: at(0, 0, 30) });
      assert.equal(await far.strike(6, HIT_KINDS.Shaft, 5000, 2500), 0, 'off the bridge');
      const bob = far.r.connect();
      await far.r.hello(bob, 'bobby', at(0, 0, 200), { charLevel: 20, rc: 1, ci: CI(78) });
      await far.r.raw(bob, JSON.stringify({ t: 'kt', k: 'hit', o: KW_ID, q: 9000, d: 5000, r: 1 }));
      assert.equal(far.V.wf.hp, far.V.wf.max, 'a crewmate not in the fight lands nothing');
      assert.equal(far.asked.reduce((s, a) => s + a.blows.length, 0), 0, 'judged first: neither is ever rolled');
      const down = await ship('server', { judge: false });
      assert.equal(await down.strike(6, HIT_KINDS.Shaft, 5000, 2500), 0, 'no answer: nothing, never the page\'s number');
    });
  } finally {
    Date.now = realNow;
  }
});

test('the Sky Ketch under BOSS_BLOWS=server, honest crews: a ranger whose page sends nothing but that its shaft met lands its record\'s rolls, about what the game server rolls alone; a mage\'s named spells land, an unnamed one nothing; a fighter\'s swing at her side lands, from across the bridge nothing; a shaft on a fork and on a construct asks their stand-ins (mutants: the bodies)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const ranger = await ship('server', { rolls: seeded(9) });
      const got = await ranger.strike(40, HIT_KINDS.Shaft, 0, 2500);
      const alone = createBossBlows({ arena2: ARENA2, rolls: seeded(9) });
      await alone.answer({ f: 't', saves: [{ ci: CI(40), rev: REV(40), save: await SAVE('ranger', 20), firm: null }], blows: [], hurts: [] });
      let own = 0;
      for (let i = 0; i < 40; i++) own += (await alone.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci: CI(40), r: HIT_KINDS.Shaft, t: { k: 'w', b: 'kt' }, at: 1_000_000 + i * 2500 }], hurts: [] })).d[0][1];
      t.diagnostic(`40 honest shafts: through the room ${got}, the game server alone ${own}`);
      assert.ok(got > 0.5 * own && got < 1.5 * own, `about the record's: ${got} against ${own}`);
      const mage = await ship('server', { kind: 'mage' });
      assert.equal(await mage.strike(4, HIT_KINDS.Spell, 40, 2500), 0, 'a spell it does not name lands nothing');
      const book = await bookOf('mage', 20);
      assert.ok((await mage.strike(20, HIT_KINDS.Spell, 0, 2500, () => ({ sp: [0, spellKey(book[0])] }))) > 0, 'the mage\'s named spells');
      const near = await ship('server', { kind: 'fighter', pose: at(0, 0, 208) });
      assert.ok((await near.strike(20, HIT_KINDS.Melee, 0, 2500, () => ({ sw: 2 }))) > 0, 'a swing at her side');
      const across = await ship('server', { kind: 'fighter', pose: at(0, 0, 186) });
      assert.equal(await across.strike(6, HIT_KINDS.Melee, 5000, 2500, () => ({ sw: 2 })), 0, 'a swing from across the bridge');
      assert.equal(across.asked.reduce((s, a) => s + a.blows.length, 0), 0, 'judged first: a swing out of her reach is never rolled');
      const n = ranger.asked.length;
      // a fork asks only while its song stands, and names the song; a construct its own number
      await ranger.strike(1, HIT_KINDS.Shaft, 0, 2500, () => ({}), KW_FORK_ID0 + 1, () => 0);
      ranger.V.wf.fk = { i: 7, at: Date.now() + 600_000, m: 50, c: [{ x: 0, z: 200, h: 50 }, { x: 0, z: 204, h: 50 }] };
      await ranger.strike(1, HIT_KINDS.Shaft, 0, 2500, () => ({}), KW_FORK_ID0 + 1, () => 0);
      ranger.V.bodies.push({ id: 9, kind: 'warden', h: 50, m: 50, floor: 'waist', x: 0, z: 30, y: 0, up: 0, upAt: 0, wake: 0 });
      await ranger.strike(1, HIT_KINDS.Shaft, 0, 2500, () => ({}), 9, () => 0);
      const ts = ranger.asked.slice(n).flatMap((a) => a.blows.map((b) => b.t));
      assert.deepEqual(ts, [{ k: 'f', b: 'kt', m: 1, i: 7 }, { k: 'k', b: 'kt', m: 3, i: 9 }]);
    });
  } finally {
    Date.now = realNow;
  }
});

test('the Sky Ketch under BOSS_BLOWS=server: the room\'s count of her blows goes to the game server\'s count of the character, whose death is the crew member\'s; under `page` the room\'s count alone (mutants: the count told)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      for (const mode of ['page', 'server']) {
        const vits = new Map();
        const c = await ship(mode, { vits });
        await c.boss.answer({ f: 't', saves: [{ ci: c.ci, rev: REV(1), save: await SAVE('ranger', 20), firm: null }], blows: [], hurts: [] });
        const max = c.boss.sheets.get(c.ci).sheet.maxHealth;
        vits.set(c.ci, { at: c.now() + 1, hp: 0.3 * max, max, dead: false });
        const p = c.V.players[c.sub];
        const beat = async () => { c.step(250); await c.r.pose(c.me, at(0, 0, 200)); await c.fire(); };
        await beat(); await beat();
        assert.ok(p.bd, 'the room counts its body');
        bodyStruck(p, 0.4, c.now(), c.r.room._bodyLine().body);
        await beat(); await beat();
        const fell = c.me.sent.some((m) => m.t === 'kt' && m.k === 'bd');
        if (mode === 'page') assert.deepEqual([fell, p.bd.dn, vits.get(c.ci).hp], [false, false, 0.3 * max], 'the room\'s count stands at six tenths');
        else assert.deepEqual([fell, p.bd.dn, vits.get(c.ci).dead], [true, true, true], 'dead by the game server\'s count, and the ship\'s');
      }
    });
  } finally {
    Date.now = realNow;
  }
});

test('the Sky Ketch\'s round trip, measured: a ranger loosing at its bow\'s pace over the real Room, the game server in this process', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const c = await ship('server');
      const t0 = performance.now();
      await c.strike(200, HIT_KINDS.Shaft, 0, 1500);
      const ms = (performance.now() - t0) / 200;
      const door = c.r.room._ktDoor;
      const trip = door.trips.ms / Math.max(1, door.trips.n);
      t.diagnostic(`the Ketch in process: ${ms.toFixed(3)} ms a blow through the room, ${trip.toFixed(3)} ms the ask, ${door.trips.most.toFixed(3)} ms the longest`);
      assert.ok(door.trips.n >= 200 && door.trips.none === 0);
      assert.ok(trip < 50, `a blow's ask in milliseconds: ${trip}`);
    });
  } finally {
    Date.now = realNow;
  }
});
