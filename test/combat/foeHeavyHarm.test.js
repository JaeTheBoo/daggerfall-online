// How a foe's scale weighs its heavy harm at a player (src/combat/foeHeavyHarm.js): the part of a blow's roll past the
// first 30 points, and a spell. Both take four tenths of the scale and never less than their own roll, by either
// damage core, on the page's roll and on the game server's. In the overhaul's core a critical strike is in the roll.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HEAVY_ROLL_FROM, HEAVY_SCALE_SHARE, foeHeavyRoll, heavyScaleKept } from '../../src/combat/foeHeavyHarm.js';
import { calculateAttackDamage, foeDamageScaled, registerAttackResolutionListener } from '../../src/combat/formulas.js';
import { pcaaoAttackDamage, pcaaoModules } from '../../src/combat/pcaao.js';
import { applySpell, casterDamageScaled } from '../../src/systems/effects.js';
import { rollAtSeat } from '../../game-server/src/seatRolls.js';

const STATS = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };
const player = () => ({
  isPlayer: true, level: 30, stats: { ...STATS }, skills: new Array(35).fill(30), career: {}, items: [], activeEffects: [],
  armorValues: new Array(7).fill(100), reflexes: 2, health: 1200, maxHealth: 1200,
});
/** A monster whose one attack always rolls `roll`, at `damageScale`. */
const foeOf = (roll, damageScale = 1) => ({
  isPlayer: false, isClass: false, level: 20, stats: { ...STATS }, skills: 120, career: {}, items: [], activeEffects: [], armorValues: new Array(7).fill(50),
  basics: { minDamage: roll, maxDamage: roll }, health: 500, maxHealth: 500, ...(damageScale === 1 ? {} : { damageScale }),
});
/** Dice that land the blow and never come up a critical strike. */
const landing = () => ({ rolls: () => 0.5, dfRand: () => 0 });
/** What the stock core's blow of `foe` at `target` lands, and the notes it was reported with. */
function blowOf(foe, target) {
  let heard = null;
  registerAttackResolutionListener('test:heavy', (resolution) => { heard = resolution; });
  try {
    return { damage: calculateAttackDamage(foe, target, landing()), heard };
  } finally {
    registerAttackResolutionListener('test:heavy', null);
  }
}

test('heavy harm: the scale a heavy point keeps is four tenths, never under the point itself', () => {
  assert.deepEqual([HEAVY_ROLL_FROM, HEAVY_SCALE_SHARE], [30, 0.4]);
  assert.equal(heavyScaleKept({ damageScale: 10 }), 0.4);
  assert.equal(heavyScaleKept({ damageScale: 2 }), 0.5, 'x2 by a half: the point as rolled');
  for (const plain of [{}, { damageScale: 1 }, { damageScale: 0.5 }, null]) assert.equal(heavyScaleKept(plain), 1);
  assert.equal(heavyScaleKept({ damageScale: 1, damageScaleHeldOut: 10 }), 0.4, 'a scale held out of the roll is the one read');
});

test('heavy harm: only a foe at a player is cut, and only past the first 30 points', () => {
  const lich = { damageScale: 10 };
  assert.equal(foeHeavyRoll(lich, player(), 30), 30);
  assert.equal(foeHeavyRoll(lich, player(), 100), 30 + 28);
  assert.equal(foeHeavyRoll({}, player(), 100), 100, 'a foe with no scale strikes as it always did');
  assert.equal(foeHeavyRoll(lich, { isPlayer: false }, 100), 100, 'a companion or another foe takes it whole');
  assert.equal(foeHeavyRoll({ isPlayer: true, damageScale: 10 }, player(), 100), 100, 'a duel is untouched');
});

test('heavy harm: a great roll by the stock core lands its first 30 points at the whole scale and the rest at a share', () => {
  const { damage, heard } = blowOf(foeOf(100, 10), player());
  assert.equal(damage, (30 + 70 * 0.4) * 10);
  assert.equal(heard.rolled, 100, 'the log keeps the roll as it was');
  assert.deepEqual(heard.steps.filter(([name]) => name === 'heavyRoll' || name === 'scale'), [['heavyRoll', -42], ['scale', 580 - 58]]);
  assert.equal(blowOf(foeOf(20, 10), player()).damage, 200, 'an ordinary roll is untouched');
  assert.equal(blowOf(foeOf(100, 2), player()).damage, 30 * 2 + 70, 'a small scale never cuts the roll itself');
  assert.equal(blowOf(foeOf(100), player()).damage, 100);
});

