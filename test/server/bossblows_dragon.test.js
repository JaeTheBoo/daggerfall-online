// The Dwarven Dragon's blows through the game server (server/src/dragonBlows.js): its stand-in as the game server makes
// it, the page's terms on the dragon's wire, and the fight over the real Room in a real cell with BOSS_BLOWS at
// `server`, honest fighters and cheating ones, against the same fight under `page`; the body count told to the game
// server's, whose death is the fight's.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossBody } from '../../src/net/bossBlowLaw.js';
import { spellKey } from '../../src/net/gsWire.js';
import { validDragonIn, validDragonOut, cellRoomOfWire, PIXEL_UNITS } from '../../src/net/wire.js';
import { dragonTimes, DRAGON_BRAIN_V, DRAGON_NATIVE_PER_M } from '../../src/net/dragon/dragonLaw.js';
import { DRAGON_TICK_MS } from '../../src/net/dragon/dragonBrain.js';
import { createDragonLink } from '../../src/net/dragon/dragonLink.js';
import { RELAY_KEY, dragonOmenFrom, siteOf, aged } from '../dragonOmen.mjs';
import { createBossBlows, bossBodyOf, DRAGON_STAND_IN_NAME, rollBossBlow } from '../../game-server/src/bossBlows.js';
import { bossCarried } from '../../game-server/src/bossCarry.js';
import { DWARVEN_DRAGON_ID } from '../../src/characters/dwarvenDragonId.js';
import { dragonName } from '../../src/systems/dragon/dragonWords.js';
import { bossTraitsOf } from '../../src/systems/bossTraits.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { bodyStruck } from '../../src/net/bossBody.js';
import { bossStandIn } from '../../src/world/gate/gateBoss.js';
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
const OMEN = await dragonOmenFrom(500_000), { w: W } = OMEN;
const TT = dragonTimes(OMEN);
const { px: PX, py: PY } = siteOf(OMEN);
const SX = (PX + 0.5) * PIXEL_UNITS, SZ = (499 - PY + 0.5) * PIXEL_UNITS;
const CELL = cellRoomOfWire(SX, SZ);
/** A pose `mx` metres east and `mz` north of the site. */
const at = (mx, mz, extra = {}) => ({ x: SX + mx * DRAGON_NATIVE_PER_M, y: 0, z: SZ + mz * DRAGON_NATIVE_PER_M, yaw: 0, pitch: 0, ...extra });
const IN = (o = {}) => ({ k: 'in', w: W, bv: DRAGON_BRAIN_V, lv: 20, sx: SX, sz: SZ, ...o });

test('the dragon as the game server rolls on it: the page\'s own stand-in (its mobile, no traits); its wire carries a miss and the terms (mutants: the stand-in; the wire)', async () => {
  const e = bossBodyOf(new Map(), { k: 'd', b: 'dragon' });
  const page = bossStandIn({ mobile: DWARVEN_DRAGON_ID }, dragonName(0));
  assert.deepEqual([e.mobileType, e.name, e.armor, bossTraitsOf(e).length], [page.mobileType, page.name, page.armor, 0]);
  assert.equal(DRAGON_STAND_IN_NAME, dragonName(0));
  assert.deepEqual(readBossBody({ k: 'd', b: 'dragon' }), { k: 'd', b: 'dragon' });
  assert.deepEqual(validDragonIn({ k: 'hit', d: 0, r: 0, sw: 1 }), { k: 'hit', d: 0, r: 0, sw: 1 });
  assert.deepEqual(validDragonIn({ k: 'hit', d: 4, r: 2, rd: 1 }), { k: 'hit', d: 4, r: 2, rd: 1 });
  assert.equal(validDragonIn({ k: 'hit', d: 4, r: 1, sp: [0, 3] }), null, 'a shaft names no spell');
  assert.equal(validDragonIn({ k: 'hit', d: -1, r: 0 }), null);
});

/** A dragon's cell over the real Room with `mode`, its game server in this process: one fighter of `kind` whose token
 *  signs `cl`, standing `mx` metres off its site, in its fight. */
