// @ts-check
// The hero's accuracy: the hit chance a foe built against a high-level player gains on its blows at that player
// (systems/heroThreat.js HERO_THREAT, combat/heroAccuracy.js heroAccuracyToHit), carried by the one writer and added
// by both combat cores. A player's blow and a blow between foes gain none.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HERO_THREAT, heroThreat, heroThreatOf } from '../../src/systems/heroThreat.js';
import { heroAccuracyToHit } from '../../src/combat/heroAccuracy.js';
import { progressionScaling } from '../../src/systems/skillSoftcap.js';
import { makeEnemyEntity, applyProgressionScaling } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { calculateSuccessfulHit } from '../../src/combat/formulas.js';
import { pcaaoSuccessfulHit, pcaaoModules } from '../../src/combat/pcaao.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';

const ORC = 7;
/** The highest level the level track pays for, and the accuracy it pays there. */
const TOP_LEVEL = 30;
const TOP_ACCURACY = 40;
/** A roll the hit's dice read every time: a blow lands when its chance is over 50. */
const MIDDLE_ROLL = 0.5;
/** A sweep of chance-to-hit modifiers wide enough to cross either clamp. */
const SWEEP = 400;
/** Every switch of the combat overhaul on, as its menu offers them. */
const OVERHAUL_ON = Object.freeze({
  Enabled: true,
  equipmentDamageEnhanced: true,
  fadingEnchantedItems: true,
  fixedStrengthDamageModifier: true,
  armorHitFormulaRedone: true,
  criticalStrikesIncreaseDamage: true,
  conditionBasedEffectiveness: true,
  softMaterialRequirements: true,
});
const overhaulModules = pcaaoModules(
  (key) => /** @type {Record<string, boolean>} */ (OVERHAUL_ON)[key],
  () => undefined,
);

const stats = () => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 });
const skillsAt = (/** @type {number} */ value) => Object.fromEntries(Array.from({ length: 35 }, (_, index) => [index, value]));
/** A player of `level` with average stats, skills at 40 and no armour. */
const player = (level = TOP_LEVEL) => ({
  isPlayer: true,
  level,
  raceId: 1,
  stats: stats(),
  skills: skillsAt(40),
  career: { weaponArmorShieldsBitfield: 0, abilityFlagsAndSpellPointsBitfield: 0 },
  health: 50,
  maxHealth: 60,
  items: [],
  armorValues: new Array(7).fill(100),
  reflexes: 2,
  biographyAvoidHitMod: 0,
});
/** An orc built at level 12, its hit chance raised by `heroAccuracy` where one is given. */
const orc = (heroAccuracy = 0) => {
  const entity = makeEnemyEntity(ORC, ENEMY_BASICS[ORC], { ...stats(), attackModifierFlags: 0 }, 12, () => 0.5);
  return heroAccuracy > 0 ? Object.assign(entity, { heroAccuracy }) : entity;
};
const alwaysMiddle = () => MIDDLE_ROLL;

/**
 * The least chance-to-hit modifier at which `lands(modifier)` lands on the middle roll, or null if none does.
 * @param {(modifier: number) => boolean} lands
 */
function landingModifier(lands) {
  for (let modifier = -SWEEP; modifier <= SWEEP; modifier++) if (lands(modifier)) return modifier;
  return null;
}

/** The stock core's and the overhaul's landing modifiers for `attacker` striking `target`. */
function landingModifiers(/** @type {any} */ attacker, /** @type {any} */ target) {
  return {
    stock: landingModifier((modifier) => calculateSuccessfulHit(attacker, target, modifier, 3, alwaysMiddle)),
    overhaul: landingModifier((modifier) => pcaaoSuccessfulHit(attacker, target, modifier, 3, alwaysMiddle, overhaulModules)),
  };
}

