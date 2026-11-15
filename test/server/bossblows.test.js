// The bridge between a big boss's room and the game server (src/net/bossBlowLaw.js, server/src/bossDoor.js,
// server/src/gateBlows.js, game-server/src/bossBlows.js): the law of its asks, the game server's rolls on a character's
// own record and its count of the character's health, the judge's door, and Dagon's Breach over the real Room with the
// setting at `server`, honest fighters and cheating ones, against the same fight with the setting at `page`.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossAnswer, readBossSpell, bossBlowsModeOf, BOSS_KINDS, BOSS_PATH } from '../../src/net/bossBlowLaw.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { GS_REC_REV_RE } from '../../src/net/realm/charHome.js';
import { GS_BOOK_MAX, spellKey } from '../../src/net/gsWire.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { validGateIn, GATE_BRAIN_V } from '../../src/net/wire.js';
import { RELAY_CFG_VARS } from '../../src/net/relayCfg.js';
import { createBossBlows, bossBodyOf } from '../../game-server/src/bossBlows.js';
import { bossCarried } from '../../game-server/src/bossCarry.js';
import { createActJudge } from '../../game-server/src/actJudge.js';
import { createBossDoor } from '../../server/src/bossDoor.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { playerAttackOptions } from '../../src/combat/playerWeapon.js';
import { rollAsSeat } from '../../game-server/src/seatRolls.js';
import { bossStrike } from '../../src/systems/bossTraits.js';
import { equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { gateTimes, gateRoomKey } from '../../src/net/gate/gateLaw.js';
import { COURT_CENTRE, HIT_KINDS } from '../../src/net/gate/gateBrain.js';
import { bodyStruck } from '../../src/net/bossBody.js';
import { blowTerms, bossServed, namingSpell, setBossServed } from '../../src/scenes/gate/bossBlowTerms.js';
import { fakeRooms } from '../fakeRoom.mjs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { SPELL } from '../../tools/lib/playKinds.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const HAVE = !!ARENA2 && existsSync(ARENA2);
const NO_DATA = HAVE ? false : 'ARENA2_PATH is not set: the records fold on the game\'s files';
const KEY = 'k'.repeat(40);
const REV = (n) => n.toString(16).padStart(32, '0');
const CI = (n) => `r${n.toString(16).padStart(20, '0')}`;
const WARDEN = { k: 'b', b: 'ruhn' };
const quiet = async (fn) => {
  const keep = { info: console.info, warn: console.warn, log: console.log };
  console.info = console.warn = console.log = () => {};
  try {
    return await fn();
  } finally {
    Object.assign(console, keep);
  }
};
/** A seeded die, so two runs roll alike. */
const seeded = (seed) => () => ((seed = (Math.imul(seed, 1103515245) + 12345) >>> 0) / 4294967296);

test('the law: the shapes the game server shares with identityToken.js, charHome.js and gsWire.js; an ask and an answer read whole or not at all; the setting `page` unless it names another', () => {
  assert.equal(String(/^r[0-9a-f]{20}$/), String(REALM_CHARACTER_RE));
  assert.equal(String(/^[a-f0-9]{32}$/), String(GS_REC_REV_RE));
  assert.equal(GS_BOOK_MAX, 1024);
  assert.equal(RELAY_CFG_VARS.bossBlows, 'BOSS_BLOWS');
  assert.deepEqual(['page', 'log', 'server', 'on', undefined].map(bossBlowsModeOf), ['page', 'log', 'server', 'page', 'page']);
  const blow = { q: 1, s: 'acct-a', ci: CI(1), r: BOSS_KINDS.Melee, t: WARDEN, at: 5 };
  assert.deepEqual(readBossAsk({ f: 'gate:1.0', blows: [blow] })?.blows, [blow]);
  assert.equal(readBossAsk({ f: 'g', blows: [{ ...blow, r: BOSS_KINDS.Spell }] }), null, 'a spell names itself');
  assert.equal(readBossAsk({ f: 'g', blows: [{ ...blow, sp: [0, 1] }] }), null, 'a swing names no spell');
  assert.ok(readBossAsk({ f: 'g', blows: [{ ...blow, r: BOSS_KINDS.Spell, sp: [3, 99] }] }));
  assert.equal(readBossAsk({ f: 'g', blows: [{ ...blow, t: { k: 'a', b: 'ruhn' } }] }), null, 'one of his host names its kind and aspect');
  assert.equal(readBossAsk({ f: 'g', blows: [blow, { ...blow, ci: 'nope' }] }), null, 'one bad blow refuses the ask');
  assert.equal(readBossAsk({ f: 'g', hurts: [{ s: 'a', ci: CI(1), h: 1.5 }] }), null, 'a hurt is a share');
  assert.equal(readBossAsk({ f: 'g', saves: [{ ci: CI(1), rev: 'x', save: '{}' }] }), null);
  assert.equal(readBossSpell([GS_BOOK_MAX, 1]), null);
  const a = readBossAnswer({ ok: true, d: [[1, 12]], need: [CI(2)], v: [[CI(1), 40, 100, 0]] });
  assert.deepEqual([a.d.get(1), [...a.need], a.v], [12, [CI(2)], [{ ci: CI(1), hp: 40, max: 100, dead: false }]]);
  assert.equal(readBossAnswer({ ok: true, d: [[1, -1]] }), null);
  assert.equal(readBossAnswer({ ok: false }), null);
  // the gate's wire carries a miss and a spell's name
  assert.deepEqual(validGateIn({ k: 'hit', q: 1, d: 0, r: 0 }), { k: 'hit', q: 1, d: 0, r: 0 });
  assert.deepEqual(validGateIn({ k: 'hit', q: 1, d: 3, r: 2, sp: [0, 7] }), { k: 'hit', q: 1, d: 3, r: 2, sp: [0, 7] });
  assert.equal(validGateIn({ k: 'hit', q: 1, d: 3, r: 0, sp: [0, 7] }), null);
  assert.equal(validGateIn({ k: 'hit', q: 1, d: -1, r: 0 }), null);
});

test('the page, where the game server rolls its blows: a miss goes out as nothing, a spell named by its place and key in the book, one it cannot name not at all; under its own numbers a blow under one point is none (mutants: the miss; the name)', () => {
  const book = [{ rangeType: 1, element: 0, effects: [{ type: 1, magnitudeBase: 3 }] }, { rangeType: 2, element: 1, effects: [{ type: 1, magnitudeBase: 9 }] }];
  setBossServed(() => false);
  assert.deepEqual([blowTerms(HIT_KINDS.Melee, 0), blowTerms(HIT_KINDS.Melee, 4), blowTerms(HIT_KINDS.Spell, 4)], [null, {}, {}]);
  setBossServed(() => true);
  assert.equal(bossServed(), true);
  assert.deepEqual([blowTerms(HIT_KINDS.Melee, 0), blowTerms(HIT_KINDS.Shaft, 0)], [{}, {}], 'a miss goes out');
  assert.equal(blowTerms(HIT_KINDS.Spell, 9), null, 'a spell it cannot name');
  assert.deepEqual(namingSpell(book[1], book, () => blowTerms(HIT_KINDS.Spell, 0)), { sp: [1, spellKey(book[1])] });
  assert.deepEqual(namingSpell({ ...book[1] }, book, () => blowTerms(HIT_KINDS.Spell, 0)), { sp: [1, spellKey(book[1])] }, 'a copy found by its key');
  assert.equal(namingSpell({ rangeType: 3, effects: [] }, book, () => blowTerms(HIT_KINDS.Spell, 5)), null, 'an item\'s spell is in no book');
  assert.equal(blowTerms(HIT_KINDS.Spell, 5), null, 'named only inside its claim');
  setBossServed(null);
});

/** A character's save and its fold in a fresh bridge. */
async function folded(kind, level, { n = 1, spells = [SPELL.wizardsFire, SPELL.shock], vitals = null, rolls = seeded(7) } = {}) {
  const boss = createBossBlows({ arena2: ARENA2, rolls, vitals });
  const save = await characterSave(ARENA2, { name: `${kind}${level}`, kind, level, spells });
  const ci = CI(n);
  const a = await boss.answer({ f: 't', saves: [{ ci, rev: REV(n), save, firm: null }], blows: [], hurts: [] });
  assert.deepEqual(a.need, []);
  return { boss, ci, save, sheet: boss.sheets.get(ci).sheet };
}

test('the game server rolls a blow on the record: a fighter, a ranger and a mage each land their own; the level is the record\'s; a swing, a shaft and a cast faster than the record allows roll nothing; a spell the book lacks nothing; a character with no fold is asked for (mutants: the swing pace; the shot pace; the cast pace; the book)', { skip: NO_DATA }, async () => {
  const mean = async (kind, level, r, n = 1) => {
    const { boss, ci, sheet } = await folded(kind, level, { n });
    const sp = r === BOSS_KINDS.Spell ? { sp: [0, spellKey(sheet.spells[0])] } : {};
    let sum = 0;
    for (let i = 0; i < 120; i++) sum += (await boss.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci, r, t: WARDEN, at: 10_000 + i * 3000, ...sp }], hurts: [] })).d[0][1];
    return sum / 120;
  };
  const fighter = await mean('fighter', 10, BOSS_KINDS.Melee), ranger = await mean('ranger', 10, BOSS_KINDS.Shaft), mage = await mean('mage', 10, BOSS_KINDS.Spell);
  for (const [name, m] of [['fighter', fighter], ['ranger', ranger], ['mage', mage]]) assert.ok(m > 1 && m < 120, `${name} lands its record's: ${m}`);
  assert.ok((await mean('mage', 1, BOSS_KINDS.Spell, 2)) < mage, 'a level-1 record lands a level-1 mage\'s, whatever its page says');
  // the pace: the bank, then nothing until the floor
  const { boss, ci, sheet } = await folded('fighter', 10, { n: 3 });
  const swing = (q, at, r = BOSS_KINDS.Melee, extra = {}) => boss.answer({ f: 't', saves: [], blows: [{ q, s: 'a', ci, r, t: WARDEN, at, ...extra }], hurts: [] });
  const quick = [];
  for (let i = 0; i < 6; i++) quick.push((await swing(i, 50_000 + i * 20)).d[0][1]);
  const got = [];
  for (let i = 0; i < 40; i++) got.push((await swing(100 + i, 50_000 + i * 20)).d[0][1]);
  assert.equal(got.filter((d) => d > 0).length <= 2, true, `no more than the bank lands in a burst: ${got}`);
  void quick;
  const { boss: rb, ci: rci } = await folded('ranger', 10, { n: 4 });
  const shots = [];
  for (let i = 0; i < 30; i++) shots.push((await rb.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci: rci, r: BOSS_KINDS.Shaft, t: WARDEN, at: 9000 + i * 10 }], hurts: [] })).d[0][1]);
  assert.ok(shots.filter((d) => d > 0).length <= 2, `shafts past the bow's pace roll nothing: ${shots}`);
  const { boss: mb, ci: mci, sheet: ms } = await folded('mage', 10, { n: 5 });
  const casts = [];
  for (let i = 0; i < 30; i++) casts.push((await mb.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci: mci, r: BOSS_KINDS.Spell, t: WARDEN, at: 9000 + i * 10, sp: [0, spellKey(ms.spells[0])] }], hurts: [] })).d[0][1]);
  assert.ok(casts.filter((d) => d > 0).length <= 2, `casts past casting's pace roll nothing: ${casts}`);
  const spaced = async (q0, key) => {
    const out = [];
    for (let i = 0; i < 10; i++) out.push((await mb.answer({ f: 't', saves: [], blows: [{ q: q0 + i, s: 'a', ci: mci, r: BOSS_KINDS.Spell, t: WARDEN, at: 900_000 + q0 * 1000 + i * 5000, sp: [0, key] }], hurts: [] })).d[0][1]);
    return out;
  };
  const unheld = await spaced(500, 12345), held = await spaced(600, spellKey(ms.spells[0]));
  assert.deepEqual(unheld, Array(10).fill(0), 'a spell its book does not hold, cast at casting\'s pace');
  assert.ok(held.some((d) => d > 0), `the same casts naming its own spell land: ${held}`);
  const none = await boss.answer({ f: 't', saves: [], blows: [{ q: 1, s: 'a', ci: CI(99), r: 0, t: WARDEN, at: 1 }], hurts: [] });
  assert.deepEqual([none.d, none.need], [[], [CI(99)]], 'no fold: asked for, nothing rolled');
  void sheet;
});