async function sky(mode, { kind = 'ranger', level = 20, cl = level, judge = true, vits = null, rolls = seeded(11), mx = 40 } = {}) {
  let clock = TT.landAt + 60_000;
  Date.now = () => clock;   // the caller puts the real clock back
  const vitals = vits ? { read: (s, ci) => bossCarried(vits.get(ci), false), write: (s, ci, c) => bossCarried(vits.get(ci), false, c) } : null;
  const boss = createBossBlows({ arena2: ARENA2, rolls, vitals });
  const save = await characterSave(ARENA2, { name: 'Brakka', kind, level, spells: [SPELL.wizardsFire, SPELL.shock] });
  const ci = CI(77);
  const world = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const r = aged(world.room(CELL));
  r.env.GATE_SIGNING_KEY = RELAY_KEY.pkcs8;
  const asked = [];
  Object.assign(r.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    ...(judge ? { JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); return new Response(JSON.stringify(ask ? await boss.answer(ask) : { ok: false })); } } } : {}),
  });
  const me = r.connect();
  await r.hello(me, 'peer-0001', at(mx, 0), { charLevel: cl, rc: 1, ci });
  const say = (o) => r.raw(me, JSON.stringify({ t: 'dragon', ...o }));
  await say(IN({ lv: 60 }));
  const f = r.room._dg?.fights?.values().next().value;
  assert.ok(f?.players['acct-peer-0001'], 'joined');
  const tick = async (n = 1) => { for (let i = 0; i < n; i++) { clock += DRAGON_TICK_MS; if (r.alarm.at != null && clock >= r.alarm.at) await r.fire(); } };
  await tick(2);
  f.shieldUntil = 0;
  return { r, f, me, say, boss, ci, asked, sub: 'acct-peer-0001', tick, step: (ms) => (clock += ms), now: () => clock };
}

/** A `kind` record's book at `level`, folded as the game server folds it. */
async function bookOf(kind, level) {
  const b = createBossBlows({ arena2: ARENA2 });
  await b.answer({ f: 't', saves: [{ ci: CI(43), rev: REV(43), save: await characterSave(ARENA2, { name: 'Brakka', kind, level, spells: [SPELL.wizardsFire, SPELL.shock] }), firm: null }], blows: [], hurts: [] });
  return b.sheets.get(CI(43)).sheet.spells;
}

/** `n` blows of kind `r`, `gap` ms apart, each saying `d`: what the dragon took. */
async function strike(c, n, r, d, gap, extra = () => ({})) {
  const p = c.f.players[c.sub];
  const was = p.dealt;
  for (let i = 0; i < n; i++) {
    c.step(gap);
    c.f.shieldUntil = 0;
    await c.say({ k: 'hit', d: typeof d === 'function' ? d() : d, r, ...extra() });
  }
  return p.dealt - was;
}

