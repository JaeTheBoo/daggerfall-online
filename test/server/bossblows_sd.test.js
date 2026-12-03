// The Shattered Hour's blows through the game server (server/src/sdBlows.js, server/src/bossFights.js): the Brass
// Remnant, its Echoes and the Reset's Hearts as the game server's stand-ins, the page's terms on the realm's wire, and
// the fight over the real Room with BOSS_BLOWS at `server`, honest fighters and cheating ones, against the same fight
// under `page`; the body count told to the game server's, whose death is the Hour's one life.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossBody } from '../../src/net/bossBlowLaw.js';
import { spellKey } from '../../src/net/gsWire.js';
import { validSdIn, validSdOut, SD_BRAIN_V, SD_KEY, SOCIAL_ROOM, worldRoom, PIXEL_UNITS } from '../../src/net/wire.js';
import { createBossBlows, bossBodyOf, SD_STAND_INS } from '../../game-server/src/bossBlows.js';
import { bossCarried } from '../../game-server/src/bossCarry.js';
import { SD_REMNANT_MOBILE, SD_REMNANT_NAMES, createSdRemnant } from '../../src/scenes/superDungeon/sdRemnant.js';
import { createSdFightLink } from '../../src/net/superDungeon/sdFightLink.js';
import { newRemnantFight, joinRemnant, remnantStateOf, SD_OPENING_MS, SD_PHASE_AT, SD_BREAK_MS, SD_BLOWS } from '../../src/net/superDungeon/sdRemnant.js';
import { realmToDungeon, SD_ARENA } from '../../src/net/superDungeon/sdBrain.js';
import { PIXEL_M } from '../../src/net/gate/gateLaw.js';
import { HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { bodyStruck } from '../../src/net/bossBody.js';
import { bossTraitsOf } from '../../src/systems/bossTraits.js';
import { bossServed, setBossServed, namingSpell } from '../../src/scenes/gate/bossBlowTerms.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { playerAttackOptions } from '../../src/combat/playerWeapon.js';
import { rollAsSeat } from '../../game-server/src/seatRolls.js';
import { bossStrike } from '../../src/systems/bossTraits.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { sdTestKey, sdOneParty } from '../net/superDungeon/sdParty.mjs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { SPELL } from '../../tools/lib/playKinds.mjs';

sdOneParty();

const ARENA2 = process.env.ARENA2_PATH;
const HAVE = !!ARENA2 && existsSync(ARENA2);
const NO_DATA = HAVE ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const KEY = 'k'.repeat(40);
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const T0 = 1_800_000_000_000;
const PX = 300, PY = 200;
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
/** A pose `x`, `z` metres from the arena's centre, in the dungeon's frame. */
const inArenaAt = (x, z) => { const [dx, dy, dz] = realmToDungeon(SD_ARENA.x + x, 0, SD_ARENA.z + z); return { x: dx, y: dy, z: dz, yaw: 0, pitch: 0 }; };
const say = (o) => JSON.stringify({ t: 'sd', ...o });

test('the Hour\'s bodies as the game server names them and rolls on: the Remnant with the traits its page gives it, an Echo and a Heart by their number, each the page\'s own stand-in; the realm\'s wire carries a miss and the terms, its welcome `bb`; the page\'s link says who rolls, one fight\'s word never another\'s (mutants: the stand-ins; the welcome)', () => {
  assert.deepEqual([SD_STAND_INS.mobile, SD_STAND_INS.remnant, [...SD_STAND_INS.echoes], SD_STAND_INS.heart], [SD_REMNANT_MOBILE, SD_REMNANT_NAMES.remnant, [...SD_REMNANT_NAMES.echoes], SD_REMNANT_NAMES.heart]);
  assert.deepEqual(readBossBody({ k: 'r', b: 'sd' }), { k: 'r', b: 'sd' });
  assert.deepEqual(readBossBody({ k: 'e', b: 'sd', m: 1 }), { k: 'e', b: 'sd', m: 1 });
  assert.equal(readBossBody({ k: 'h', b: 'sd' }), null, 'a Heart names its number');
  const bodies = new Map();
  const rem = bossBodyOf(bodies, { k: 'r', b: 'sd' }), gold = bossBodyOf(bodies, { k: 'e', b: 'sd', m: 0 }), silver = bossBodyOf(bodies, { k: 'e', b: 'sd', m: 1 }), heart = bossBodyOf(bodies, { k: 'h', b: 'sd', m: 3 });
  assert.deepEqual([rem.name, gold.name, silver.name, heart.name, heart.crystalC, silver.hostI], [SD_REMNANT_NAMES.remnant, ...SD_REMNANT_NAMES.echoes, SD_REMNANT_NAMES.heart, 3, 1]);
  assert.ok(bossTraitsOf(rem).length === 2 && bossTraitsOf(gold).length === 0, 'the Remnant\'s two traits, as its page gives them; none on an Echo');
  assert.equal(bossBodyOf(bodies, { k: 'e', b: 'sd', m: 0 }), gold, 'kept');
  assert.notEqual(bossBodyOf(bodies, { k: 'h', b: 'sd', m: 4 }), heart, 'each Heart its own');
  // the wire: a miss and the terms in; `bb` out on the welcome
  assert.deepEqual(validSdIn({ k: 'hit', q: 1, d: 0, r: 0, sw: 2, oh: 1 }), { k: 'hit', q: 1, d: 0, r: 0, sw: 2, oh: 1 });
  assert.deepEqual(validSdIn({ k: 'ehit', e: 1, q: 1, d: 0, r: 2, sp: [0, 7] }), { k: 'ehit', e: 1, q: 1, d: 0, r: 2, sp: [0, 7] });
  assert.deepEqual(validSdIn({ k: 'xhit', c: 2, q: 1, d: 3, r: 2, rd: 1 }), { k: 'xhit', c: 2, q: 1, d: 3, r: 2, rd: 1 });
  assert.equal(validSdIn({ k: 'hit', q: 1, d: 3, r: 0, sp: [0, 7] }), null, 'a swing names no spell');
  assert.equal(validSdIn({ k: 'hit', q: 1, d: -1, r: 0 }), null);
  const f = newRemnantFight(4, 1, T0);
  joinRemnant(f, 'a', 'A', 30, T0);
  assert.equal(validSdOut({ ...remnantStateOf(f), me: 1, bb: 1 }).bb, 1);
  // the link and the page's word
  const L = createSdFightLink({ now: () => T0 + SD_OPENING_MS });
  L.word(validSdOut({ ...remnantStateOf(f), me: 1, bb: 1 }));
  assert.equal(L.served(), true);
  const set = createSdRemnant({ link: () => L, sendBlow: () => true });
  assert.equal(bossServed(), true, 'the Hour says the game server rolls');
  setBossServed(() => false);
  assert.equal(bossServed(), true, 'the court\'s word is the court\'s');
  const sent = [];
  const set2 = createSdRemnant({ link: () => L, sendBlow: (k, x) => (sent.push({ k, ...x }), true) });
  assert.equal(set2.hit({ d: 0, r: HIT_KINDS.Melee, how: { sw: 3 } }), true, 'a miss goes out where the game server rolls');
  assert.equal(set2.hit({ d: 7, r: HIT_KINDS.Spell }), false, 'a spell unnamed goes out not at all');
  const book = [{ rangeType: 1, element: 0, effects: [{ type: 1, magnitudeBase: 3 }] }];
  assert.equal(namingSpell(book[0], book, () => set2.echoHit({ i: 0, d: 0, r: HIT_KINDS.Spell })), false, 'no Echo stands: nothing');
  assert.deepEqual(sent, [{ k: 'hit', q: sent[0].q, d: 0, r: HIT_KINDS.Melee, sw: 3 }]);
  set.clear();
  assert.equal(bossServed(), true, 'a set taken down after its successor stood leaves the successor\'s word');
  set2.clear();
  assert.equal(bossServed(), false, 'out of the Hour');
  const P = createSdFightLink({ now: () => T0 + SD_OPENING_MS });
  P.word(validSdOut({ ...remnantStateOf(f), me: 1 }));
  const pageSent = [];
  const set3 = createSdRemnant({ link: () => P, sendBlow: (k, x) => (pageSent.push({ k, ...x }), true) });
  assert.deepEqual([set3.hit({ d: 0, r: HIT_KINDS.Melee }), set3.hit({ d: 9, r: HIT_KINDS.Spell })], [false, true], 'under the page\'s numbers: as before');
  assert.deepEqual(pageSent.map((m) => Object.keys(m).sort().join()), ['d,k,q,r']);
  set3.clear();
  setBossServed(null);
});

/**
 * A Hollow's realm with its fight, over the real Room with `mode`, its game server in this process: one fighter of
 * `kind` whose token signs `cl`, standing beside the Remnant, joined. The world's rig is the SD tests' own (sd8b).
 */
async function hour(mode, { kind = 'fighter', level = 10, cl = level, judge = true, vits = null, rolls = seeded(11) } = {}) {
  let clock = T0;
  Date.now = () => clock;   // the caller puts the real clock back
  const vitals = vits ? { read: (s, ci) => bossCarried(vits.get(ci), false), write: (s, ci, c) => bossCarried(vits.get(ci), false, c) } : null;
  const boss = createBossBlows({ arena2: ARENA2, rolls, vitals });
  const save = await characterSave(ARENA2, { name: 'Brakka', kind, level, spells: [SPELL.wizardsFire, SPELL.shock] });
  const ci = CI(77);
  const world = fakeRooms({ now: () => clock, vars: { SD_COLLAPSE: 'on', ...(mode ? { BOSS_BLOWS: mode } : {}) } });
  const hub = world.room(SOCIAL_ROOM);
  const hws = hub.connect();
  await hub.hello(hws, 'peer-h1', null, { name: 'H1', acct: 'acct-h1', asecret: 'secret-of-acct-h1' });
  const fire = async (room) => { if (room.alarm.at != null && Date.now() >= room.alarm.at) await room.fire(); };
  await fire(hub);
  clock = hub.room._sdRec.next;
  for (const [id, sub] of [['peer-r1', 'acct-r1'], ['peer-r2', 'acct-r2']]) { const r = world.room('chat:r17'); const ws = r.connect(); await r.hello(ws, id, null, { kind: 'linked', tokenSub: sub }); }
  await fire(hub);
  const rec = hub.store.get(SD_KEY);
  const cell = world.room(worldRoom(PX, PY));
  const mara = cell.connect();
  const UNITS_PER_M = PIXEL_UNITS / PIXEL_M;
  await cell.hello(mara, 'peer-mara', { x: (PX + 0.5) * PIXEL_UNITS + 10 * UNITS_PER_M, y: 0, z: (500 - PY - 0.5) * PIXEL_UNITS, yaw: 0, pitch: 0 }, { name: 'Mara' });
  await cell.raw(mara, JSON.stringify({ t: 'sd', k: 'found', s: rec.s, px: PX, py: PY }));
  const realm = world.room(sdTestKey(rec.s));
  { const h = await realm.room._sdHallOf(rec.s); h.ok = true; await realm.room.state.storage.put('sdorrery', h); }
  const asked = [];
  Object.assign(realm.room.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    ...(judge ? { JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); return new Response(JSON.stringify(ask ? await boss.answer(ask) : { ok: false })); } } } : {}),
  });
  const me = realm.connect();
  await realm.hello(me, 'peer-ann', inArenaAt(0, 5), { name: 'Ann', charLevel: cl, rc: 1, ci });
  await realm.raw(me, say({ k: 'in', lv: 60, bv: SD_BRAIN_V }));
  const f = realm.room._sdFight;
  assert.ok(f?.players[me.att.sub], 'joined');
  clock = f.op + 1000;
  /** Beat the realm's alarm while it is armed, up to `ms` of the clock. */
  const beat = async (ms) => { const end = clock + ms; while (realm.alarm.at != null && realm.alarm.at <= end) { clock = Math.max(clock, realm.alarm.at); await realm.fire(); } clock = end; };
  return { world, realm, f, me, boss, ci, asked, sub: me.att.sub, beat, tick: (ms) => (clock += ms), now: () => clock };
}

