// Dagon's Breach under BOSS_BLOWS=server, what a blow says beside its number (src/net/bossBlowLaw.js readBossTerms,
// game-server/src/bossBlows.js rollBossBlow, src/scenes/gate/bossBlowTerms.js): a swing's way, its off hand and its
// technique, held to the record as a held foe's swing is; a weapon's Cast When Strikes spell riding its blow; an item's
// Cast When Used spell named by its piece; a lasting harm's rounds rolled by the game server on the shared world's
// round; and a miss on a crystal or one of his host told, so the to-hit is rolled once. Honest bots and cheating ones,
// on the game server's own rolls and over the real Room, each against the page's own numbers.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { readBossAsk, readBossTerms, BOSS_KINDS, BOSS_SWING_WAYS, BOSS_PRESS_MAX } from '../../src/net/bossBlowLaw.js';
import { GS_SWING_WAYS, GS_PRESS_MAX, GS_SPELL_INDEX_MAX, GS_PACK_MAX, spellKey } from '../../src/net/gsWire.js';
import { validGateIn, GATE_BRAIN_V } from '../../src/net/wire.js';
import { createBossBlows, bossBodyOf, BOSS_ROUND_MS, carriedOnBody } from '../../game-server/src/bossBlows.js';
import { COURT_ROUND_MS } from '../../src/scenes/gate/gateCourt.js';
import { carriedOnStandIn, countOnStandIn, createStandInRounds, createStandInSpell } from '../../src/scenes/gate/standInSpell.js';
import { duelSpellOf } from '../../src/combat/duelCombat.js';
import { blowTerms, bossSwing, servedMiss, namingSpell, asRound, bossItemCast, setBossServed } from '../../src/scenes/gate/bossBlowTerms.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { playerAttackOptions } from '../../src/combat/playerWeapon.js';
import { rollAsSeat } from '../../game-server/src/seatRolls.js';
import { bossStrike } from '../../src/systems/bossTraits.js';
import { equipItem, equipTableOf, EQUIP_SLOTS } from '../../src/systems/equip.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { gateTimes, gateRoomKey } from '../../src/net/gate/gateLaw.js';
import { COURT_CENTRE, HIT_KINDS } from '../../src/net/gate/gateBrain.js';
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
/** Wildfire, a stock missile of Continuous Damage on health: a lasting harm. */
const WILDFIRE = 33;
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
/** A longsword whose Cast When Strikes spell is Wizard's Fire. */
const strikingSword = () => Object.assign(createWeapon(WEAPONS.Longsword, 2, () => 0.5), { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenStrikes, param: SPELL.wizardsFire }] });

