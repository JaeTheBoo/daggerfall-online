// A hand's own blow on the sea serpent through the game server (server/src/serpentBlows.js): the serpent as body `s`,
// its stand-in as its page makes it; and its waters over the real Room with BOSS_BLOWS at `server`, a hand's shafts
// claiming the wire's most, against the same claims under `page`; a ship's volleys named and rolled on her ship of
// the record (game-server/src/bossGuns.js).
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossBody, BOSS_KINDS } from '../../src/net/bossBlowLaw.js';
import { GUNS, SIDES, batteryOf, playerBatteryWeight } from '../../src/systems/naval/navalShips.js';
import { loadOf } from '../../src/systems/naval/navalGunnery.js';
import { SHOT_ORDER, shotGun } from '../../src/systems/naval/shotKinds.js';
import { refitOf } from '../../src/systems/fleet.js';
import { HARM_MOST } from '../../src/systems/naval/seaFight.js';
import { createBossBlows, bossBodyOf, SERPENT_STAND_IN } from '../../game-server/src/bossBlows.js';
import { SERPENT_VOICE_ROWS } from '../../src/systems/serpent/serpentSounds.js';
import { PIXEL_UNITS, cellRoomOfWire, serpentFightId, SERPENT_DMG_WIRE_MAX, validSerpentIn, validSerpentOut } from '../../src/net/wire.js';
import { serpentTimes, serpentSiteKey, SERPENT_BRAIN_V, SERPENT_NATIVE_PER_M } from '../../src/net/serpent/serpentLaw.js';
import { SERPENT_TICK_MS, ZONES } from '../../src/net/serpent/serpentBrain.js';
import { createSerpentLink } from '../../src/net/serpent/serpentLink.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { characterSave } from '../../tools/lib/playStage.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const NO_DATA = ARENA2 && existsSync(ARENA2) ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const KEY = 'k'.repeat(40);
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);
const DAY = 363;
const SX = (205 + 0.5) * PIXEL_UNITS, SZ = (499 - 214 + 0.5) * PIXEL_UNITS;
const spAt = (mx, mz) => ({ x: SX + mx * SERPENT_NATIVE_PER_M, y: 0, z: SZ + mz * SERPENT_NATIVE_PER_M, yaw: 0, pitch: 0 });