/** `n` blows of kind `r` on frame kind `k`, `gap` ms apart, each saying `d`, the striker posed beside the Remnant
 *  (`at` metres off it): what the fight took. */
async function strike(c, n, r, d, gap, { k = 'hit', extra = () => ({}), at = 2.5 } = {}) {
  const p = c.f.players[c.sub];
  const was = p.dealt ?? 0;
  for (let i = 0; i < n; i++) {
    c.tick(gap);
    await c.realm.pose(c.me, inArenaAt(c.f.rem.x, c.f.rem.z - at));
    await c.realm.raw(c.me, say({ k, q: (10 + i) & 0xffff, d: typeof d === 'function' ? d() : d, r, ...extra() }));
  }
  return (p.dealt ?? 0) - was;
}

test('the Shattered Hour under BOSS_BLOWS=server: the welcome says `bb`; a page that claims the cap every blow lands what its record rolls, where under `page` it lands the purse; a level-1 record lands a level-1\'s; a burst faster than its weapon lands its bank; a blow from out of reach, and one from a socket not in the fight, nothing; no game server, nothing (mutants: the roll asked; the answer landed; the reach)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const page = await hour(null);
      assert.equal(page.me.sent.find((m) => m.t === 'sd' && m.me === 1).bb, undefined, 'the page\'s numbers: no word');
      const capped = await strike(page, 20, HIT_KINDS.Melee, 50_000, 2500);
      const server = await hour('server');
      assert.equal(server.me.sent.find((m) => m.t === 'sd' && m.me === 1).bb, 1);
      const rolled = await strike(server, 20, HIT_KINDS.Melee, 50_000, 2500);
      t.diagnostic(`20 blows claiming 50,000: the page's ${capped}, the server's ${rolled}`);
      assert.ok(rolled > 0 && rolled < capped / 3, `the record's rolls (${rolled}), not the cap the page claimed (${capped})`);
      assert.ok(server.asked.length >= 20 && server.asked[0].saves.length === 1 && server.asked[0].f.startsWith('sd:'), 'asked each blow in the fight\'s name, the record handed with the first');
      assert.ok(server.asked.some((a) => a.blows.some((b) => b.hs > 0 && b.hs < 1)), 'the body\'s share of its health, once struck, rides a blow');
      // a Heart of the Reset names its place and its Reset, so a harm laid in one Reset never ticks in the next
      server.f.rem.atk = { a: SD_BLOWS.reset.id, at: server.now() + 600_000 };
      server.f.cx = { i: 9, m: 100, c: [{ x: server.f.rem.x, z: server.f.rem.z - 2.5, h: 100 }] };
      const h0 = server.asked.length;
      await strike(server, 1, HIT_KINDS.Melee, 0, 2500, { k: 'xhit', extra: () => ({ c: 0 }) });
      assert.deepEqual(server.asked.slice(h0).flatMap((a) => a.blows.map((b) => b.t)), [{ k: 'h', b: 'sd', m: 0, i: 9 }]);
      const lowPage = await hour(null, { level: 1, cl: 1 });
      const lowCapped = await strike(lowPage, 20, HIT_KINDS.Melee, 50_000, 2500);
      const low = await hour('server', { level: 1, cl: 1 });
      const lowGot = await strike(low, 20, HIT_KINDS.Melee, 50_000, 2500);
      assert.ok(lowGot > 0 && lowGot < lowCapped / 3, `a level-1 record's (${lowGot}), not the cap its page claimed (${lowCapped})`);
      const quick = await hour('server');
      const burst = [];
      for (let i = 0; i < 8; i++) burst.push(await strike(quick, 1, HIT_KINDS.Melee, 50_000, 30));
      assert.ok(burst.filter((d) => d > 0).length <= 2, `a burst lands its bank at most: ${burst}`);
      const far = await hour('server');
      assert.equal(await strike(far, 6, HIT_KINDS.Melee, 50_000, 2500, { at: 30 }), 0, 'out of its reach');
      assert.equal(far.asked.reduce((s, a) => s + a.blows.length, 0), 0, 'judged first: a swing the Remnant\'s law refuses is never rolled, so its struck piece lays nothing');
      const stranger = far.realm.connect();
      await far.realm.hello(stranger, 'peer-cy', inArenaAt(0, 5), { name: 'Cy', charLevel: 10, rc: 1, ci: CI(78) });
      const n = far.asked.length;
      await far.realm.raw(stranger, say({ k: 'hit', q: 1, d: 50_000, r: 0 }));
      assert.equal(far.asked.length, n, 'a blow from one the fight does not hold is never asked');
      const down = await hour('server', { judge: false });
      assert.equal(await strike(down, 6, HIT_KINDS.Melee, 50_000, 2500), 0, 'no answer: nothing, never the page\'s number');
    });
  } finally {
    Date.now = realNow;
  }
});