test('the game server counts the boss\'s blows on the character: off its carries\' count, written back; its death is one death, and the dead strike nothing; a mend and a new life (mutants: the hurt; the death; the dead\'s blow)', { skip: NO_DATA }, async () => {
  const vits = new Map();
  const vitals = { read: (s, ci) => bossCarried(vits.get(ci), false), write: (s, ci, c) => bossCarried(vits.get(ci), false, c) };
  const { boss, ci, sheet } = await folded('fighter', 10, { n: 6, vitals });
  const max = sheet.maxHealth;
  vits.set(ci, { at: Date.now() + 5, hp: max * 0.5, max, dead: false });
  const hurt = (h) => boss.answer({ f: 't', saves: [], blows: [], hurts: [{ s: 'a', ci, ...h }] });
  let a = await hurt({ h: 0.2 });
  assert.ok(Math.abs(a.v[0][1] - max * 0.3) < 0.01, 'half, less a fifth');
  assert.ok(Math.abs(vits.get(ci).hp - max * 0.3) < 0.01, 'written to the carries its next room goes on from');
  a = await hurt({ h: 0.1, m: 1 });
  assert.ok(Math.abs(a.v[0][1] - max * 0.4) < 0.01, 'a mend back');
  a = await hurt({ h: 0.5 });
  assert.deepEqual([a.v[0][1], a.v[0][3], vits.get(ci).dead], [0, 1, true], 'dead by its own count, whatever the room\'s');
  const died = vits.get(ci).died;
  a = await hurt({ h: 0.5 });
  assert.equal(vits.get(ci).died, died, 'one death');
  const dead = await boss.answer({ f: 't', saves: [], blows: [{ q: 1, s: 'a', ci, r: 0, t: WARDEN, at: 7_000_000 }], hurts: [] });
  assert.equal(dead.d[0][1], 0, 'the dead strike nothing');
  a = await hurt({ l: 1 });
  assert.deepEqual([a.v[0][1], a.v[0][3]], [max, 0], 'a new life in the fight, whole');
});