test('the law: a swing names its way, hand and technique, a spell its name, its piece or a round, one at most; the bounds are gsWire.js\'s and the round the court\'s; the gate\'s wire carries them (mutants: the terms read)', () => {
  assert.deepEqual([BOSS_SWING_WAYS, BOSS_PRESS_MAX], [GS_SWING_WAYS.length, GS_PRESS_MAX]);
  assert.deepEqual([GS_SPELL_INDEX_MAX, GS_PACK_MAX], [4096, 0xffff]);
  assert.equal(BOSS_ROUND_MS, COURT_ROUND_MS, 'the server\'s round is the court\'s');
  const e = { kind: 'continuousDamage', ended: false, roundsRemaining: 2 };
  for (const a of [e, { ...e, ended: true }, { ...e, roundsRemaining: 0 }, { ...e, kind: 'continuousDamageFatigue' }]) assert.equal(carriedOnBody(a), carriedOnStandIn(a));
  const S = BOSS_KINDS.Spell, M = BOSS_KINDS.Melee;
  assert.deepEqual(readBossTerms({ sw: 2, oh: 1 }, M), { sw: 2, oh: 1 });
  assert.deepEqual(readBossTerms({ tc: 'cleave', tu: 3 }, M), { tc: 'cleave', tu: 3 });
  assert.deepEqual(readBossTerms({ it: { u: 'ab'.repeat(8), s: 7 } }, S), { it: { u: 'ab'.repeat(8), s: 7 } });
  assert.deepEqual(readBossTerms({ rd: 1 }, S), { rd: 1 });
  assert.deepEqual(readBossTerms({}, S), {}, 'a page under its own numbers names no spell');
  for (const [m, r] of [[{ sw: 6 }, M], [{ tu: 3 }, M], [{ sw: 1 }, BOSS_KINDS.Shaft], [{ sw: 1 }, S], [{ rd: 1, sp: [0, 1] }, S], [{ rd: 2 }, S], [{ it: { u: 'x', s: 1 } }, S], [{ it: { p: 1, u: 'ab'.repeat(8), s: 1 } }, S], [{ rd: 1 }, M]]) assert.equal(readBossTerms(m, r), null, JSON.stringify(m));
  const blow = { q: 1, s: 'acct-a', ci: CI(1), r: M, t: WARDEN, at: 5 };
  assert.deepEqual(readBossAsk({ f: 'g', blows: [{ ...blow, sw: 3, tc: 'x', tu: 1 }] })?.blows[0], { ...blow, sw: 3, tc: 'x', tu: 1 });
  assert.ok(readBossAsk({ f: 'g', blows: [{ ...blow, r: S, rd: 1 }] }));
  assert.equal(readBossAsk({ f: 'g', blows: [{ ...blow, r: S }] }), null, 'the game server is asked no unnamed spell');
  assert.deepEqual(validGateIn({ k: 'hit', q: 1, d: 0, r: 0, sw: 2, oh: 1 }), { k: 'hit', q: 1, d: 0, r: 0, sw: 2, oh: 1 });
  assert.deepEqual(validGateIn({ k: 'xhit', c: 1, q: 1, d: 0, r: 2, rd: 1 }), { k: 'xhit', c: 1, q: 1, d: 0, r: 2, rd: 1 });
  assert.deepEqual(validGateIn({ k: 'ahit', i: 2, q: 1, d: 4, r: 2, it: { p: 3, s: 7 } }), { k: 'ahit', i: 2, q: 1, d: 4, r: 2, it: { p: 3, s: 7 } });
  assert.deepEqual(validGateIn({ k: 'hit', q: 1, d: 4, r: 2 }), { k: 'hit', q: 1, d: 4, r: 2 }, 'the page\'s own numbers as before');
  assert.deepEqual(validGateIn({ k: 'hit', q: 1, d: 4, r: 1, tc: 'x', tu: 2 }), { k: 'hit', q: 1, d: 4, r: 1, tc: 'x', tu: 2 }, 'a shaft names its bow\'s technique');
  assert.equal(validGateIn({ k: 'hit', q: 1, d: 4, r: 1, tc: 'x', sw: 1 }), null, 'but no way');
});