test('the Shattered Hour under BOSS_BLOWS=server, honest fighters: a fighter whose page sends its own rolls lands about what it lands under `page`; a ranger\'s shafts and a mage\'s named spells land their records\'; an Echo of the Dragon Break takes the record\'s roll; a page that claims an Echo standing nowhere lands nothing (mutants: the Echo\'s body; the body standing)', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const page = await hour(null, { rolls: seeded(3) });
      const sheet = await (async () => { const b = createBossBlows({ arena2: ARENA2 }); await b.answer({ f: 't', saves: [{ ci: CI(40), rev: REV(40), save: await characterSave(ARENA2, { name: 'Brakka', kind: 'fighter', level: 10 }), firm: null }], blows: [], hurts: [] }); return b.sheets.get(CI(40)).sheet; })();
      const e = bossBodyOf(new Map(), { k: 'r', b: 'sd' });
      const dice = seeded(5);
      const weapon = equipTableOf(sheet)?.[EQUIP_SLOTS.RightHand] ?? null;
      const own = () => Math.round(bossStrike(e, rollAsSeat(sheet, e, () => calculateAttackDamage(sheet, e, { ...playerAttackOptions(weapon, null, 0, dice), weapon, rolls: dice })), { kind: 'melee', weapon }).damage);
      const pageGot = await strike(page, 80, HIT_KINDS.Melee, () => own(), 2500);
      const server = await hour('server', { rolls: seeded(9) });
      const serverGot = await strike(server, 80, HIT_KINDS.Melee, 0, 2500);
      t.diagnostic(`80 honest swings: the page's ${pageGot}, the server's ${serverGot}`);
      assert.ok(serverGot > 0.6 * pageGot && serverGot < 1.4 * pageGot, `about the page's: ${serverGot} against ${pageGot}`);
      const ranger = await hour('server', { kind: 'ranger' });
      assert.ok((await strike(ranger, 20, HIT_KINDS.Shaft, 0, 2500, { at: 12 })) > 0, 'the ranger\'s shafts');
      const mage = await hour('server', { kind: 'mage' });
      assert.equal(await strike(mage, 4, HIT_KINDS.Spell, 40, 2500, { at: 12 }), 0, 'a spell it does not name lands nothing');
      const book = (await (async () => { const b = createBossBlows({ arena2: ARENA2 }); await b.answer({ f: 't', saves: [{ ci: CI(41), rev: REV(41), save: await characterSave(ARENA2, { name: 'Brakka', kind: 'mage', level: 10, spells: [SPELL.wizardsFire, SPELL.shock] }), firm: null }], blows: [], hurts: [] }); return b.sheets.get(CI(41)).sheet; })()).spells;
      assert.ok((await strike(mage, 20, HIT_KINDS.Spell, 0, 2500, { at: 12, extra: () => ({ sp: [0, spellKey(book[0])] }) })) > 0, 'the mage\'s named spells');
      // the Dragon Break: an Echo stands; a blow on it is the record's roll, one on an Echo not yet risen nothing
      const brk = await hour('server', { rolls: seeded(4) });
      const n0 = brk.asked.length;
      const eaten = await strike(brk, 1, HIT_KINDS.Spell, 0, 2500, { k: 'ehit', at: 12, extra: () => ({ e: 0, sp: [0, spellKey(book[0])] }) });
      assert.deepEqual([eaten, brk.asked.length], [0, n0], 'no Echo stands before the Break: never asked');
      brk.f.hp = SD_PHASE_AT[0] * brk.f.max - 1;
      await brk.beat(500);
      assert.equal(brk.f.phase, 2, 'the Dragon Break');
      brk.tick(SD_BREAK_MS + 1000);
      const E = brk.f.ec[0];
      const h0 = E.h;
      const p = brk.f.players[brk.sub];
      for (let i = 0; i < 12; i++) {
        brk.tick(2500);
        await brk.realm.pose(brk.me, inArenaAt(E.body.x, E.body.z - 2.5));
        await brk.realm.raw(brk.me, say({ k: 'ehit', e: 0, q: 100 + i, d: 50_000, r: HIT_KINDS.Melee }));
      }
      assert.ok(E.h < h0 && h0 - E.h < 2000, `the Echo takes the record's rolls, not the claim: ${h0 - E.h}`);
      assert.ok(p.ed > 0);
    });
  } finally {
    Date.now = realNow;
  }
});

