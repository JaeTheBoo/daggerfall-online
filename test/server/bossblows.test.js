// The bridge between a big boss's room and the game server (src/net/bossBlowLaw.js, server/src/bossDoor.js,
// server/src/gateBlows.js, game-server/src/bossBlows.js): the law of its asks, the game server's rolls on a character's
// own record and its count of the character's health, the judge's door, and Dagon's Breach over the real Room with the
// setting at `server`, honest fighters and cheating ones, against the same fight with the setting at `page`.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readBossAsk, readBossAnswer, readBossSpell, readBossBody, bossBlowsModeOf, BOSS_KINDS, BOSS_PATH } from '../../src/net/bossBlowLaw.js';
import { calculateCastCost } from '../../src/systems/spellcost.js';
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { GS_REC_REV_RE } from '../../src/net/realm/charHome.js';
import { GS_BOOK_MAX, spellKey } from '../../src/net/gsWire.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { validGateIn, GATE_BRAIN_V } from '../../src/net/wire.js';
import { RELAY_CFG_VARS } from '../../src/net/relayCfg.js';
import { createBossBlows, bossBodyOf, bodyKeyOf, bowOf, BOSS_ROUND_MS } from '../../game-server/src/bossBlows.js';
import { bowKindOf } from '../../src/combat/bowBloom.js';
import { bossCarried } from '../../game-server/src/bossCarry.js';
import { createActJudge } from '../../game-server/src/actJudge.js';
import { createBossDoor } from '../../server/src/bossDoor.js';
import { gateBodiesTold } from '../../server/src/gateBlows.js';
import { sdBodiesTold } from '../../server/src/sdBlows.js';
import { ktBodiesTold } from '../../server/src/ketchBlows.js';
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