test('heavy harm: the overhaul’s core cuts the same roll, ahead of its armour', () => {
  const modules = pcaaoModules(() => false, () => undefined);
  const rolled = (foe) => {
    const notes = {};
    const damage = pcaaoAttackDamage(foe, player(), { ...landing(), modules, notes });
    return { damage, notes };
  };
  const heavy = rolled(foeOf(100, 10));
  assert.ok(heavy.notes.rolled >= 100);
  const cut = heavy.notes.steps.find(([name]) => name === 'heavyRoll');
  assert.equal(cut[1], -Math.round((heavy.notes.rolled - 30) * 0.6));
  assert.ok(!rolled(foeOf(100)).notes.steps?.some(([name]) => name === 'heavyRoll'), 'and none without a scale');
});

test('heavy harm: a critical strike counts in the heavy part, so it never doubles what the cut left', () => {
  const switches = { Enabled: true, armorHitFormulaRedone: true, criticalStrikesIncreaseDamage: true };
  const modules = pcaaoModules((name) => switches[name], () => undefined);
  const undodging = { ...player(), skills: new Array(35).fill(0) };
  /** One critical blow that lands, by the overhaul's core: what it did, and its steps by name. */
  const criticalOf = (foe) => {
    const notes = {};
    const damage = pcaaoAttackDamage(foe, undodging, { rolls: () => 0.01, dfRand: () => 0, modules, notes });
    assert.ok(notes.critical && notes.hit, 'the dice strike a critical that lands');
    return { damage, rolled: notes.rolled, steps: Object.fromEntries(notes.steps ?? []), order: (notes.steps ?? []).map(([name]) => name) };
  };
  const heavy = criticalOf(foeOf(40, 10));
  const whole = heavy.rolled + heavy.steps.critical;
  assert.ok(whole > 80, 'the critical more than doubles the roll of 40');
  assert.equal(heavy.damage, 30 + Math.round((whole - 30) * 0.4), 'the cut weighs the whole hit');
  assert.ok(heavy.order.indexOf('critical') < heavy.order.indexOf('heavyRoll'), 'and the log names the critical first');
  const passed = criticalOf(foeOf(20, 10));
  assert.ok(passed.rolled <= 30 && passed.damage < passed.rolled + passed.steps.critical, 'a roll under 30 whose critical passes it is cut too');
  const light = criticalOf(foeOf(8, 10));
  assert.equal(light.damage, light.rolled + light.steps.critical, 'an ordinary critical under 30 is untouched');
  const plain = criticalOf(foeOf(40));
  assert.equal(plain.damage, plain.rolled + plain.steps.critical, 'and so is a foe with no scale');
});

test('heavy harm: the game server’s roll holds the scale out and still cuts by it, so the struck page lands the same blow', () => {
  const foe = foeOf(100, 10);
  const seat = { sheet: player() };
  const rolled = rollAtSeat(foe, seat, () => calculateAttackDamage(foe, seat.sheet, landing()));
  assert.equal(rolled, 58, 'the roll, its heavy part cut, before any scale');
  assert.equal(foeDamageScaled(foe, rolled), blowOf(foeOf(100, 10), player()).damage);
  assert.deepEqual([foe.damageScale, 'damageScaleHeldOut' in foe], [10, false], 'and the foe is left as it was');
});

test('heavy harm: a spell takes a share of the scale at a player and the whole at any other', () => {
  const me = player();
  assert.equal(casterDamageScaled(50, { damageScale: 14.56 }, me), Math.round(50 * 14.56 * 0.4));
  assert.equal(casterDamageScaled(50, { damageScale: 2.3 }, me), 50, 'never less than its own magnitude');
  assert.equal(casterDamageScaled(50, { damageScale: 0.5 }, me), 25, 'a weakened caster stays weakened');
  assert.equal(casterDamageScaled(50, { damageScale: 14.56 }, { isPlayer: false }), Math.round(50 * 14.56));
  assert.equal(casterDamageScaled(1, { damageScale: 0.1 }, me), 1);
  const shock = { element: 2, rangeType: 0, effects: [{ type: 4, subType: 0, magnitudeBaseLow: 50, magnitudeBaseHigh: 50, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }] };
  let took = 0;
  applySpell(shock, 5, me, { hurt: (n) => { took += n; } }, () => 0.5, { entity: { level: 5, damageScale: 10 } });
  assert.equal(took, 200, 'through the spell’s own landing');
});