test('the serpent as the game server names it, struck on its page\'s stand-in: the Dreugh\'s look, a hide no armour turns, nothing dodges; a hand\'s one blow on the wire carries its kind and its terms, a miss too, a spell unnamed or a swing never; the cell\'s answer says who rolls (mutants: the body; the stand-in; the wire; the word)', () => {
  assert.deepEqual(readBossBody({ k: 's', b: 'serpent' }), { k: 's', b: 'serpent' });
  assert.equal(SERPENT_STAND_IN.mobile, SERPENT_VOICE_ROWS.dreugh, 'the page\'s look');
  const e = bossBodyOf(new Map(), { k: 's', b: 'serpent' });
  assert.deepEqual([e.name, e.armor, e.armorValues, e.skills, e.minMetalToHit], [SERPENT_STAND_IN.name, 100, new Array(7).fill(100), 0, 0]);
  assert.deepEqual(validSerpentIn({ k: 'hit', d: 0, z: 0, r: 1, h: 1 }), { k: 'hit', d: 0, z: 0, r: 1, h: 1 }, 'a shaft\'s miss');
  assert.deepEqual(validSerpentIn({ k: 'hit', d: 9, z: 1, r: 1, h: 2, sp: [3, 77] }), { k: 'hit', d: 9, z: 1, r: 1, h: 2, sp: [3, 77] }, 'a spell named');
  assert.equal(validSerpentIn({ k: 'hit', d: 9, z: 1, r: 1, h: 0, sw: 1 }), null, 'a swing never reaches it');
  assert.equal(validSerpentIn({ k: 'hit', d: 9, z: 1, h: 1 }), null, 'a gun\'s word is no one blow');
  assert.equal(validSerpentIn({ k: 'hit', d: 0, z: 1, r: 1 }), null, 'a gathered word of nothing');
  assert.equal(validSerpentIn({ k: 'hit', d: 9, z: 1, r: 1, h: 1, sp: [3, 77] }), null, 'a shaft named a spell');
  const vol = { gn: [[5, 0, 0, 7, 5]], gp: [1, 0, 0, 0] };
  assert.deepEqual(validSerpentIn({ k: 'hit', d: 9, z: 1, h: BOSS_KINDS.Gun, ...vol }), { k: 'hit', d: 9, z: 1, h: BOSS_KINDS.Gun, ...vol }, 'a volley named');
  assert.equal(validSerpentIn({ k: 'hit', d: 9, z: 1, r: 1, h: 1, ...vol }), null, 'a shaft names no volley');
  assert.equal(validSerpentIn({ k: 'hit', d: 9, z: 1, h: BOSS_KINDS.Gun, gn: vol.gn }), null, 'a volley with no stars');
  assert.equal(validSerpentIn({ k: 'hit', d: 9, z: 1, h: BOSS_KINDS.Gun, gn: [[5, 0, 0, 7, 0]], gp: vol.gp }), null, 'a volley of no balls');
  assert.equal(validSerpentIn({ k: 'hit', d: 9, z: 1, h: BOSS_KINDS.Gun, gn: Array(9).fill(vol.gn[0]), gp: vol.gp }), null, 'past the volleys a word names');
  const st = { k: 'st', d: DAY, b: 'sethrakul', sx: 0, sz: 0, ph: 1, h: 10, m: 10, sh: 0, su: 0, sa: 0, n: 1, op: 0, legs: [{ k: 0, at: 0, x: 0, z: 0, yw: 0, v: 5 }], modes: [{ at: 0, m: 0 }] };
  assert.equal(validSerpentOut({ ...st, bb: 1 }).bb, 1);
  const link = createSerpentLink({ now: () => 0, site: () => ({ day: DAY, sx: 0, sz: 0 }) });
  link.word(validSerpentOut(st));
  assert.equal(link.served(), false);
  link.word(validSerpentOut({ ...st, bb: 1 }));
  link.word(validSerpentOut(st));
  assert.equal(link.served(), true, 'the answer to my `in` holds while its day does');
  link.leave();
  assert.equal(link.served(), false);
});

/** A hand in the sea 150 m off the serpent's heart, its blows a second apart past a full purse. */
async function waters(mode, { ci = CI(2), judge = true, ships = null, hl = -1 } = {}) {
  let clock = serpentTimes(DAY).riseAt + 20_000;
  Date.now = () => clock;
  const r = /** @type {any} */ (fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} }).room(cellRoomOfWire(SX, SZ)));
  const made = await characterSave(ARENA2, { name: 'ranger', kind: 'ranger', level: 10 });
  const save = ships ? JSON.stringify({ ...JSON.parse(made), yardShips: ships }) : made;
  const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(7) });
  const asked = [], rolls = [];
  Object.assign(r.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    ...(judge ? { JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); const out = ask ? await boss.answer(ask) : { ok: false }; for (const [, d] of out.d ?? []) rolls.push(d); return new Response(JSON.stringify(out)); } } } : {}),
  });
  const say = (ws, o) => r.raw(ws, JSON.stringify({ t: 'serpent', ...o }));
  // a ship beside her, whose share is the serpent's health (a hand brings none)
  const ship = r.connect();
  await r.hello(ship, 'peer-0002', spAt(150, 10));
  await say(ship, { k: 'in', d: DAY, bv: SERPENT_BRAIN_V, lv: 20, hl: 4, sx: SX, sz: SZ });
  const a = r.connect();
  await r.hello(a, 'peer-0001', spAt(150, 0), ci ? { ci, rc: 1 } : {});
  await say(a, { k: 'in', d: DAY, bv: SERPENT_BRAIN_V, lv: 10, hl, sx: SX, sz: SZ });
  const answer = a.sent.find((w) => w.t === 'serpent' && w.k === 'st');
  const f = r.room._serpents?.get(serpentFightId(DAY, serpentSiteKey(SX, SZ)));
  assert.ok(f, 'a fight stood');
  const me = f.players['acct-peer-0001'];
  /** `n` words `o`, each `gap` ms after the last, the serpent held cruising about its heart: what landed. */
  const strike = async (n, o, gap = 20_000) => {
    const was = me.dealt;
    for (let i = 0; i < n; i++) {
      for (let t = 0; t < gap; t += SERPENT_TICK_MS) { clock += SERPENT_TICK_MS; if (r.alarm.at != null && clock >= r.alarm.at) await r.fire(); }
      f.legs = [{ k: 1, at: clock - 30_000, x: -60, z: 0, yw: 0, v: 11, r: 60, sd: 1, j: 1 }];
      f.modes = [{ at: clock - 30_000, m: 1 }];
      f.nextAt = Infinity; f.shieldUntil = 0;
      await say(a, { k: 'hit', z: ZONES.body, r: 1, ...o });
    }
    return me.dealt - was;
  };
  return { r, a, f, asked, rolls, strike, answer, move: (x) => r.pose(a, spAt(x, 0)) };
}