test('the game server spends what a blow costs on the record: a mage\'s magicka falls by each cast\'s cost and a record of none casts nothing; a ranger\'s arrows fall, and past them a shaft rolls nothing; a wand casts while its wear lasts; a lasting harm laid on one of his host ticks on no other (mutants: the magicka; the arrows; the wear; the body\'s own number)', { skip: NO_DATA }, async () => {
  const vits = new Map();
  const vitals = { read: (s, ci) => bossCarried(vits.get(ci), false), write: (s, ci, c) => bossCarried(vits.get(ci), false, c) };
  const cast = (boss, ci, q, at, sp, t = WARDEN) => boss.answer({ f: 't', saves: [], blows: [{ q, s: 'a', ci, r: BOSS_KINDS.Spell, t, at, ...sp }], hurts: [] });
  // an honest mage: her record's roll lands, and her pool falls by the spell's cost, in the carries her next room reads
  const { boss, ci, sheet } = await folded('mage', 10, { n: 50, vitals });
  vits.set(ci, { at: 1, hp: sheet.maxHealth, max: sheet.maxHealth, dead: false });
  const cost = calculateCastCost(sheet.spells[0], sheet, { online: true }).sp;
  const full = Math.min(sheet.maxMagicka, sheet.magicka);
  assert.ok(cost > 0 && full >= cost * 3, `a pool of ${full} pays three casts of ${cost}`);
  let landed = 0;
  for (let i = 0; i < 3; i++) landed += (await cast(boss, ci, i, 1_000_000 + i * 3000, { sp: [0, spellKey(sheet.spells[0])] })).d[0][1];
  assert.ok(landed > 0, 'her record\'s rolls land');
  assert.ok(Math.abs(vits.get(ci).m.v - (full - 3 * cost)) < 1, `her magicka fell by three casts: ${vits.get(ci).m.v} of ${full}`);
  // a record that holds no magicka casts nothing, its regen too slow to pay a cast in a minute
  const empty = JSON.parse(await characterSave(ARENA2, { name: 'mage0', kind: 'mage', level: 10, spells: [SPELL.wizardsFire, SPELL.shock] }));
  const nb = createBossBlows({ arena2: ARENA2, rolls: seeded(7) });
  await nb.answer({ f: 't', saves: [{ ci: CI(51), rev: REV(51), save: JSON.stringify({ ...empty, magicka: 0, currentMagicka: 0 }), firm: null }], blows: [], hurts: [] });
  const ns = nb.sheets.get(CI(51)).sheet;
  let none = 0;
  for (let i = 0; i < 20; i++) none += (await cast(nb, CI(51), i, 2_000_000 + i * 3000, { sp: [0, spellKey(ns.spells[0])] })).d[0][1];
  assert.equal(none, 0, 'no magicka, no cast');
  const later = [];
  for (let i = 0; i < 4; i++) later.push((await cast(nb, CI(51), 100 + i, 2_000_000 + 3_600_000 + i * 3000, { sp: [0, spellKey(ns.spells[0])] })).d[0][1]);
  assert.ok(later.some((d) => d > 0), `an hour on, its regen pays a cast: ${later}`);
  // a pool another room counted rides the carries in: one that heard no magicka left casts nothing on a full record
  const { boss: cb, ci: cci, sheet: cs } = await folded('mage', 10, { n: 56, vitals });
  vits.set(cci, { at: 1, hp: cs.maxHealth, max: cs.maxHealth, dead: false, m: { v: 0, max: cs.maxMagicka, heard: true, credit: 0, creditAt: 0 } });
  let carried = 0;
  for (let i = 0; i < 6; i++) carried += (await cast(cb, cci, i, 7_000_000 + i * 3000, { sp: [0, spellKey(cs.spells[0])] })).d[0][1];
  assert.equal(carried, 0, 'the carried count\'s empty pool, not the record\'s full one');
  // an honest ranger's arrows fall, one a shaft; past the record's, nothing
  const { boss: rb, ci: rci, sheet: rs } = await folded('ranger', 10, { n: 52 });
  const held = rb.sheets.get(rci).clocks;
  const shoot = (q, at) => rb.answer({ f: 't', saves: [], blows: [{ q, s: 'a', ci: rci, r: BOSS_KINDS.Shaft, t: WARDEN, at }], hurts: [] });
  await shoot(0, 3_000_000);
  const arrows = held.ammo.held;
  assert.ok(arrows > 2 && held.ammo.spent === 1, `one of ${arrows} arrows spent`);
  held.ammo.spent = arrows - 1;
  assert.ok((await shoot(1, 3_003_000)).d[0][1] >= 0 && held.ammo.spent === arrows, 'the last arrow flies');
  const past = [];
  for (let i = 0; i < 10; i++) past.push((await shoot(2 + i, 3_006_000 + i * 3000)).d[0][1]);
  assert.deepEqual(past, Array(10).fill(0), 'no arrow, no shaft');
  void rs;
  // a ranger whose record holds no arrow looses nothing
  const bare = JSON.parse(await characterSave(ARENA2, { name: 'ranger0', kind: 'ranger', level: 10 }));
  for (const it of bare.items) if (/arrow/i.test(it?.name ?? '')) it.stackCount = 0;
  const qb = createBossBlows({ arena2: ARENA2, rolls: seeded(7) });
  await qb.answer({ f: 't', saves: [{ ci: CI(58), rev: REV(58), save: JSON.stringify(bare), firm: null }], blows: [], hurts: [] });
  const dry = [];
  for (let i = 0; i < 10; i++) dry.push((await qb.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci: CI(58), r: BOSS_KINDS.Shaft, t: WARDEN, at: 3_500_000 + i * 3000 }], hurts: [] })).d[0][1]);
  assert.deepEqual([dry, qb.sheets.get(CI(58)).clocks.ammo.held], [Array(10).fill(0), 0], 'no arrow in the record, no shaft');
  // a record with no magicka to count casts nothing
  const { boss: zb, ci: zci, sheet: zs } = await folded('mage', 10, { n: 57 });
  Object.defineProperty(zs, 'maxMagicka', { value: 0 });
  let unpooled = 0;
  for (let i = 0; i < 10; i++) unpooled += (await cast(zb, zci, i, 8_000_000 + i * 3000, { sp: [0, spellKey(zs.spells[0])] })).d[0][1];
  assert.equal(unpooled, 0, 'no pool, no cast');
  // a wand worn to 15: two uses of DURABILITY_LOSS_ON_USE, then nothing
  const fighter = JSON.parse(await characterSave(ARENA2, { name: 'wand', kind: 'fighter', level: 10, kit: { wand: SPELL.wizardsFire } }));
  const place = fighter.items.findIndex((it) => it?.name === 'Wand');
  fighter.items[place].currentCondition = 15;
  const said = [];
  const wb = createBossBlows({ arena2: ARENA2, rolls: seeded(7), log: (l) => said.push(l) });
  await wb.answer({ f: 't', saves: [{ ci: CI(53), rev: REV(53), save: JSON.stringify(fighter), firm: null }], blows: [], hurts: [] });
  const zaps = [];
  for (let i = 0; i < 6; i++) zaps.push((await cast(wb, CI(53), i, 4_000_000 + i * 3000, { it: { p: place, s: SPELL.wizardsFire } })).d[0][1]);
  const worn = wb.sheets.get(CI(53)).clocks.worn.left;
  assert.ok(zaps[0] + zaps[1] > 0 && zaps.slice(2).every((d) => d === 0), `two uses rolled, then none: ${zaps}`);
  assert.deepEqual([[...worn.values()], said.some((l) => l.includes('a piece worn past its use'))], [[0], true], 'its wear spent');
  // a Wildfire on one Harrier ticks on it, never on a second of his host
  const { boss: hb, ci: hci, sheet: hs } = await folded('mage', 20, { n: 54, spells: [33] });
  const k = hs.spells.findIndex((x) => x.index === 33);
  const harrier = (i) => ({ k: 'a', b: 'ruhn', m: 0, ap: 'burning', i });
  assert.notEqual(bodyKeyOf(harrier(1)), bodyKeyOf(harrier(2)), 'each body its own key');
  assert.deepEqual([readBossBody(harrier(-1)), readBossBody({ k: 'x', b: 'ruhn', m: 64 })], [null, null], 'its number a whole one, a crystal\'s place under 64');
  const t0 = 5_000_000 * BOSS_ROUND_MS;
  await cast(hb, hci, 0, t0 + 10, { sp: [k, spellKey(hs.spells[k])] }, harrier(1));
  const round = async (q, i) => (await hb.answer({ f: 't', saves: [], blows: [{ q, s: 'a', ci: hci, r: BOSS_KINDS.Spell, t: harrier(i), at: t0 + 10 + q * BOSS_ROUND_MS, rd: 1 }], hurts: [] })).d[0][1];
  let other = 0;
  for (let q = 1; q <= 4; q++) other += await round(q, 2);
  assert.equal(other, 0, 'the second, never cast at, takes none of it');
  assert.ok((await round(5, 1)) > 0, 'the first takes its rounds');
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
async function court(mode, { kind = 'fighter', level = 10, cl = level, judge = true, url = null, vits = null, rolls = seeded(11), spells = [SPELL.wizardsFire, SPELL.shock] } = {}) {
  const TT = gateTimes(DAY);
  let clock = TT.openAt + 1000;
  Date.now = () => clock;   // the caller puts the real clock back
  const vitals = vits ? { read: (s, ci) => bossCarried(vits.get(ci), false), write: (s, ci, c) => bossCarried(vits.get(ci), false, c) } : null;
  const boss = createBossBlows({ arena2: ARENA2, rolls, vitals });
  const save = await characterSave(ARENA2, { name: 'Brakka', kind, level, spells });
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
      // the Warden's share of his health, once struck, rides each blow, so a power reading a wound sees it
      const shares = server.asked.flatMap((a) => a.blows.map((b) => b.hs ?? 1));
      assert.ok(shares[0] === 1 && shares.at(-1) < 1 && shares.every((s, i) => i === 0 || s <= shares[i - 1]), `his share falls: ${shares.slice(0, 4).join(',')}...`);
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

test('Dagon\'s Breach under BOSS_BLOWS=server: a fighter the game server counts dead rises for no living pose, however long after, but cast out and stepped back in on a new socket it is whole; a cast the court refuses from where it stood is never rolled, so its rounds land nothing in reach (mutants: the rise\'s cause; judged first)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const vits = new Map();
      const c = await court('server', { vits });
      Date.now = c.now;
      await strike(c, 1, HIT_KINDS.Melee, 0, 2500);
      const max = c.boss.sheets.get(c.ci).sheet.maxHealth;
      vits.set(c.ci, { at: c.now() + 1, hp: 0, max, dead: true, died: c.now() });
      const att = () => c.F.room._all().get(c.me);
      const beat = async () => (c.tick(300), await c.F.fire());
      att().pose = { ...c.pose(0, 3), dd: 1 };
      await beat();
      c.tick(16_000);
      att().pose = c.pose(0, 3);
      await beat();
      await beat();
      assert.equal(vits.get(c.ci).dead, true, 'a living pose is no rise');
      assert.equal(await strike(c, 3, HIT_KINDS.Melee, 0, 2500), 0, 'and it strikes nothing');
      // its page took the fall, was cast out before the gate, and stepped back in
      att().pose = { ...c.pose(0, 3), dd: 1 };
      await beat();
      c.me.close(1000, 'cast out');
      c.tick(5000);
      const back = c.F.connect();
      await c.F.hello(back, 'peer-0001', c.pose(0, 3), { charLevel: 10, rc: 1, ci: c.ci });
      await beat();
      await beat();
      assert.deepEqual([vits.get(c.ci).dead, vits.get(c.ci).hp], [false, max], 'back in on a new socket: a new life, whole');
      // a crystal names its Reckoning and one of his host its own number, so a harm on one never ticks on another
      c.f.cx = { i: 5, m: 100, c: [{ x: 0, z: 3, h: 100 }] };
      c.f.lg = { ...(c.f.lg ?? {}), ads: [{ i: 7, k: 0, x: 0, z: 3, h: 50, m: 50 }] };
      const n0 = c.asked.length;
      for (const [q, o] of [[60, { k: 'xhit', c: 0 }], [61, { k: 'ahit', i: 7 }]]) {
        c.tick(2500);
        await c.F.raw(back, JSON.stringify({ t: 'gate', q, d: 0, r: HIT_KINDS.Melee, ...o }));
      }
      const ts = c.asked.slice(n0).flatMap((a) => a.blows.map((b) => b.t));
      assert.deepEqual(ts.map((t) => [t.k, t.m, t.i]), [['x', 0, 5], ['a', 0, 7]]);
      // a swing at the Warden from across the court, on its floor, is out of reach: never asked
      c.F.room._all().get(back).pose = c.pose(0, 14);
      const n1 = c.asked.length;
      c.tick(2500);
      await c.F.raw(back, JSON.stringify({ t: 'gate', q: 62, d: 0, r: HIT_KINDS.Melee, k: 'hit' }));
      c.tick(2500);
      await c.F.raw(back, JSON.stringify({ t: 'gate', q: 63, d: 0, r: HIT_KINDS.Melee, k: 'hit' }));
      assert.equal(c.asked.slice(n1).reduce((s, a) => s + a.blows.length, 0), 0, 'a swing out of reach is never asked');
      assert.equal(bossCarried({ hp: 1, max: 2, at: 0 }, false, { hp: 2, dead: false, at: 123 }, 999).at, 123, 'its write stamped as the bridge stamped its count');
      // a Wildfire from off the court, then its rounds sent from in reach
      const m = await court('server', { kind: 'mage', level: 20, spells: [33] });
      Date.now = m.now;
      const book = (await folded('mage', 20, { n: 55, spells: [33] })).sheet.spells;
      const k = book.findIndex((x) => x.index === 33);
      assert.ok(k >= 0, 'her book holds Wildfire');
      m.F.room._all().get(m.me).pose = m.pose(0, 60);
      const n = m.asked.length;
      m.tick(BOSS_ROUND_MS - (m.now() % BOSS_ROUND_MS) + 10);
      await strike(m, 1, HIT_KINDS.Spell, 0, 0, () => ({ sp: [k, spellKey(book[k])] }));
      assert.equal(m.asked.slice(n).reduce((s, a) => s + a.blows.length, 0), 0, 'never asked of the game server');
      m.F.room._all().get(m.me).pose = m.pose(0, 3);
      assert.equal(await strike(m, 8, HIT_KINDS.Spell, 0, BOSS_ROUND_MS, () => ({ rd: 1 })), 0, 'its rounds land nothing');
    });
  } finally {
    Date.now = realNow;
  }
});