test('the Dwarven Dragon under BOSS_BLOWS=server: the answer to an `in` says `bb`; a page that claims the cap every shaft lands what its record rolls, where under `page` it lands the purse; a level-1 record lands a level-1\'s; a burst faster than its bow lands its bank; a shaft from past its reach, and one from a socket not in the fight, nothing; no game server, nothing (mutants: the roll asked; the answer landed; the reach)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const page = await sky(null);
      assert.equal(page.me.sent.find((m) => m.t === 'dragon' && m.k === 'st').bb, undefined, 'the page\'s numbers: no word');
      const capped = await strike(page, 20, HIT_KINDS.Shaft, 5000, 2500);
      const server = await sky('server');
      const st = server.me.sent.find((m) => m.t === 'dragon' && m.k === 'st');
      assert.equal(st.bb, 1);
      // the page's link: the answer to my `in` says who rolls, and holds while the watch does
      const L = createDragonLink({ now: () => 1, site: () => ({ w: W, sx: SX, sz: SZ }) });
      const { t: _t, ...word } = st;
      const { bb: _bb, ...plain } = word;
      L.word(validDragonOut(plain));
      assert.equal(L.served(), false);
      L.word(validDragonOut(word));
      L.word(validDragonOut(plain));
      assert.equal(L.served(), true, 'the answer to my `in` holds while the watch does');
      L.leave();
      assert.equal(L.served(), false);
      const rolled = await strike(server, 20, HIT_KINDS.Shaft, 5000, 2500);
      t.diagnostic(`20 shafts claiming 5,000: the page's ${capped}, the server's ${rolled}`);
      assert.ok(rolled > 0 && rolled < capped / 3, `the record's rolls (${rolled}), not the cap the page claimed (${capped})`);
      assert.ok(server.asked.length >= 20 && server.asked[0].f.startsWith('dragon:'), 'asked each blow in the fight\'s name');
      assert.ok(server.asked.some((a) => a.blows.some((b) => b.hs > 0 && b.hs < 1)), 'the dragon\'s share of its health, once struck, rides a shaft');
      // a level-1 mage whose page claims the cap on every named cast: its record's casts
      const lowPage = await sky(null, { kind: 'mage', level: 1, cl: 1 });
      const lowCapped = await strike(lowPage, 20, HIT_KINDS.Spell, 5000, 2500);
      const low = await sky('server', { kind: 'mage', level: 1, cl: 1 });
      const lowBook = await bookOf('mage', 1);
      const lowGot = await strike(low, 20, HIT_KINDS.Spell, 5000, 2500, () => ({ sp: [0, spellKey(lowBook[0])] }));
      assert.ok(lowGot > 0 && lowGot < lowCapped / 3, `a level-1 record's (${lowGot}), not the cap its page claimed (${lowCapped})`);
      const quick = await sky('server');
      const burst = [];
      for (let i = 0; i < 8; i++) burst.push(await strike(quick, 1, HIT_KINDS.Shaft, 5000, 30));
      assert.ok(burst.filter((d) => d > 0).length <= 2, `a burst lands its bank at most: ${burst}`);
      const far = await sky('server', { mx: 40 });
      far.r.room._all().get(far.me).pose = at(900, 0);
      assert.equal(await strike(far, 6, HIT_KINDS.Shaft, 5000, 2500), 0, 'past a shot\'s reach');
      assert.equal(far.asked.reduce((s, a) => s + a.blows.length, 0), 0, 'judged first: a shaft the dragon\'s law refuses is never rolled, so it spends no arrow');
      const stranger = far.r.connect();
      await far.r.hello(stranger, 'peer-0009', at(40, 0), { charLevel: 10, rc: 1, ci: CI(78) });
      const n = far.asked.length;
      await far.r.raw(stranger, JSON.stringify({ t: 'dragon', k: 'hit', d: 5000, r: 1 }));
      assert.equal(far.asked.length, n, 'a blow from one the fight does not hold is never asked');
      const down = await sky('server', { judge: false });
      assert.equal(await strike(down, 6, HIT_KINDS.Shaft, 5000, 2500), 0, 'no answer: nothing, never the page\'s number');
    });
  } finally {
    Date.now = realNow;
  }
});

test('the Dwarven Dragon under BOSS_BLOWS=server, honest fighters: a ranger whose page sends nothing but that its shaft met lands its record\'s rolls, about what the game server rolls on the same record alone; a mage\'s named spells land, an unnamed one nothing; a swing\'s way on the dragon\'s stand-in is the record\'s (mutants: the dragon\'s body)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const ranger = await sky('server', { rolls: seeded(9) });
      const got = await strike(ranger, 40, HIT_KINDS.Shaft, 0, 2500);
      const alone = createBossBlows({ arena2: ARENA2, rolls: seeded(9) });
      await alone.answer({ f: 't', saves: [{ ci: CI(40), rev: REV(40), save: await characterSave(ARENA2, { name: 'Brakka', kind: 'ranger', level: 20, spells: [SPELL.wizardsFire, SPELL.shock] }), firm: null }], blows: [], hurts: [] });
      let own = 0;
      for (let i = 0; i < 40; i++) own += (await alone.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci: CI(40), r: HIT_KINDS.Shaft, t: { k: 'd', b: 'dragon' }, at: 1_000_000 + i * 2500 }], hurts: [] })).d[0][1];
      t.diagnostic(`40 honest shafts: through the room ${got}, the game server alone ${own}`);
      assert.ok(got > 0.5 * own && got < 1.5 * own, `about the record's: ${got} against ${own}`);
      const mage = await sky('server', { kind: 'mage' });
      const book = mage.boss.sheets.get(mage.ci)?.sheet?.spells;
      assert.equal(await strike(mage, 4, HIT_KINDS.Spell, 40, 2500), 0, 'a spell it does not name lands nothing');
      const sheetBook = book ?? (await (async () => { const b = createBossBlows({ arena2: ARENA2 }); await b.answer({ f: 't', saves: [{ ci: CI(41), rev: REV(41), save: await characterSave(ARENA2, { name: 'Brakka', kind: 'mage', level: 20, spells: [SPELL.wizardsFire, SPELL.shock] }), firm: null }], blows: [], hurts: [] }); return b.sheets.get(CI(41)).sheet.spells; })());
      assert.ok((await strike(mage, 20, HIT_KINDS.Spell, 0, 2500, () => ({ sp: [0, spellKey(sheetBook[0])] }))) > 0, 'the mage\'s named spells');
      // a swing on the dragon's stand-in, as the game server rolls it: on the record's weapon, its way weighed
      const fighter = await sky('server', { kind: 'fighter' });
      const sheet = fighter.boss.sheets.get(fighter.ci)?.sheet ?? (await (async () => { const b = createBossBlows({ arena2: ARENA2 }); await b.answer({ f: 't', saves: [{ ci: CI(42), rev: REV(42), save: await characterSave(ARENA2, { name: 'Brakka', kind: 'fighter', level: 20 }), firm: null }], blows: [], hurts: [] }); return b.sheets.get(CI(42)).sheet; })());
      const e = bossBodyOf(new Map(), { k: 'd', b: 'dragon' });
      let sum = 0;
      const clocks = {};
      for (let i = 0; i < 60; i++) sum += rollBossBlow(sheet, e, { r: HIT_KINDS.Melee, t: { k: 'd', b: 'dragon' }, at: 5_000_000 + i * 3000 }, clocks, seeded(i + 1)).d;
      assert.ok(sum > 0, `a swing lands on the dragon's stand-in: ${sum}`);
    });
  } finally {
    Date.now = realNow;
  }
});