test('hero accuracy: each level past 10 adds 2 to a foe\'s hit chance, summed to +40 at level 30; Renown adds none', () => {
  assert.equal(HERO_THREAT.level.accuracy * (HERO_THREAT.level.to - HERO_THREAT.level.from), TOP_ACCURACY);
  const byLevel = [[1, 0], [10, 0], [11, 2], [20, 20], [29, 38], [30, 40], [45, 40]];
  for (const [level, accuracy] of byLevel) assert.equal(heroThreat(level, null).accuracy, accuracy, `level ${level}`);
  assert.equal(heroThreat(10, 50).accuracy, 0, 'Renown alone pays no accuracy');
  assert.equal(heroThreat(TOP_LEVEL, 50).accuracy, TOP_ACCURACY, 'and adds none to the level\'s');
});

test('hero accuracy: the scaling hands it on and the writer puts it on the foe; a foe built with no threat carries none', () => {
  const scaling = progressionScaling(null, 0, 0, 0, heroThreat(TOP_LEVEL, null));
  assert.equal(scaling?.heroAccuracy, TOP_ACCURACY);
  const scaled = applyProgressionScaling(orc(), scaling);
  assert.equal(scaled.heroAccuracy, TOP_ACCURACY);
  assert.equal(scaled.progression.hero.accuracy, TOP_ACCURACY, 'recorded beside the damage and the health');

  const placeOnly = progressionScaling(null, 0, 1, 1, null);
  assert.equal(placeOnly?.heroAccuracy, 0);
  assert.equal(Object.hasOwn(applyProgressionScaling(orc(), placeOnly), 'heroAccuracy'), false, 'the place alone adds no accuracy');
  assert.equal(progressionScaling(null, 0, 0, 0, null), null, 'nothing to pay: no scaling');
});

test('hero accuracy: another client\'s foe strikes me at my own accuracy, as it strikes at my own damage', () => {
  _resetForTests();
  setPref('lootRarity', true);
  try {
    const threat = heroThreatOf(player(TOP_LEVEL), { puppet: true });
    assert.deepEqual([threat?.accuracy, threat?.health], [TOP_ACCURACY, 1]);
  } finally {
    _resetForTests();
  }
});

test('hero accuracy: only a foe\'s blow at a player gains it', () => {
  assert.equal(heroAccuracyToHit(orc(TOP_ACCURACY), player()), TOP_ACCURACY);
  assert.equal(heroAccuracyToHit(orc(TOP_ACCURACY), orc()), 0, 'a foe striking a foe');
  assert.equal(heroAccuracyToHit({ ...player(), heroAccuracy: TOP_ACCURACY }, orc()), 0, 'a player\'s blow');
  assert.equal(heroAccuracyToHit(orc(), player()), 0, 'a foe built with no threat');
  assert.equal(heroAccuracyToHit({ isPlayer: false, heroAccuracy: Number.NaN }, player()), 0, 'not a number');
  assert.equal(heroAccuracyToHit(null, player()), 0);
  assert.equal(heroAccuracyToHit(orc(TOP_ACCURACY), null), 0);
});

test('hero accuracy: both combat cores land a foe\'s blow at a player that much more easily, and nothing else', () => {
  const plain = landingModifiers(orc(), player());
  const threatening = landingModifiers(orc(TOP_ACCURACY), player());
  assert.ok(plain.stock !== null && plain.overhaul !== null, 'the sweep crosses the landing point');
  assert.equal(/** @type {number} */ (plain.stock) - /** @type {number} */ (threatening.stock), TOP_ACCURACY, 'the stock core');
  assert.equal(/** @type {number} */ (plain.overhaul) - /** @type {number} */ (threatening.overhaul), TOP_ACCURACY, 'the overhaul');
  assert.deepEqual(landingModifiers(orc(TOP_ACCURACY), orc()), landingModifiers(orc(), orc()), 'a foe striking a foe: unchanged');
  const armedPlayer = { ...player(), heroAccuracy: TOP_ACCURACY };
  assert.deepEqual(landingModifiers(armedPlayer, orc()), landingModifiers(player(), orc()), 'a player\'s blow: unchanged');
});