test('the judge\'s door hears a boss room\'s ask behind its key alone, and refuses one that does not read', async () => {
  const asks = [];
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, log: () => {}, onBoss: async (ask) => (asks.push(ask), { ok: true, d: [[1, 9]], need: [], v: [] }) });
  try {
    const post = (body, key = KEY) => fetch(`http://127.0.0.1:${judge.port}${BOSS_PATH}`, { method: 'POST', headers: { [JUDGE_KEY_HEADER]: key }, body: JSON.stringify(body) });
    const ok = await post({ f: 'g', blows: [{ q: 1, s: 'a', ci: CI(1), r: 0, t: WARDEN, at: 1 }] });
    assert.deepEqual([ok.status, await ok.json()], [200, { ok: true, d: [[1, 9]], need: [], v: [] }]);
    assert.equal((await post({ f: 'g' }, 'x'.repeat(40))).status, 404, 'a wrong key is answered as a stranger is');
    assert.equal((await post({ f: 'g', blows: [{ q: -1 }] })).status, 400);
    assert.equal(asks.length, 1);
  } finally {
    await judge.close();
  }
});

test('the door: one ask in flight, the rest in the next; a record handed once a revision; no answer lands nothing', async () => {
  const posts = [];
  let hold = null;
  const post = async (env, body) => {
    const m = JSON.parse(body);
    posts.push(m);
    if (hold) await hold;
    return readBossAnswer({ ok: true, d: m.blows.map((b) => [b.q, 5]), need: [], v: [] });
  };
  const homes = [];
  const home = async (env, ci, ask) => (homes.push(ask), { held: true, seq: 1, rev: REV(1), ...(ask.rev === REV(1) ? {} : { save: '{"x":1}' }) });
  const door = createBossDoor({ env: {}, f: 'gate:1.0', post, home, log: () => {} });
  let open;
  hold = new Promise((r) => (open = r));
  const b = (n) => ({ s: 'a', ci: CI(n), r: 0, t: WARDEN, at: 1 });
  const first = door.blow(b(1));
  await new Promise((r) => setImmediate(r));
  const rest = [door.blow(b(1)), door.blow(b(2)), door.blow(b(1))];
  open();
  hold = null;
  assert.deepEqual(await Promise.all([first, ...rest]), [5, 5, 5, 5]);
  assert.deepEqual(posts.map((p) => p.blows.length), [1, 3], 'three that came meanwhile in one');
  assert.deepEqual(posts.map((p) => p.saves.map((s) => s.ci)), [[CI(1)], [CI(2)]], 'each record once');
  assert.equal(homes.length, 2);
  const down = createBossDoor({ env: {}, f: 'g', post: async () => null, home, log: () => {} });
  assert.equal(await down.blow(b(1)), 0, 'no answer: nothing');
});

