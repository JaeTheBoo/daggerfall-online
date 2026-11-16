// A hand's own blow on the sea serpent through the game server (server/src/serpentBlows.js): the serpent as body `s`,
// its stand-in as its page makes it; and its waters over the real Room with BOSS_BLOWS at `server`, a hand's shafts
// claiming the wire's most, against the same claims under `page`; a ship's guns stay the page's.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossBody } from '../../src/net/bossBlowLaw.js';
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
async function waters(mode, { ci = CI(2), judge = true } = {}) {
  let clock = serpentTimes(DAY).riseAt + 20_000;
  Date.now = () => clock;
  const r = /** @type {any} */ (fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} }).room(cellRoomOfWire(SX, SZ)));
  const save = await characterSave(ARENA2, { name: 'ranger', kind: 'ranger', level: 10 });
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
  await say(a, { k: 'in', d: DAY, bv: SERPENT_BRAIN_V, lv: 10, hl: -1, sx: SX, sz: SZ });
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

test('a hand\'s shafts on the serpent under BOSS_BLOWS=server land what her record rolls, where under `page` the claim filled her purse each time; a miss is rolled; a shaft from beyond a hand\'s reach is never asked; a gathered word, an unnamed spell, a socket with no character or no game server lands nothing; a ship\'s guns stay the page\'s; under `log` the page\'s number lands and the roll is asked beside it (mutants: the roll asked; judged first; the answer landed; the word unwired)', { skip: NO_DATA }, async (t) => {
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
    // a ship's guns: the page's number under `server`, never asked
    const gun = await waters('server');
    await gun.r.raw(gun.a, JSON.stringify({ t: 'serpent', k: 'hit', d: 50, z: ZONES.body }));
    assert.equal(gun.asked.length, 0, 'a gun is never asked');
  } finally {
    Date.now = realNow;
    Object.assign(console, keep);
  }
});
