// Fortify Attribute past 100. Its magnitude is priced by what it gives at the caster's level (spellcost.js
// fortifyMagnitudeGold), so a level-33 caster no longer buys 33 times a level-1 caster's Fortify for the same magicka.
// And of the Fortify spells on one stat, only the strongest counts (statMods.js isSpellFortify): a potion, a dish, a
// shared feast and a worn item's effect still add on top.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  effectCost,
  calculateCastCost,
  fortifyMagnitudeGold,
  FORTIFY_GOLD_PER_POINT,
  FORTIFY_STEEP_FROM,
} from '../../src/systems/spellcost.js';
import { editedEffectCost } from '../../src/systems/spell/spellMaker.js';
import { applySpell, tickActiveEffects } from '../../src/systems/effects.js';
import { liveStatTotal, isSpellFortify } from '../../src/systems/statMods.js';
import { ENTRY_WORDS } from '../../src/ui/hud/statusTips.js';
import { DISHES, dishSpell } from '../../src/net/recipeLaw.js';
import { feedEffect, isFeastRecord } from '../../src/systems/cookItems.js';
import { allyCastSpell } from '../../src/systems/allyCast.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
// spells.js before seatMagic.js: the game server loads them in that order, and the other way round meets their cycle
import { ROUND_MS } from '../../game-server/src/spells.js';
import { SeatMagic } from '../../game-server/src/seatMagic.js';

const STRENGTH = 0;
const LUCK = 7;
const rolls = () => 0.99;

/**
 * A Fortify Attribute effect record (classic type 9) with its settings.
 * @param {number} subType the attribute, 0 Strength .. 7 Luck
 * @param {{ base?: number[], plus?: number[], perLevel?: number, rounds?: number }} [settings]
 */
const fortify = (subType, { base = [10, 10], plus = [0, 0], perLevel = 1, rounds = 10 } = {}) => ({
  type: 9,
  subType,
  durationBase: rounds,
  durationMod: 0,
  durationPerLevel: 1,
  chanceBase: 0,
  chanceMod: 0,
  chancePerLevel: 1,
  magnitudeBaseLow: base[0],
  magnitudeBaseHigh: base[1],
  magnitudeLevelBase: plus[0],
  magnitudeLevelHigh: plus[1],
  magnitudePerLevel: perLevel,
});
/** A self-cast spell of the given effects. */
const selfSpell = (name, ...effects) => ({ name, element: 4, rangeType: 0, effects });
/** The gold the cheapest duration of the fortify() records above costs: 28 a round of its 10, DFU's DurationCosts. */
const DURATION_GOLD = 28 * 10;
/** A caster with every magic school at `school` and the given level. */
const caster = (level, school = 100, extra = {}) => ({ isPlayer: true, level, skills: new Array(35).fill(school), ...extra });
/** A character to fortify: Strength 50, nothing standing. */
const body = () => ({ stats: { strength: 50, endurance: 50, willpower: 50, luck: 50 }, career: {}, health: 30, maxHealth: 40, level: 10 });

test('fortify price: a Fortify with no per-level part costs what DFU charges, at every level', () => {
  const flat = fortify(STRENGTH, { base: [100, 100] });
  for (const level of [1, 10, 33, 60]) {
    assert.equal(effectCost(flat, () => 100, { online: false, casterLevel: level }).gold, DURATION_GOLD + 40 * 100, `level ${level}`);
  }
});

test('fortify price: the per-level part is priced at the level it is cast at, and past 100 points each point costs more', () => {
  // the live report's kind of spell: base 1-100, plus 1-100 every level - an average +1,700 at level 33
  assert.equal(fortifyMagnitudeGold(50, 50, 1, 1), FORTIFY_GOLD_PER_POINT * 100);
  assert.equal(fortifyMagnitudeGold(50, 50, 1, 33), FORTIFY_GOLD_PER_POINT * 1700 + 1600 * 1600);
  assert.equal(fortifyMagnitudeGold(50, 50, 2, 33), FORTIFY_GOLD_PER_POINT * 850 + 750 * 750, 'one step every two levels');
  // DFU priced it the same at both levels: 40 * 50 + 120 * 50
  const wide = fortify(STRENGTH, { base: [1, 100], plus: [1, 100] });
  const at = (level) => effectCost(wide, () => 100, { online: false, casterLevel: level });
  assert.ok(at(33).sp > 600 * at(1).sp, `level 33 ${at(33).sp} sp, level 1 ${at(1).sp} sp`);
  // the square: each point past FORTIFY_STEEP_FROM costs more than the one before it
  assert.equal(fortifyMagnitudeGold(150, 0, 1, 1), 40 * 150 + 50 * 50);
  let lastStep = 0;
  for (let points = FORTIFY_STEEP_FROM; points < FORTIFY_STEEP_FROM + 50; points++) {
    const step = fortifyMagnitudeGold(points + 1, 0, 1, 1) - fortifyMagnitudeGold(points, 0, 1, 1);
    assert.ok(step > lastStep, `point ${points + 1}`);
    lastStep = step;
  }
});