test('the page, where the game server rolls its blows: a swing carries its terms, a miss on any body goes out as nothing, an item\'s cast names its piece, a round goes out as a round; under its own numbers nothing changes (mutants: the swing\'s terms; a miss told; the piece; the round)', () => {
  const book = [{ index: 7, rangeType: 2, element: 0, effects: [{ type: 1, magnitudeBase: 3 }] }];
  const weapon = { machine: { state: 'StrikeDown' }, techniqueBlow: null, offStrike: true };
  const sent = [];
  const land = (body, d, r) => sent.push([body, d, r]);
  setBossServed(() => false);
  assert.deepEqual(bossSwing({ d: 4, r: HIT_KINDS.Melee }, weapon), { d: 4, r: HIT_KINDS.Melee }, 'no terms under the page\'s numbers');
  servedMiss(0, land, 'cr', HIT_KINDS.Shaft);
  assert.equal(sent.length, 0);
  assert.equal(asRound(() => blowTerms(HIT_KINDS.Spell, 0)), null);
  setBossServed(() => true);
  const hit = bossSwing({ d: 0, r: HIT_KINDS.Melee }, weapon);
  // this weapon strikes with no piece: the bare hand
  assert.deepEqual(hit.how, { sw: GS_SWING_WAYS.indexOf('StrikeDown'), oh: 1, hb: 1 });
  assert.deepEqual(blowTerms(HIT_KINDS.Melee, 0, hit.how), { sw: 2, oh: 1, hb: 1 });
  const sword = { machine: { state: 'StrikeUp' }, strikingWeapon: { templateIndex: 120, material: 2 } };
  assert.deepEqual(bossSwing({ d: 0, r: HIT_KINDS.Melee }, sword).how, { sw: 3, hw: [120, 2] }, 'the piece it strikes with');
  assert.equal(bossSwing({ d: 3, r: HIT_KINDS.Shaft }, weapon).how, undefined, 'a shaft names no swing');
  servedMiss(0, land, 'cr', HIT_KINDS.Shaft);
  servedMiss(9, land, 'cr', HIT_KINDS.Shaft);
  assert.deepEqual(sent, [['cr', 0, HIT_KINDS.Shaft]], 'a miss told, a hit left to its own door');
  const token = {};
  const pack = [{ name: 'Sword' }, { name: 'Wand' }];
  bossItemCast(token, pack, pack[1], book[0]);
  assert.deepEqual(namingSpell(book[0], book, () => blowTerms(HIT_KINDS.Spell, 0), token), { it: { p: 1, s: 7 } }, 'the piece, not the book');
  assert.deepEqual(namingSpell(book[0], book, () => blowTerms(HIT_KINDS.Spell, 0), {}), { sp: [0, spellKey(book[0])] });
  assert.deepEqual(asRound(() => blowTerms(HIT_KINDS.Spell, 0)), { rd: 1 });
  assert.equal(blowTerms(HIT_KINDS.Spell, 0), null);
  setBossServed(null);
  // the page's three doors tell a miss on a crystal and one of his host, and a shaft that missed either (dungeonContext.js)
  const dc = readFileSync(new URL('../../src/scenes/dungeonContext.js', import.meta.url), 'utf8');
  assert.match(dc, /if \(damage > 0 \|\| bossServed\(\)\) landOnCrystal\(cr, damage, HIT_KINDS\.Melee\);/);
  assert.match(dc, /servedMiss\(0, landOnHost, hb, HIT_KINDS\.Melee\);/);
  assert.match(dc, /servedMiss\(playerArrowHitFoe\(m, cr, [^\n]*\), landOnCrystal, cr, HIT_KINDS\.Shaft\);/);
  assert.match(dc, /servedMiss\(playerArrowHitFoe\(m, hb, [^\n]*\), landOnHost, hb, HIT_KINDS\.Shaft\);/);
  for (const door of ['onBossHit', 'onCrystalHit', 'onHostHit']) assert.match(dc, new RegExp(`!!opts\\.${door}\\?\\.\\(bossSwing\\(\\{[^}]*\\}, playerWeapon\\)\\)`), door);
  const hm = readFileSync(new URL('../../src/scenes/hostMagic.js', import.meta.url), 'utf8');
  assert.match(hm, /if \(readiedFree && readiedItem\?\.sp === sp\) bossItemCast\(cast, playerEntity\.items, readiedItem\.item, sp\);/);
});

/** A character's save folded in a fresh bridge, its dice seeded. */
async function folded(o, n = 1, rolls = seeded(7)) {
  const boss = createBossBlows({ arena2: ARENA2, rolls });
  const save = await characterSave(ARENA2, { name: `B${n}`, level: 10, ...o });
  const ci = CI(n);
  await boss.answer({ f: 't', saves: [{ ci, rev: REV(n), save, firm: null }], blows: [], hurts: [] });
  return { boss, ci, sheet: boss.sheets.get(ci).sheet };
}
/** `n` blows of kind `r` with `extra`, `gap` ms apart from `at0`: each roll. */
async function rolled(b, n, r, extra, gap = 3000, at0 = 10_000) {
  const out = [];
  for (let i = 0; i < n; i++) out.push((await b.boss.answer({ f: 't', saves: [], blows: [{ q: i, s: 'a', ci: b.ci, r, t: WARDEN, at: at0 + i * gap, ...(typeof extra === 'function' ? extra(i) : extra) }], hurts: [] })).d[0][1]);
  return out;
}
const sum = (xs) => xs.reduce((a, b) => a + b, 0);