test('the Dwarven Dragon under BOSS_BLOWS=server: the room\'s count of its blows goes to the game server\'s count of the character, whose death is the fight\'s, whether or not the page tells its body; under `page` the room\'s count alone (mutants: the count told)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      for (const mode of ['page', 'server']) {
        const vits = new Map();
        const c = await sky(mode, { vits });
        await c.boss.answer({ f: 't', saves: [{ ci: c.ci, rev: REV(1), save: await characterSave(ARENA2, { name: 'Brakka', kind: 'ranger', level: 20, spells: [SPELL.wizardsFire, SPELL.shock] }), firm: null }], blows: [], hurts: [] });
        const max = c.boss.sheets.get(c.ci).sheet.maxHealth;
        vits.set(c.ci, { at: c.now() + 1, hp: 0.3 * max, max, dead: false });
        const p = c.f.players[c.sub];
        await c.tick(2);
        assert.ok(p.bd, 'the room counts its body');
        bodyStruck(p, 0.4, c.now(), c.r.room._bodyLine().body);
        await c.tick(2);
        const fell = c.me.sent.some((m) => m.t === 'dragon' && m.k === 'bd');
        if (mode === 'page') assert.deepEqual([fell, p.bd.dn, vits.get(c.ci).hp], [false, false, 0.3 * max], 'the room\'s count stands at six tenths');
        else {
          assert.deepEqual([fell, p.bd.dn, vits.get(c.ci).dead], [true, true, true], 'dead by the game server\'s count, and the fight\'s');
          assert.equal(await strike(c, 3, HIT_KINDS.Shaft, 5000, 2500), 0, 'the dead strike nothing');
        }
      }
    });
  } finally {
    Date.now = realNow;
  }
});

test('the dragon\'s round trip, measured: a ranger loosing at its bow\'s pace over the real Room, the game server in this process', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const c = await sky('server');
      const t0 = performance.now();
      await strike(c, 200, HIT_KINDS.Shaft, 0, 1500);
      const ms = (performance.now() - t0) / 200;
      const door = c.r.room._dragonDoors.values().next().value;
      const trip = door.trips.ms / Math.max(1, door.trips.n);
      t.diagnostic(`the dragon in process: ${ms.toFixed(3)} ms a blow through the room, ${trip.toFixed(3)} ms the ask, ${door.trips.most.toFixed(3)} ms the longest`);
      assert.ok(door.trips.n >= 200 && door.trips.none === 0);
      assert.ok(trip < 50, `a blow's ask in milliseconds: ${trip}`);
    });
  } finally {
    Date.now = realNow;
  }
});
