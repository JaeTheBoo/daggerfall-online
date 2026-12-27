// The backstab's law (src/combat/backstabLaw.js): on every blow at a foe's back, the bigger of a flat add from the
// Backstabbing skill, tapered past 100 and 200, and a share of the blow's own roll. The bonus joins the roll before a
// critical strike, and it is never a term of the chance to hit.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { backstabBonus, backstabPoints, BACKSTAB_DAMAGE_PER_POINT, BACKSTAB_FULL_SHARE_SKILL, BACKSTAB_ROLL_SHARE, BACKSTAB_SKILL_BANDS } from '../../src/combat/backstabLaw.js';
import { calculateAttackDamage } from '../../src/combat/formulas.js';
import { pcaaoAttackDamage, pcaaoModules } from '../../src/combat/pcaao.js';
import { WEAPONS, WEAPON_MATERIALS } from '../../src/characters/weapons.js';

/** A seeded stream of rolls in [0, 1), the same for each fresh call. */
const seeded = (seed) => () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let x = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x;
  return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
};

/** A roll so small that its share never beats the flat damage of the skills the tests read. */
const LIGHT_ROLL = 0.5;

test('backstab law: on a light blow 0.8 a point, half a point past 100 and a quarter past 200, with no ceiling', () => {
  assert.equal(BACKSTAB_DAMAGE_PER_POINT, 0.8);
  assert.deepEqual(BACKSTAB_SKILL_BANDS.map((band) => [band.from, band.share]), [[0, 1], [100, 0.5], [200, 0.25]]);
  const bonuses = [0, 1, 25, 100, 150, 200, 300, 345, 1000].map((skill) => backstabBonus(skill, LIGHT_ROLL));
  assert.deepEqual(bonuses, [0, 1, 20, 80, 100, 120, 140, 149, 280]);
  assert.equal(backstabPoints(250), 162.5);
  for (const bad of [-5, NaN, Infinity, undefined, null]) assert.equal(backstabBonus(/** @type {any} */ (bad), 200), 0, String(bad));
  for (let skill = 1; skill <= 400; skill++) assert.ok(backstabPoints(skill) > backstabPoints(skill - 1), `rises at ${skill}`);
});

test('backstab law: on a heavy blow 1.5 times the roll, whole at 100 and in part below it', () => {
  assert.deepEqual([BACKSTAB_ROLL_SHARE, BACKSTAB_FULL_SHARE_SKILL], [1.5, 100]);
  const heavy = [0, 1, 10, 50, 99, 100, 200, 300].map((skill) => backstabBonus(skill, 200));
  assert.deepEqual(heavy, [0, 3, 30, 150, 297, 300, 300, 300], 'each point to 100 brings a hundredth of the share, and none past it');
  assert.equal(backstabBonus(1000, 100), 280, 'the flat damage of a high skill still beats a light roll\'s share');
});

test('backstab law: a backstab adds the bigger of the two, and never less for more skill or a heavier roll', () => {
  // at 300 the flat damage is 140, which a roll of 94 passes
  assert.deepEqual([90, 93, 94, 100].map((roll) => backstabBonus(300, roll)), [140, 140, 141, 150]);
  for (const roll of [1, 40, 54, 120, 400]) {
    for (let skill = 1; skill <= 400; skill++) {
      const bonus = backstabBonus(skill, roll);
      assert.ok(bonus >= backstabBonus(skill - 1, roll), `skill ${skill} at a roll of ${roll}`);
      assert.ok(bonus >= backstabBonus(skill, roll - 1), `a roll of ${roll} at skill ${skill}`);
      assert.ok(bonus >= Math.round(backstabPoints(skill) * BACKSTAB_DAMAGE_PER_POINT), `never under the flat damage: ${skill}, ${roll}`);
    }
  }
});

test('backstab law: a blow that rolled nothing takes no bonus', () => {
  for (const roll of [0, -4, NaN, Infinity, undefined, null]) assert.equal(backstabBonus(100, /** @type {any} */ (roll)), 0, String(roll));
});

const ALL_ON = { Enabled: true, equipmentDamageEnhanced: false, fadingEnchantedItems: false, fixedStrengthDamageModifier: true, armorHitFormulaRedone: true, criticalStrikesIncreaseDamage: true, conditionBasedEffectiveness: false, softMaterialRequirements: true };
const MODULES = pcaaoModules((key) => ALL_ON[key], () => undefined);
const stats = { strength: 60, intelligence: 50, willpower: 50, agility: 60, endurance: 50, personality: 50, speed: 50, luck: 50 };
const player = () => ({ isPlayer: true, level: 10, raceId: 1, stats: { ...stats }, skills: Object.fromEntries(Array.from({ length: 35 }, (_, i) => [i, 40])), career: { weaponArmorShieldsBitfield: 0 } });
const foe = () => ({ isPlayer: false, isClass: false, careerIndex: 0, level: 5, armor: 0, skills: 30, minMetalToHit: -1, stats: { strength: 50, agility: 50, luck: 50 } });
const dagger = () => ({ group: 'Weapons', templateIndex: WEAPONS.Dagger, material: WEAPON_MATERIALS.Steel, flags: 0, maxCondition: 100, currentCondition: 100 });