test('the game server rolls a swing on its terms: its way as the page\'s own swing rolls it; a technique or an off hand the record does not carry rolls as a plain swing; a weapon\'s Cast When Strikes spell rides its blow (mutants: the way; the strike\'s spell)', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    const way = (w) => ({ sw: GS_SWING_WAYS.indexOf(w) });
    const down = sum(await rolled(await folded({ kind: 'fighter' }, 1, seeded(3)), 150, BOSS_KINDS.Melee, way('StrikeDown')));
    const up = sum(await rolled(await folded({ kind: 'fighter' }, 2, seeded(3)), 150, BOSS_KINDS.Melee, way('StrikeUp')));
    // the page's own roll of the same swings on the same record, against the stand-in it rolls on
    const { sheet } = await folded({ kind: 'fighter' }, 3);
    const e = bossBodyOf(new Map(), WARDEN);
    const weapon = equipTableOf(sheet)?.[EQUIP_SLOTS.RightHand] ?? null;
    const own = (w, dice) => {
      let s = 0;
      for (let i = 0; i < 150; i++) s += Math.round(bossStrike(e, rollAsSeat(sheet, e, () => calculateAttackDamage(sheet, e, { ...playerAttackOptions(weapon, w, 0, dice), weapon, rolls: dice })), { kind: 'melee', weapon }).damage);
      return s;
    };
    const pageDown = own('StrikeDown', seeded(5)), pageUp = own('StrikeUp', seeded(5));
    assert.ok(pageDown > pageUp, `the page's own StrikeDown outweighs its StrikeUp: ${pageDown} against ${pageUp}`);
    assert.ok(down > up, `the server's too: ${down} against ${up}`);
    assert.ok(Math.abs(down - pageDown) < 0.35 * pageDown, `a StrikeDown about the page's: ${down} against ${pageDown}`);
    // a cheat names a technique and an off hand its sword and shield carry not: rolled as the plain swing, die for die
    const plain = await rolled(await folded({ kind: 'fighter' }, 4, seeded(9)), 60, BOSS_KINDS.Melee, {});
    const forged = await rolled(await folded({ kind: 'fighter' }, 5, seeded(9)), 60, BOSS_KINDS.Melee, { tc: 'cleave', tu: 1, oh: 1 });
    assert.deepEqual(forged, plain, 'nothing the record does not carry');
    // a sword whose Cast When Strikes spell is Wizard's Fire: its hits carry the fire, as the page's own swing does
    const bare = sum(await rolled(await folded({ kind: 'fighter' }, 6, seeded(4)), 80, BOSS_KINDS.Melee, {}));
    const fire = sum(await rolled(await folded({ kind: 'fighter', kit: { worn: [strikingSword()] } }, 7, seeded(4)), 80, BOSS_KINDS.Melee, {}));
    assert.ok(fire > bare * 1.15, `the strike's spell rides the blow: ${fire} against ${bare}`);
  });
});

test('a pair\'s off hand strikes a boss with the technique its own weapon carries, at the off hand\'s share of the lead\'s blow', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    const blows = async (n, terms) => {
      const b = await folded({ kind: 'fighter' }, n, seeded(6));
      const plain = createWeapon(WEAPONS.Longsword, 2, () => 0.5);
      const carrier = Object.assign(createWeapon(WEAPONS.Broadsword, 2, () => 0.5), { rarity: 'rare', affixes: [{ id: 'technique', param: 'whirlwind', value: 20 }] });
      b.sheet.items.push(plain, carrier);
      equipItem(b.sheet, plain, EQUIP_SLOTS.RightHand);
      equipItem(b.sheet, carrier, EQUIP_SLOTS.LeftHand);
      const hands = equipTableOf(b.sheet);
      assert.deepEqual([hands[EQUIP_SLOTS.RightHand], hands[EQUIP_SLOTS.LeftHand]], [plain, carrier]);
      return sum(await rolled(b, 150, BOSS_KINDS.Melee, (i) => ({ hw: [WEAPONS.Broadsword, 2], tu: i + 1, ...terms }), 20_000));
    };
    const [asLead, asOff, uncarried] = [await blows(20, { tc: 'whirlwind' }), await blows(21, { tc: 'whirlwind', oh: 1 }), await blows(22, { tc: 'cleave', oh: 1 })];
    assert.ok(asOff > uncarried, `the technique's own weight on the off hand's blow: ${asOff} against ${uncarried}`);
    assert.ok(asOff < 0.9 * asLead, `the off hand's share: ${asOff} against ${asLead}`);
  });
});