const DAY = 200;
/**
 * A court of Dagon's Breach over the real Room with `mode`, its game server in this process (createBossBlows behind a
 * fake JUDGE binding, the character's home a fake that hands its save): one fighter of `kind` whose token signs `cl`.
 */
async function court(mode, { kind = 'fighter', level = 10, cl = level, judge = true, url = null, vits = null, rolls = seeded(11) } = {}) {
  const TT = gateTimes(DAY);
  let clock = TT.openAt + 1000;
  Date.now = () => clock;   // the caller puts the real clock back
  const vitals = vits ? { read: (s, ci) => bossCarried(vits.get(ci), false), write: (s, ci, c) => bossCarried(vits.get(ci), false, c) } : null;
  const boss = createBossBlows({ arena2: ARENA2, rolls, vitals });
  const save = await characterSave(ARENA2, { name: 'Brakka', kind, level, spells: [SPELL.wizardsFire, SPELL.shock] });
  const ci = CI(77);
  const W = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const F = W.room(gateRoomKey(DAY));
  const asked = [];
  Object.assign(F.room.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    ...(url ? { GS_JUDGE_URL: url } : {}),
    ...(judge && !url ? { JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); return new Response(JSON.stringify(ask ? await boss.answer(ask) : { ok: false })); } } } : {}),
  });
  const pose = (x, z) => ({ x: COURT_CENTRE[0] + x, y: 0, z: COURT_CENTRE[2] + z, yaw: 0, pitch: 0 });
  const me = F.connect();
  await F.hello(me, 'peer-0001', pose(0, 3), { charLevel: cl, rc: 1, ci });
  const say = (o) => F.raw(me, JSON.stringify({ t: 'gate', ...o }));
  await say({ k: 'in', lv: 60, bv: GATE_BRAIN_V });
  const f = F.room._fight;
  f.pos = [0, 0];
  f.yaw = 0;
  f.shieldUntil = 0;
  return { F, f, me, say, boss, ci, asked, sub: me.att.sub, pose, tick: (ms) => (clock += ms), now: () => clock };
}