/** 400 seeded blows through a core, each roll `damageMod` heavier: which landed, and each blow's notes. */
function blows(core, backstabSkill, damageMod = 0) {
  const out = [];
  for (let i = 0; i < 400; i++) {
    const notes = { hit: false, critical: false, backstab: false };
    const rolls = seeded(i + 1);
    const damage = core === 'overhaul'
      ? pcaaoAttackDamage(player(), foe(), { weapon: dagger(), backstabSkill, damageMod, rolls, dfRand: () => 0, modules: MODULES, notes })
      : calculateAttackDamage(player(), foe(), { weapon: dagger(), backstabSkill, damageMod, rolls, dfRand: () => 0 });
    out.push({ damage, notes });
  }
  return out;
}

test('backstab law: the overhaul\'s core lands the same blows with it or without, each one 80 heavier before its critical strike', () => {
  const plain = blows('overhaul', 0);
  const backed = blows('overhaul', 100);
  assert.deepEqual(backed.map((blow) => blow.notes.hit), plain.map((blow) => blow.notes.hit), 'no term of the chance to hit');
  const hits = backed.filter((blow) => blow.notes.hit && blow.notes.rolled > 0);
  assert.ok(hits.length > 50 && hits.length < 400, `a fair share lands: ${hits.length}`);
  assert.ok(hits.some((blow) => blow.notes.critical), 'some are critical strikes');
  backed.forEach((blow, i) => {
    if (!(blow.notes.hit && blow.notes.rolled > 0)) return assert.equal(blow.notes.backstab, false, 'a blow that rolled nothing takes no backstab');
    assert.equal(blow.notes.rolled, plain[i].notes.rolled, 'the roll is noted before the backstab joins it');
    assert.deepEqual(blow.notes.steps[0], ['backstab', 80], 'the first step after the roll');
    const critical = blow.notes.steps.find(([name]) => name === 'critical');
    if (blow.notes.critical) assert.ok(critical && critical[1] > 0, 'the critical strike multiplies the roll with the bonus in it');
  });
});

test('backstab law: the stock core lands the same blows with it or without, each one 80 heavier', () => {
  const plain = blows('stock', 0);
  const backed = blows('stock', 100);
  let landed = 0;
  backed.forEach((blow, i) => {
    assert.equal(blow.damage > 0, plain[i].damage > 0, `blow ${i}: no term of the chance to hit`);
    if (plain[i].damage > 0) {
      landed++;
      assert.equal(blow.damage, plain[i].damage + 80, `blow ${i}`);
    }
  });
  assert.ok(landed > 50, `a fair share lands: ${landed}`);
});

test('backstab law: a heavy blow takes 1.5 times its own roll in both cores, and its critical strike multiplies the sum', () => {
  const HEAVY = 200;
  const hits = blows('overhaul', 100, HEAVY).filter((blow) => blow.notes.hit && blow.notes.rolled > 0);
  assert.ok(hits.some((blow) => blow.notes.critical) && hits.some((blow) => !blow.notes.critical), 'critical strikes and plain hits');
  for (const { notes } of hits) {
    assert.ok(notes.rolled > HEAVY, `a heavy roll: ${notes.rolled}`);
    const bonus = Math.round(notes.rolled * 1.5);
    assert.deepEqual(notes.steps[0], ['backstab', bonus]);
    const critical = notes.steps.find(([name]) => name === 'critical');
    // Critical Strike 40: x1.4 on the roll and the bonus together
    if (notes.critical) assert.ok(Math.abs(critical[1] - (notes.rolled + bonus) * 0.4) <= 1, `the critical strike's ${critical[1]} on ${notes.rolled} + ${bonus}`);
  }
  const plain = blows('stock', 0, HEAVY);
  const landed = blows('stock', 100, HEAVY).filter((blow, i) => {
    if (plain[i].damage > 0) assert.equal(blow.damage, plain[i].damage + Math.round(plain[i].damage * 1.5), `blow ${i}`);
    return blow.damage > 0;
  });
  assert.ok(landed.length > 50, `a fair share lands: ${landed.length}`);
});