test('the game server rolls an item\'s cast from the piece the record holds, and a lasting harm\'s rounds on the shared world\'s round: a forged piece casts nothing, a round asked early or on a body never cast at rolls nothing (mutants: the piece; the round\'s clock)', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    const b = await folded({ kind: 'fighter', kit: { wand: SPELL.wizardsFire } }, 10);
    const place = b.sheet.items.findIndex((it) => (it.enchantments ?? []).some((x) => x.type === ENCHANTMENT_TYPES.CastWhenUsed));
    assert.ok(place >= 0, 'the wand is in its pack');
    const wand = await rolled(b, 12, BOSS_KINDS.Spell, { it: { p: place, s: SPELL.wizardsFire } });
    assert.ok(sum(wand) > 0, `the wand's fire lands: ${wand}`);
    const sword = b.sheet.items.findIndex((it, i) => i !== place && it.group === 'Weapons');
    const forged = await rolled(b, 12, BOSS_KINDS.Spell, (i) => ({ it: i % 2 ? { p: sword, s: SPELL.wizardsFire } : { p: place, s: SPELL.fireball } }), 3000, 900_000);
    assert.deepEqual(forged, Array(12).fill(0), 'a piece that casts no such spell');
    // a mage casts Wildfire on him once: its rounds tick on the court's round, each asked as it comes due
    const m = await folded({ kind: 'mage', spells: [WILDFIRE] }, 11, seeded(13));
    const at0 = 1000 * BOSS_ROUND_MS + 10;
    const key = spellKey(m.sheet.spells.find((s) => s.index === WILDFIRE));
    const k = m.sheet.spells.findIndex((s) => s.index === WILDFIRE);
    await rolled(m, 1, BOSS_KINDS.Spell, { sp: [k, key] }, 0, at0);
    assert.ok(m.boss.sheets.get(m.ci).clocks.rounds?.size === 1, 'its rounds are kept');
    // counted from the cast, as its page's rounds come on its own clock's minutes: the first may come at once, the rest
    // one a minute
    const early = await rolled(m, 5, BOSS_KINDS.Spell, { rd: 1 }, 100, at0 + 100);
    assert.deepEqual(early.slice(1), [0, 0, 0, 0], `one round before the next is due: ${early}`);
    const rounds = await rolled(m, 8, BOSS_KINDS.Spell, { rd: 1 }, BOSS_ROUND_MS, at0 + BOSS_ROUND_MS + 200);
    assert.ok(rounds.filter((d) => d > 0).length >= 4, `its rounds land: ${rounds}`);
    const burst = await rolled(m, 6, BOSS_KINDS.Spell, { rd: 1 }, 50, at0 + 20 * BOSS_ROUND_MS);
    assert.ok(burst.slice(1).every((d) => d === 0), `a burst inside one round lands one round at most: ${burst}`);
    // an honest mage's Wildfire on the game server against the page's own stand-in count of it, over thirty casts
    let srv = 0, pg = 0;
    for (let n = 1; n <= 30; n++) {
      const w = await folded({ kind: 'mage', spells: [WILDFIRE] }, 100 + n, seeded(n));
      const kk = w.sheet.spells.findIndex((s) => s.index === WILDFIRE);
      await rolled(w, 1, BOSS_KINDS.Spell, { sp: [kk, spellKey(w.sheet.spells[kk])] }, 0, at0);
      srv += sum(await rolled(w, 12, BOSS_KINDS.Spell, { rd: 1 }, BOSS_ROUND_MS, at0 + BOSS_ROUND_MS));
      const e = bossBodyOf(new Map(), WARDEN);
      const { kept } = countOnStandIn(duelSpellOf(w.sheet.spells[kk]), e, w.sheet.level, w.sheet, seeded(n + 100));
      let t = 0;
      const own = createStandInRounds({ now: () => t, rolls: seeded(n + 200) });
      own.keep('b', kept);
      for (let i = 0; i < 12; i++) {
        t += BOSS_ROUND_MS;
        own.frame(() => ({ entity: e, land: (d) => (pg += Math.round(d)) }));
      }
    }
    assert.ok(srv > 0.7 * pg && srv < 1.4 * pg, `about the page's own rounds: ${srv} against ${pg}`);
    const other = await m.boss.answer({ f: 't', saves: [], blows: [{ q: 99, s: 'a', ci: m.ci, r: BOSS_KINDS.Spell, t: { k: 'x', b: 'ruhn' }, at: at0 + 30 * BOSS_ROUND_MS, rd: 1 }], hurts: [] });
    assert.equal(other.d[0][1], 0, 'a round on a crystal it never cast at');
  });
});