test('the Shattered Hour under BOSS_BLOWS=server: the room\'s count of the Remnant\'s blows goes to the game server\'s count of the character, whose death is the Hour\'s one life, whether or not the page tells its body; under `page` the room\'s count alone (mutants: the count told; the fall the realm\'s)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      for (const mode of ['page', 'server']) {
        const vits = new Map();
        const c = await hour(mode, { vits });
        await c.boss.answer({ f: 't', saves: [{ ci: c.ci, rev: REV(1), save: await characterSave(ARENA2, { name: 'Brakka', kind: 'fighter', level: 10 }), firm: null }], blows: [], hurts: [] });
        const max = c.boss.sheets.get(c.ci).sheet.maxHealth;
        vits.set(c.ci, { at: c.now() + 1, hp: 0.3 * max, max, dead: false });
        const p = c.f.players[c.sub];
        const marked = [];
        const mark = c.realm.room._sdMarkFallenAt.bind(c.realm.room);
        c.realm.room._sdMarkFallenAt = (s, sub, ...rest) => (marked.push(sub), mark(s, sub, ...rest));
        await c.realm.pose(c.me, inArenaAt(0, -12));
        await c.beat(300);
        assert.ok(p.bd, 'the room counts its body');
        const line = c.realm.room._bodyLine().body;
        bodyStruck(p, 0.4, c.now(), line);
        await c.realm.pose(c.me, inArenaAt(0, -12));
        await c.beat(300);
        const fell = c.me.sent.some((m) => m.t === 'sd' && m.k === 'bd');
        if (mode === 'page') assert.deepEqual([fell, p.bd.dn, vits.get(c.ci).hp, marked], [false, false, 0.3 * max, []], 'the room\'s count stands at six tenths');
        else {
          assert.deepEqual([fell, p.bd.dn, vits.get(c.ci).dead], [true, true, true], 'dead by the game server\'s count, and the Hour\'s');
          assert.deepEqual(marked, [c.sub], 'the realm marks its fall, once');
          assert.equal(await strike(c, 3, HIT_KINDS.Melee, 50_000, 2500), 0, 'the dead strike nothing');
        }
      }
    });
  } finally {
    Date.now = realNow;
  }
});

test('the Hour\'s round trip, measured: a fighter striking the Remnant at its weapon\'s pace over the real Room, the game server in this process', { skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const c = await hour('server');
      const t0 = performance.now();
      await strike(c, 200, HIT_KINDS.Melee, 0, 1500);
      const ms = (performance.now() - t0) / 200;
      const door = c.realm.room._bossDoor;
      const trip = door.trips.ms / Math.max(1, door.trips.n);
      t.diagnostic(`the Hour in process: ${ms.toFixed(3)} ms a blow through the room, ${trip.toFixed(3)} ms the ask, ${door.trips.most.toFixed(3)} ms the longest`);
      assert.ok(door.trips.n >= 200 && door.trips.none === 0 && c.f.players[c.sub].dealt > 0);
      assert.ok(trip < 50, `a blow's ask in milliseconds: ${trip}`);
    });
  } finally {
    Date.now = realNow;
  }
});