test('fortify price: a cast, the spell maker and a mentor are priced at the casting level; other effects do not move with it', () => {
  const wide = fortify(STRENGTH, { base: [1, 100], plus: [1, 100] });
  const spell = selfSpell('Might', wide);
  assert.equal(calculateCastCost(spell, caster(33), { online: false }).gold, DURATION_GOLD + fortifyMagnitudeGold(50, 50, 1, 33));
  assert.equal(calculateCastCost(spell, caster(1), { online: false }).gold, DURATION_GOLD + fortifyMagnitudeGold(50, 50, 1, 1));
  const mentoring = caster(33, 100, { _mentor: { level: 10 } });
  assert.equal(calculateCastCost(spell, mentoring, { online: false }).gold, DURATION_GOLD + fortifyMagnitudeGold(50, 50, 1, 10), 'a mentor casts at the mentored level');
  const { type, subType, ...settings } = wide;
  assert.deepEqual(editedEffectCost({ type, subType, settings }, caster(33)), effectCost(wide, () => 100, { casterLevel: 33 }));
  // a Damage Health with a per-level part keeps DFU's level-1 price
  const harm = { type: 4, subType: 0, magnitudeBaseLow: 5, magnitudeBaseHigh: 15, magnitudeLevelBase: 6, magnitudeLevelHigh: 6, magnitudePerLevel: 1 };
  const harmSpell = { name: 'Harm', element: 0, rangeType: 2, effects: [harm] };
  assert.deepEqual(calculateCastCost(harmSpell, caster(33)), calculateCastCost(harmSpell, caster(1)));
});

test('fortify stacking: of the Fortify spells on one stat the strongest alone counts, and the next counts when it ends', () => {
  const t = body();
  const self = { entity: t };
  applySpell(selfSpell('Bull', fortify(STRENGTH, { base: [30, 30], rounds: 2 })), 1, t, {}, rolls, self);
  applySpell(selfSpell('Ox', fortify(STRENGTH, { base: [10, 10], rounds: 6 })), 1, t, {}, rolls, self);
  applySpell(selfSpell('Clover', fortify(LUCK, { base: [7, 7] })), 1, t, {}, rolls, self);
  assert.equal(t.activeEffects.filter(isSpellFortify).length, 3);
  assert.equal(liveStatTotal(t, 'strength'), 80, '50 and the 30 alone, never 30 + 10');
  assert.equal(liveStatTotal(t, 'luck'), 57, 'another stat\'s Fortify is its own');
  const [bull, ox] = t.activeEffects;
  assert.equal(ENTRY_WORDS.fortifyAttribute(bull, t), 'Raises Strength by 30.');
  assert.equal(
    ENTRY_WORDS.fortifyAttribute(ox, t),
    'Raises Strength by 10. It counts when the stronger Fortify spell on this attribute ends.',
  );
  tickActiveEffects(t, {}, rolls);
  tickActiveEffects(t, {}, rolls);
  assert.ok(!t.activeEffects.includes(bull), 'the 30 has ended');
  assert.equal(liveStatTotal(t, 'strength'), 60, 'the 10 counts now');
  assert.equal(ENTRY_WORDS.fortifyAttribute(ox, t), 'Raises Strength by 10.');
  // a party mate's Fortify is a spell too: the stronger of it and mine counts
  applySpell(selfSpell('Gift', fortify(STRENGTH, { base: [25, 25] })), 1, t, {}, rolls, null, { allyCast: true });
  assert.equal(liveStatTotal(t, 'strength'), 75);
});