test('a lasting harm\'s rounds count from the cast on the game server\'s own clock: a page whose clock runs off the server\'s, its rounds late or early on the wire, lands every round it ticks; a burst lands none ahead (mutants: the rounds by the world\'s minute; the wire\'s half round)', { skip: NO_DATA }, async () => {
  await quiet(async () => {
    const at0 = 1000 * BOSS_ROUND_MS + 10;
    /** A Wildfire cast at `at0`, then its page's rounds on a clock `off` ms off the server's, each asked `jit` ms late or
     *  late (early when below 0) against the cast: how many of its rounds are left on the server once the page has ticked
     *  them all. */
    const left = async (off, jit) => {
      const w = await folded({ kind: 'mage', spells: [WILDFIRE] }, 300, seeded(7));
      const k = w.sheet.spells.findIndex((s) => s.index === WILDFIRE);
      await rolled(w, 1, BOSS_KINDS.Spell, { sp: [k, spellKey(w.sheet.spells[k])] }, 0, at0);
      const kept = () => [...(w.boss.sheets.get(w.ci).clocks.rounds?.values() ?? [])][0];
      const n = Math.max(...kept().entries.map((a) => a.roundsRemaining));
      // the page ticks on its own clock's minutes: the first after the cast, then one a minute
      const first = (Math.floor((at0 + off) / BOSS_ROUND_MS) + 1) * BOSS_ROUND_MS - off;
      for (let i = 0; i < n; i++) await rolled(w, 1, BOSS_KINDS.Spell, { rd: 1 }, 0, first + i * BOSS_ROUND_MS + (i ? jit : 0));
      return kept()?.entries.filter(carriedOnBody).length ?? 0;
    };
    for (const off of [0, -4000, -1000, 1500, 2500, BOSS_ROUND_MS - 90]) {
      for (const jit of [400, -400]) assert.equal(await left(off, jit), 0, `a clock ${off} ms off, its rounds ${jit} ms on the wire: every round landed`);
    }
    // a cheat asks every round at once: one lands, the rest wait their minute
    const w = await folded({ kind: 'mage', spells: [WILDFIRE] }, 301, seeded(7));
    const k = w.sheet.spells.findIndex((s) => s.index === WILDFIRE);
    await rolled(w, 1, BOSS_KINDS.Spell, { sp: [k, spellKey(w.sheet.spells[k])] }, 0, at0);
    const before = Math.max(...[...w.boss.sheets.get(w.ci).clocks.rounds.values()][0].entries.map((a) => a.roundsRemaining));
    await rolled(w, 30, BOSS_KINDS.Spell, { rd: 1 }, 10, at0 + 10);
    const after = Math.max(...[...w.boss.sheets.get(w.ci).clocks.rounds.values()][0].entries.map((a) => a.roundsRemaining));
    assert.equal(before - after, 1, 'one round ahead of its minute at most');
    // a recast renews the harm on the clock it runs on: no round of its own before the next is due
    await rolled(w, 1, BOSS_KINDS.Spell, { sp: [k, spellKey(w.sheet.spells[k])] }, 0, at0 + 400);
    const renewed = Math.max(...[...w.boss.sheets.get(w.ci).clocks.rounds.values()][0].entries.map((a) => a.roundsRemaining));
    await rolled(w, 3, BOSS_KINDS.Spell, { rd: 1 }, 10, at0 + 500);
    const then = Math.max(...[...w.boss.sheets.get(w.ci).clocks.rounds.values()][0].entries.map((a) => a.roundsRemaining));
    assert.equal(then, renewed, 'a recast is no round');
  });
});