test('a hand\'s shafts on the serpent under BOSS_BLOWS=server land what her record rolls, where under `page` the claim filled her purse each time; a miss is rolled; a shaft from beyond a hand\'s reach is never asked; a gathered word, an unnamed spell, a socket with no character or no game server lands nothing, and so does a ship\'s gathered sum; under `log` the page\'s number lands and the roll is asked beside it (mutants: the roll asked; judged first; the answer landed; the word unwired)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    const page = await waters(null);
    assert.equal(page.answer?.bb, undefined, 'under `page` the answer says nothing');
    const claimed = await page.strike(5, { d: SERPENT_DMG_WIRE_MAX, h: 1 });
    const server = await waters('server');
    assert.equal(server.answer?.bb, 1, 'the answer to my `in` says the game server rolls');
    const rolled = await server.strike(5, { d: SERPENT_DMG_WIRE_MAX, h: 1 });
    t.diagnostic(`5 shafts claiming ${SERPENT_DMG_WIRE_MAX}: the page's ${claimed}, the server's ${rolled}`);
    const sum = server.rolls.reduce((s, d) => s + d, 0);
    assert.ok(claimed > 0 && rolled > 0 && rolled < claimed && rolled <= sum + 1e-9, `the record's rolls (${rolled} of ${sum} rolled), not the claim's full purse (${claimed})`);
    assert.deepEqual([server.asked.length, server.asked[0].f, server.asked[0].blows[0].t, server.asked[0].blows[0].r], [5, `serpent:${serpentFightId(DAY, serpentSiteKey(SX, SZ))}`, { k: 's', b: 'serpent' }, 1]);
    const n0 = server.asked.length;
    await server.strike(1, { d: 0, h: 1 });
    assert.equal(server.asked.length, n0 + 1, 'an honest miss is the game server\'s to roll');
    assert.equal(await server.strike(2, { d: 500 }), 0, 'a gathered hand\'s word: nothing');
    assert.equal(await server.strike(2, { d: 500, h: 2 }), 0, 'a spell unnamed: nothing');
    assert.equal(server.asked.length, n0 + 1, 'neither asked');
    await server.move(400);
    assert.deepEqual([await server.strike(1, { d: SERPENT_DMG_WIRE_MAX, h: 1 }), server.asked.length], [0, n0 + 1], 'from beyond a hand\'s reach: never asked');
    const stranger = await waters('server', { ci: null });
    assert.deepEqual([await stranger.strike(2, { d: SERPENT_DMG_WIRE_MAX, h: 1 }), stranger.asked.length], [0, 0], 'no character: nothing');
    const away = await waters('server', { judge: false });
    assert.equal(await away.strike(2, { d: SERPENT_DMG_WIRE_MAX, h: 1 }), 0, 'no game server: nothing');
    const log = await waters('log');
    const logged = await log.strike(1, { d: SERPENT_DMG_WIRE_MAX, h: 1 });
    for (let i = 0; i < 200 && log.asked.length < 1; i++) await new Promise((res) => setTimeout(res, 10));   // the ask beside it is not awaited
    assert.ok(logged > 0 && log.asked.length === 1, 'the page\'s number lands, the roll asked beside it');
    // a ship's guns' gathered word, no volley named: nothing under `server`, never asked
    const gun = await waters('server', { hl: 4 });
    assert.deepEqual([await gun.strike(2, { r: 0, d: 50 }), gun.asked.length], [0, 0], 'a gun\'s sum is no named volley');
  } finally {
    Date.now = realNow;
    Object.assign(console, keep);
  }
});