/** `n` blows of kind `r`, `gap` ms apart, each saying `d`: what the Warden took. */
async function strike(c, n, r, d, gap, extra = () => ({})) {
  const p = c.f.players[c.sub];
  const was = p.dealt;
  for (let i = 0; i < n; i++) {
    c.tick(gap);
    c.f.shieldUntil = 0;
    await c.say({ k: 'hit', q: 10 + i, d: typeof d === 'function' ? d() : d, r, ...extra() });
  }
  return p.dealt - was;
}

test('Dagon\'s Breach under BOSS_BLOWS=server: the welcome says `bb`; a page that claims the cap every blow lands what its record rolls, where under `page` it lands the cap; a level-1 record lands a level-1\'s; a burst faster than its weapon lands its bank; a blow from out of reach, and one from a socket not in the fight, nothing; no game server, nothing (mutants: the roll asked; the answer landed; the reach)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const page = await court(null);
      Date.now = page.now;
      const welcome = page.me.sent.find((m) => m.t === 'gate' && m.me === 1);
      assert.equal(welcome.bb, undefined, 'the page\'s numbers: no word');
      const capped = await strike(page, 20, HIT_KINDS.Melee, 50_000, 2500);
      const server = await court('server');
      Date.now = server.now;
      assert.equal(server.me.sent.find((m) => m.t === 'gate' && m.me === 1).bb, 1);
      const rolled = await strike(server, 20, HIT_KINDS.Melee, 50_000, 2500);
      assert.ok(rolled > 0 && rolled < capped / 3, `the record's rolls (${rolled}), not the cap the page claimed (${capped})`);
      assert.ok(server.asked.length >= 20 && server.asked[0].saves.length === 1, 'asked each blow, the record handed with the first');
      // a level-1 character whose page says 60 and claims a level-60 blow each time: its record's rolls, where under
      // `page` the cap of its token's level
      const lowPage = await court(null, { level: 1, cl: 1 });
      const lowCapped = await strike(lowPage, 20, HIT_KINDS.Melee, 50_000, 2500);
      const low = await court('server', { level: 1, cl: 1 });
      const lowGot = await strike(low, 20, HIT_KINDS.Melee, 50_000, 2500);
      assert.ok(lowGot > 0 && lowGot < lowCapped / 3, `a level-1 record's (${lowGot}), not the cap its page claimed (${lowCapped})`);
      // faster than its weapon: the bank, then nothing until its floor
      const quick = await court('server');
      Date.now = quick.now;
      const burst = [];
      for (let i = 0; i < 8; i++) burst.push(await strike(quick, 1, HIT_KINDS.Melee, 50_000, 30));
      assert.ok(burst.filter((d) => d > 0).length <= 2, `a burst lands its bank at most: ${burst}`);
      // out of reach
      const far = await court('server');
      Date.now = far.now;
      far.F.room._all().get(far.me).pose = far.pose(0, 40);
      assert.equal(await strike(far, 6, HIT_KINDS.Melee, 50_000, 2500), 0, 'out of his reach');
      // a socket in the room that never joined the fight
      const stranger = far.F.connect();
      await far.F.hello(stranger, 'peer-0009', far.pose(0, 3), { charLevel: 10, rc: 1, ci: CI(78) });
      const n = far.asked.length;
      await far.F.raw(stranger, JSON.stringify({ t: 'gate', k: 'hit', q: 1, d: 50_000, r: 0 }));
      assert.equal(far.asked.length, n, 'a blow from one the fight does not hold is never asked');
      // no game server
      const down = await court('server', { judge: false });
      Date.now = down.now;
      assert.equal(await strike(down, 6, HIT_KINDS.Melee, 50_000, 2500), 0, 'no answer: nothing, never the page\'s number');
    });
  } finally {
    Date.now = realNow;
  }
});