test('the page\'s spell door, where the game server rolls its blows: a Cast When Strikes spell sends no claim of its own and keeps its rounds; a cast sends its name; each round goes out as a round (mutants: the strike\'s claim; the round told)', { skip: NO_DATA }, async () => {
  const { sheet } = await folded({ kind: 'mage', spells: [WILDFIRE, SPELL.wizardsFire] }, 40);
  const e = bossBodyOf(new Map(), WARDEN);
  let t = 50 * COURT_ROUND_MS + 7;
  const sent = [];
  const boss = { entity: e, warded: false };
  const door = createStandInSpell({
    player: sheet, say: () => {}, rolls: seeded(3), now: () => t,
    boss: () => boss, crystals: () => [], host: () => [], rival: () => null,
    landOnBoss: (b, d, r) => sent.push({ d, r, ...(blowTerms(r, d) ?? { none: 1 }) }), landOnCrystal: () => false, landOnHost: () => false, landOnRival: () => false,
    nextArenaQ: () => 0, trapNow: () => null, onTrap: () => false,
  });
  const fire = sheet.spells.find((s) => s.index === SPELL.wizardsFire), wild = sheet.spells.find((s) => s.index === WILDFIRE);
  try {
    setBossServed(() => true);
    door.spellOnStandIn(fire, null);
    door.spellOnStandIn(wild, null);
    assert.deepEqual(sent, [], 'a strike\'s spell is its blow\'s, rolled with it');
    door.spellOnBoss(fire);
    assert.deepEqual(sent.map((x) => x.sp?.[0]), [sheet.spells.indexOf(fire)], 'a cast goes out named');
    sent.length = 0;
    for (let i = 0; i < 4; i++) {
      t += COURT_ROUND_MS;
      door.standInRound();
    }
    assert.ok(sent.length >= 1 && sent.every((x) => x.rd === 1), `the strike's rounds go out as rounds: ${JSON.stringify(sent)}`);
  } finally {
    setBossServed(null);
  }
});

const DAY = 200;
/** A court of Dagon's Breach over the real Room with `mode`, its game server in this process. */
async function court(mode, o, rolls = seeded(11)) {
  const TT = gateTimes(DAY);
  let clock = TT.openAt + 1000;
  Date.now = () => clock;
  const boss = createBossBlows({ arena2: ARENA2, rolls });
  const save = await characterSave(ARENA2, { name: 'Brakka', level: 10, ...o });
  const ci = CI(77);
  const W = fakeRooms({ now: () => clock, vars: mode ? { BOSS_BLOWS: mode } : {} });
  const F = W.room(gateRoomKey(DAY));
  const asked = [];
  Object.assign(F.room.env, {
    GS_JUDGE_KEY: KEY,
    CHARACTERS: { idFromName: (n) => n, get: (n) => ({ fetch: async (req) => { const m = await req.json(); return new Response(JSON.stringify(m.t === 'rec' && n === ci ? { held: true, seq: 1, rev: REV(1), ...(m.rev === REV(1) ? {} : { save }) } : { ok: true, applied: 1 })); } }) },
    JUDGE: { fetch: async (req) => { const ask = readBossAsk(await req.json()); asked.push(ask); return new Response(JSON.stringify(ask ? await boss.answer(ask) : { ok: false })); } },
  });
  const pose = (x, z) => ({ x: COURT_CENTRE[0] + x, y: 0, z: COURT_CENTRE[2] + z, yaw: 0, pitch: 0 });
  const me = F.connect();
  await F.hello(me, 'peer-0001', pose(0, 3), { charLevel: 10, rc: 1, ci });
  const say = (m) => F.raw(me, JSON.stringify({ t: 'gate', ...m }));
  await say({ k: 'in', lv: 10, bv: GATE_BRAIN_V });
  const f = F.room._fight;
  f.pos = [0, 0];
  f.yaw = 0;
  f.shieldUntil = 0;
  const strike = async (n, r, d, gap, extra = () => ({})) => {
    const p = f.players[me.att.sub];
    const was = p.dealt;
    for (let i = 0; i < n; i++) {
      clock += gap;
      f.shieldUntil = 0;
      await say({ k: 'hit', q: 10 + i, d: typeof d === 'function' ? d(i) : d, r, ...extra(i) });
    }
    return p.dealt - was;
  };
  return { F, f, me, boss, ci, asked, strike, now: () => clock, tick: (ms) => (clock += ms) };
}