/** A ship of the record: a Small Ship, her guns a side, her whole crew aboard (seafight_played.test.js's). */
const SHIP = { u: 5, h: 2, v: 1000 };
const STARBOARD = SIDES.indexOf('starboard');

test('a ship\'s guns on the serpent under BOSS_BLOWS=server: each volley named as the sea\'s law names it is rolled on her ship of the record, about the page\'s own number, then clipped by her purse; a ship the record lacks, more balls than her guns, a volley before her reload, a forged star and a gathered sum land nothing more (mutants: the ship; the guns; the reload; the stars; the word)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    const bat = batteryOf(SHIP.h, 'starboard');
    const n = bat.muzzles.length;
    const per = shotGun(bat.gun, GUNS[bat.gun], loadOf(bat.gun, SHOT_ORDER[0])).hull * playerBatteryWeight(SHIP.h, 'starboard') * refitOf(null).guns;
    const named = (v, o = {}) => ({ r: 0, d: SERPENT_DMG_WIRE_MAX, h: BOSS_KINDS.Gun, gn: [[SHIP.u, STARBOARD, 0, v, n]], gp: [1, 0, 0, 0], ...o });
    const w = await waters('server', { hl: 4, ships: [SHIP] });
    const landed = await w.strike(1, named(1));
    assert.equal(w.asked[0]?.blows[0]?.r, BOSS_KINDS.Gun, 'asked as a gun');
    const rolled = w.rolls[0];
    t.diagnostic(`a broadside of ${n}: the server rolled ${rolled} (the page's about ${Math.round(n * per)}), ${landed} landed past her purse`);
    assert.ok(rolled >= 0.85 * n * per - n && rolled <= 1.15 * n * per + n, `about the page's own number: ${rolled} against ${n * per}`);
    assert.ok(landed > 0 && landed <= rolled + 1e-9, 'the roll, clipped by her purse');
    const roll = async (o, gap) => {
      const k = w.rolls.length;
      await w.strike(1, o, gap);
      return w.rolls.slice(k).reduce((s, d) => s + d, 0);
    };
    assert.equal(await roll(named(1, { gn: [[SHIP.u, STARBOARD, 0, 1, 1]] }), 50), 0, 'a ball past her guns in a volley already fired');
    assert.equal(await roll(named(2), 50), 0, 'a new volley before her reload');
    assert.ok((await roll(named(3))) > 0, 'loaded again, she fires again');
    assert.equal(await roll(named(4, { gn: [[99, STARBOARD, 0, 4, n]] })), 0, 'a ship the record does not hold');
    assert.equal(await roll(named(5, { gn: [[SHIP.u, STARBOARD, 0, 5, n + 1]] })), 0, 'more balls than her guns');
    const forged = await roll(named(6, { gp: [90, 0, 0, 0] }));
    assert.ok(forged > 0 && forged <= 1.15 * n * per * HARM_MOST + n, `a forged star held to the sky's most: ${forged}`);
    const n0 = w.asked.length;
    assert.deepEqual([await w.strike(1, { r: 0, d: SERPENT_DMG_WIRE_MAX }), w.asked.length], [0, n0], 'a gathered sum: nothing, never asked');
    // the game server rolls a ship's balls on the serpent alone
    const boss = createBossBlows({ arena2: ARENA2, rolls: seeded(3) });
    const save = JSON.stringify({ ...JSON.parse(await characterSave(ARENA2, { name: 'gunner', kind: 'ranger', level: 10 })), yardShips: [SHIP] });
    await boss.answer({ f: 't', saves: [{ ci: CI(9), rev: REV(9), save, firm: null }], blows: [], hurts: [] });
    const gunAt = async (q, t, v) => (await boss.answer({ f: 't', saves: [], blows: [{ q, s: 'a', ci: CI(9), r: BOSS_KINDS.Gun, t, at: 10_000, gn: [[SHIP.u, STARBOARD, 0, v, n]], gp: [1, 0, 0, 0] }], hurts: [] })).d[0][1];
    assert.deepEqual([await gunAt(1, { k: 'b', b: 'ruhn' }, 1) === 0, (await gunAt(2, { k: 's', b: 'serpent' }, 2)) > 0], [true, true], 'on the serpent, never on another body');
  } finally {
    Date.now = realNow;
    Object.assign(console, keep);
  }
});