test('fortify stacking: a potion, a dish and a worn item\'s Fortify add on top of the strongest spell', () => {
  const t = body();
  applySpell(selfSpell('Bull', fortify(STRENGTH, { base: [30, 30] })), 1, t, {}, rolls, { entity: t });
  // a bottle lands with no caster, as the page's drinkPotion and the server's bottle land one
  applySpell(selfSpell('Potion of Strength', fortify(STRENGTH, { base: [12, 12] })), 1, t, {}, rolls, null, { bypassSavingThrows: true, bypassChance: true });
  const hearth = DISHES.find((d) => d.effect.party === true && d.effect.stats?.strength > 0);
  assert.ok(hearth, 'a party dish that raises Strength');
  assert.ok(feedEffect(t, hearth, null, rolls).length > 0, 'the dish is eaten');
  t.activeEffects.push({ kind: 'fortifyAttribute', stat: 'strength', magnitude: 4, settingsKey: 'worn', bundleSelfCast: true, bundleType: 'HeldMagicItem' });
  const strengthOfDish = hearth.effect.stats.strength;
  assert.equal(liveStatTotal(t, 'strength'), 50 + 30 + 12 + strengthOfDish + 4);
  assert.deepEqual(
    t.activeEffects.filter((a) => a.stat === 'strength').map(isSpellFortify),
    [true, false, false, false],
    'the spell alone is a Fortify spell',
  );
});

test('fortify stacking: a party feast shared adds as a dish on the page and on the game server; a look-alike is a spell', () => {
  const hearth = DISHES.find((d) => d.effect.party === true && d.effect.stats?.strength > 0);
  const feast = dishSpell(hearth, null);
  assert.ok(isFeastRecord(allyCastSpell(feast)));
  const lookAlike = { ...feast, effects: feast.effects.map((e) => ({ ...e, magnitudeBaseLow: 40, magnitudeBaseHigh: 40 })) };
  const strengthOfDish = hearth.effect.stats.strength;

  // the page's door (scenes/hostMagic.js applySpellToPlayer), as a mate's gift lands there
  const player = { ...body(), isPlayer: true, maxMagicka: 100, magicka: 100, skills: new Array(40).fill(50), skillUses: new Array(40).fill(0), activeEffects: [] };
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({}), destroyBillboardBatch() {} },
    audio: { playOneShot() {}, playOneShotId() {}, play3d() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => [16, 16], getScale: () => [0, 0] }),
    uploadRecord() {},
    uploadRecordFrame() {},
    collider: { raycast: () => Infinity },
    playerEntity: player,
    playerSinks: { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {}, say() {} },
    say() {},
    surfacePlayer() {},
    foes: () => [],
    foeSinks: () => ({ hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} }),
    absorbCtx: () => ({ inside: true, day: false }),
    rolls,
  });
  applySpell(selfSpell('Bull', fortify(STRENGTH, { base: [30, 30] })), 1, player, {}, rolls, { entity: player });
  magic.applySpellToPlayer(allyCastSpell(feast), 10, null, { allyCast: true });
  assert.equal(liveStatTotal(player, 'strength'), 50 + 30 + strengthOfDish, 'the feast adds on the page');
  magic.applySpellToPlayer(allyCastSpell(lookAlike), 10, null, { allyCast: true });
  assert.equal(liveStatTotal(player, 'strength'), 50 + 40 + strengthOfDish, 'the look-alike is a spell: its 40 outranks the 30');

  // the game server's door (seatMagic.js selfCast, a mate's gift)
  const sheet = { ...body(), skills: new Array(35).fill(50), activeEffects: [] };
  const seat = { account: 'acct', ci: 'r1', name: 'Ann', sheet, events: { carry: {} }, send() {} };
  const room = new SeatMagic({ rolls, std: () => new Map(), openedOf: () => 0, vitals: null, roundMs: ROUND_MS });
  room.selfCast(seat, selfSpell('Bull', fortify(STRENGTH, { base: [30, 30] })), 10, 0);
  room.selfCast(seat, feast, 10, 0, true);
  const onTarget = room.targetOf(seat).activeEffects.filter((/** @type {any} */ a) => a.stat === 'strength');
  assert.deepEqual(onTarget.map((/** @type {any} */ a) => [a.magnitude, isSpellFortify(a)]), [[30, true], [strengthOfDish, false]]);
  assert.equal(liveStatTotal(sheet, 'strength'), 50 + 30 + strengthOfDish, 'the sheet every roll reads');
});