test('Dagon\'s Breach under BOSS_BLOWS=server, honest fighters: a fighter whose page sends its own rolls, misses as nothing, lands about what the same page lands under `page`; a ranger\'s shafts and a mage\'s named spells land their records\' (mutants: the shaft; the spell\'s name)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const page = await court(null, { rolls: seeded(3) });
      Date.now = page.now;
      // the honest page's own roll: the same formula on the same record, against the stand-in it rolls on
      const { sheet } = await folded('fighter', 10, { n: 40 });
      const e = bossBodyOf(new Map(), WARDEN);
      const dice = seeded(5);
      const weapon = equipTableOf(sheet)?.[EQUIP_SLOTS.RightHand] ?? null;
      const own = () => Math.round(bossStrike(e, rollAsSeat(sheet, e, () => calculateAttackDamage(sheet, e, { ...playerAttackOptions(weapon, null, 0, dice), weapon, rolls: dice })), { kind: 'melee', weapon }).damage);
      const pageGot = await strike(page, 80, HIT_KINDS.Melee, () => own(), 2500);
      const server = await court('server', { rolls: seeded(9) });
      Date.now = server.now;
      const serverGot = await strike(server, 80, HIT_KINDS.Melee, 0, 2500);
      assert.ok(serverGot > 0.6 * pageGot && serverGot < 1.4 * pageGot, `about the page's: ${serverGot} against ${pageGot}`);
      const ranger = await court('server', { kind: 'ranger' });
      Date.now = ranger.now;
      assert.ok((await strike(ranger, 20, HIT_KINDS.Shaft, 0, 2500)) > 0, 'the ranger\'s shafts');
      const mage = await court('server', { kind: 'mage' });
      Date.now = mage.now;
      const book = mage.boss.sheets.get(mage.ci)?.sheet?.spells ?? (await folded('mage', 10, { n: 41 })).sheet.spells;
      assert.equal(await strike(mage, 4, HIT_KINDS.Spell, 40, 2500), 0, 'a spell it does not name lands nothing');
      assert.ok((await strike(mage, 20, HIT_KINDS.Spell, 0, 2500, () => ({ sp: [0, spellKey(book[0])] }))) > 0, 'the mage\'s named spells');
    });
  } finally {
    Date.now = realNow;
  }
});