test('each fight\'s cause for a new life on the game server\'s count: the court\'s and the dragon\'s a socket that joined since the death, the Sky Ketch\'s a crewmate\'s Resurrect heard since, the Hour\'s a raise its realm let back in; a living pose alone none (mutants: the rise\'s cause, fight by fight)', async () => {
  const told = async (fightTold, door, f, { since = 0, kept = 0, room = {} } = {}) => {
    const hs = [];
    const R = { env: {}, _relayCfg: { bossBlows: 'server' }, _courtSockets: () => [[{}, { sub: 's1', ci: CI(9), since }]], _bodyLine: () => ({ body: { depth: 1, perS: 0 } }), _bodyWord() {}, ...room };
    Object.assign(door, { bodies: new Map([['s1', { ci: CI(9), v: 0, dd: kept }]]), hurts: async (h) => (hs.push(...h), new Map()) });
    await fightTold(R, f, 5000, door);
    return hs.some((h) => h.l === 1);
  };
  const body = () => ({ players: { s1: { bd: { v: 1, dd: null } } } });
  const gateF = { ...body(), day: 1, cn: 0 };
  const gateDoor = { f: 'gate:1.0' };
  const gate = (o) => told((room, f, now) => gateBodiesTold(Object.assign(room, { _bossDoor: gateDoor }), f, now), gateDoor, gateF, o);
  assert.deepEqual([await gate({ since: 500, kept: 1000 }), await gate({ since: 1500, kept: 1000 })], [false, true], 'the court: a new socket since the death');
  const V = { ...body(), key: 'kt1', players: { s1: { bd: { v: 1, dd: null } } } };
  const ktDoor = { f: 'kt:kt1' };
  const kt = (rz, o) => ((V.players.s1.rzAt = rz), told((room, f, now) => ktBodiesTold(Object.assign(room, { _ktDoor: ktDoor }), f, now), ktDoor, V, o));
  assert.deepEqual([await kt(500, { kept: 1000 }), await kt(1200, { kept: 1000 })], [false, true], 'the Ketch: a Resurrect heard since the death');
  const sdF = { ...body(), s: 3, fi: 1 };
  const sdDoor = { f: 'sd:3.1' };
  const sd = (realm, o) => told((room, f, now) => sdBodiesTold(Object.assign(room, { _bossDoor: sdDoor, _sdRealm: realm, _sdMarkFallenAt() {} }), f, now), sdDoor, sdF, o);
  assert.deepEqual([await sd({ s: 3, dead: ['s1'], down: [] }, { kept: 1000 }), await sd({ s: 3, dead: [], down: [] }, { kept: 1000 })], [false, true], 'the Hour: a raise its realm let back in');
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

test('a ranger\'s shafts at a relay body take BOW-FAST\'s stacks on the server\'s clock with the seat\'s slack, as a seat\'s shots do (mutants: the slack; what is owed)', { skip: NO_DATA }, async () => {
  const { boss, ci, sheet } = await folded('ranger', 10, { n: 61 });
  const windowMs = bowKindOf(bowOf(sheet)).within * 1000;
  const clocks = boss.sheets.get(ci).clocks;
  let at = 4_000_000;
  const seen = [];
  for (const [q, gapMs] of [0, windowMs - 200, windowMs + 150, 500, windowMs - 100].entries()) {
    at += gapMs;
    await boss.answer({ f: 't', saves: [], blows: [{ q, s: 'a', ci, r: BOSS_KINDS.Shaft, t: WARDEN, at }], hurts: [] });
    seen.push(clocks.stacks);
  }
  assert.deepEqual(seen, [0, 0, 0, 1, 0], 'paced shots up to the slack early or late stay whole; a quick one stacks');
  assert.equal(clocks.earlyMs, 150, 'the last whole shot came 150 ms before its due time, 50 owed from the one before');
});