test('Dagon\'s Breach over the real Room under BOSS_BLOWS=server: a swing\'s way reaches the game server and is rolled; a mage\'s Wildfire lands its cast and then its rounds as the page\'s rounds come, about what the same page lands under `page`; a page that sends a round every tenth of a second lands one a round (mutants: the terms carried; the round\'s clock)', { skip: NO_DATA }, async () => {
  const realNow = Date.now;
  try {
    await quiet(async () => {
      const c = await court('server', { kind: 'fighter' });
      await c.strike(4, HIT_KINDS.Melee, 0, 2500, () => ({ sw: 2 }));
      assert.ok(c.asked.some((a) => a.blows.some((b) => b.sw === 2)), 'the way reaches the game server');
      // an honest mage: the room lands its cast and each round the game server rolls, through the same caps
      const RND = BOSS_ROUND_MS;
      const book = (await folded({ kind: 'mage', spells: [WILDFIRE] }, 30)).sheet.spells;
      const k = book.findIndex((s) => s.index === WILDFIRE), key = spellKey(book[k]);
      const server = await court('server', { kind: 'mage', spells: [WILDFIRE] });
      Date.now = server.now;
      // a tick past a round's start on the court's round clock
      server.tick(RND - (server.now() % RND) + 10);
      const cast = await server.strike(1, HIT_KINDS.Spell, 0, 0, () => ({ sp: [k, key] }));
      const n0 = server.asked.length;
      const rounds = await server.strike(10, HIT_KINDS.Spell, 0, RND, () => ({ rd: 1 }));
      const rolledBy = server.asked.slice(n0).flatMap((a) => a.blows).filter((b) => b.rd === 1).length;
      assert.equal(cast, 0, 'Wildfire hurts by its rounds alone');
      assert.ok(rounds > 0 && rolledBy === 10, `the server's rounds land: ${rounds}, ${rolledBy} asked`);
      // a cheat sends a round every tenth of a second for ten rounds: no more than the honest page's ten
      const cheat = await court('server', { kind: 'mage', spells: [WILDFIRE] }, seeded(11));
      Date.now = cheat.now;
      cheat.tick(RND - (cheat.now() % RND) + 10);
      await cheat.strike(1, HIT_KINDS.Spell, 0, 0, () => ({ sp: [k, key] }));
      const spam = await cheat.strike(100, HIT_KINDS.Spell, 50_000, RND / 10, () => ({ rd: 1 }));
      const honest = await court('server', { kind: 'mage', spells: [WILDFIRE] }, seeded(11));
      Date.now = honest.now;
      honest.tick(RND - (honest.now() % RND) + 10);
      await honest.strike(1, HIT_KINDS.Spell, 0, 0, () => ({ sp: [k, key] }));
      const steady = await honest.strike(10, HIT_KINDS.Spell, 0, RND, () => ({ rd: 1 }));
      assert.ok(spam <= steady * 1.5 + 1, `a round a round, however often asked: ${spam} against ${steady}`);
      assert.equal((await cheat.strike(3, HIT_KINDS.Spell, 50_000, RND, () => ({ rd: 1, sp: [k, key] }))), 0, 'a frame naming two things is refused');
    });
  } finally {
    Date.now = realNow;
  }
});