test('Dagon\'s Breach under BOSS_BLOWS=server: the room\'s count of the boss\'s blows goes to the game server\'s count of the character, whose death is the fight\'s, whether or not the page tells its body; under `page` the room\'s count alone (mutants: the hurt told; the fall)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      for (const mode of ['page', 'server']) {
        const vits = new Map();
        const c = await court(mode, { vits });
        Date.now = c.now;
        // the character came in at three tenths of its health, as its carries hold it
        await c.boss.answer({ f: 't', saves: [{ ci: c.ci, rev: REV(1), save: await characterSave(ARENA2, { name: 'Brakka', kind: 'fighter', level: 10 }), firm: null }], blows: [], hurts: [] });
        const max = c.boss.sheets.get(c.ci).sheet.maxHealth;
        vits.set(c.ci, { at: c.now() + 1, hp: 0.3 * max, max, dead: false });
        const p = c.f.players[c.sub];
        const line = c.F.room._bodyLine().body;
        c.tick(300);
        await c.F.fire();
        assert.ok(p.bd, 'the room counts its body');
        // the room's referee judged a blow of his worth four tenths; the page never said its body
        bodyStruck(p, 0.4, c.now(), line);
        c.tick(300);
        await c.F.fire();
        const fell = c.me.sent.some((m) => m.t === 'gate' && m.k === 'bd');
        if (mode === 'page') assert.deepEqual([fell, p.bd.dn, vits.get(c.ci).hp], [false, false, 0.3 * max], 'the room\'s count stands at six tenths');
        else {
          assert.deepEqual([fell, p.bd.dn, vits.get(c.ci).dead], [true, true, true], 'dead by the game server\'s count, and the fight\'s');
          assert.equal(await strike(c, 3, HIT_KINDS.Melee, 50_000, 2500), 0, 'the dead strike nothing');
        }
      }
    });
  } finally {
    Date.now = realNow;
  }
});

test('the bridge\'s round trip, measured: a fighter striking at its weapon\'s pace over the real Room, the game server in this process',{ skip: NO_DATA }, async (t) => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const c = await court('server');
      Date.now = c.now;
      const t0 = performance.now();
      await strike(c, 200, HIT_KINDS.Melee, 0, 1500);
      const ms = (performance.now() - t0) / 200;
      const door = c.F.room._bossDoor;
      const trip = door.trips.ms / Math.max(1, door.trips.n);
      t.diagnostic(`bridge in process: ${ms.toFixed(3)} ms a blow through the room, ${trip.toFixed(3)} ms the ask, ${door.trips.most.toFixed(3)} ms the longest`);
      assert.ok(door.trips.n >= 200 && door.trips.none === 0);
      assert.ok(trip < 50, `a blow's ask in milliseconds: ${trip}`);
    });
    // and over the judge's own door on 127.0.0.1, as the relay reaches it on the box
    const held = { boss: null };
    const judge = await createActJudge({ key: KEY, port: 0, workers: 1, log: () => {}, onBoss: (ask) => held.boss.answer(ask) });
    try {
      await quiet(async () => {
        const c = await court('server', { url: `http://127.0.0.1:${judge.port}` });
        held.boss = c.boss;
        const t0 = performance.now();
        await strike(c, 200, HIT_KINDS.Melee, 0, 1500);
        const ms = (performance.now() - t0) / 200;
        const door = c.F.room._bossDoor;
        const trip = door.trips.ms / Math.max(1, door.trips.n);
        t.diagnostic(`bridge over HTTP: ${ms.toFixed(3)} ms a blow through the room, ${trip.toFixed(3)} ms the ask, ${door.trips.most.toFixed(3)} ms the longest`);
        assert.ok(door.trips.n >= 200 && door.trips.none === 0 && c.f.players[c.sub].dealt > 0);
      });
    } finally {
      await judge.close();
    }
  } finally {
    Date.now = realNow;
  }
});
