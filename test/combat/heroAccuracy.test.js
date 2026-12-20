// @ts-check
// The hero's accuracy: a foe built against a high-level player misses that player a share less often
// (systems/heroThreat.js HERO_THREAT, combat/heroAccuracy.js hitChanceWithHeroAccuracy), carried by the one writer and
// cut after the clamp by both combat cores. A player's blow and a blow between foes keep their chance.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { HERO_THREAT, heroThreat, heroThreatOf } from '../../src/systems/heroThreat.js';
import { hitChanceWithHeroAccuracy } from '../../src/combat/heroAccuracy.js';
import { progressionScaling } from '../../src/systems/skillSoftcap.js';
import { makeEnemyEntity, applyProgressionScaling } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { calculateSuccessfulHit } from '../../src/combat/formulas.js';
import { pcaaoSuccessfulHit, pcaaoModules } from '../../src/combat/pcaao.js';
import { setPref, _resetForTests } from '../../src/systems/uiPrefs.js';
import { SKILLS } from '../../src/systems/skills.js';

const ORC = 7;
/** The highest level the level track pays for, and the percent of the misses it cuts there. */
const TOP_LEVEL = 30;
const TOP_MISS_CUT = 30;
/** Both cores' clamp on a hit chance. */
const LEAST_HIT_CHANCE = 3;
const MOST_HIT_CHANCE = 97;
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
/** A player of `level` with average stats, skills at 40 and no armour. It has no Dodging, which rolls after the cut
 *  (combat/dodgeRoll.js), so a landing point is the cut's alone. */
const player = (level = TOP_LEVEL) => ({
  isPlayer: true,
  level,
  raceId: 1,
  stats: stats(),
  skills: { ...skillsAt(40), [SKILLS.Dodging]: 0 },
  career: { weaponArmorShieldsBitfield: 0, abilityFlagsAndSpellPointsBitfield: 0 },
  health: 50,
  maxHealth: 60,
  items: [],
  armorValues: new Array(7).fill(100),
  reflexes: 2,
  biographyAvoidHitMod: 0,
});
/** An orc built at level 12, cutting its misses by `heroMissCut` percent where one is given. */
const orc = (heroMissCut = 0) => {
  const entity = makeEnemyEntity(ORC, ENEMY_BASICS[ORC], { ...stats(), attackModifierFlags: 0 }, 12, () => 0.5);
  return heroMissCut > 0 ? Object.assign(entity, { heroMissCut }) : entity;
};

/** The law, written out: a clamped hit chance whose miss chance loses `TOP_MISS_CUT` percent, never past the cap. */
const cutHitChance = (/** @type {number} */ hitChance) => Math.min(MOST_HIT_CHANCE, 100 - ((100 - hitChance) * (100 - TOP_MISS_CUT)) / 100);
const clampedHitChance = (/** @type {number} */ hitChance) => Math.max(LEAST_HIT_CHANCE, Math.min(MOST_HIT_CHANCE, hitChance));

/** Every roll of the cores' dice answers `face`: a blow lands when its chance is over `face`. */
const rollingFace = (/** @type {number} */ face) => () => (face + 0.5) / 100;

/**
 * The least chance-to-hit modifier at which `lands(modifier)` holds, or null if none in the sweep does.
 * @param {(modifier: number) => boolean} lands
 */
function landingModifier(lands) {
  for (let modifier = -SWEEP; modifier <= SWEEP; modifier++) if (lands(modifier)) return modifier;
  return null;
}

/** The stock core's and the overhaul's landing modifiers for `attacker` striking `target`, every die on `face`. */
function landingModifiers(/** @type {any} */ attacker, /** @type {any} */ target, /** @type {number} */ face) {
  const rolls = rollingFace(face);
  return {
    stock: landingModifier((modifier) => calculateSuccessfulHit(attacker, target, modifier, 3, rolls)),
    overhaul: landingModifier((modifier) => pcaaoSuccessfulHit(attacker, target, modifier, 3, rolls, overhaulModules)),
  };
}

/**
 * Where a cut foe should land on `face`, from where its plain twin lands: the plain sum's offset from the modifier,
 * found from the plain landing point, then clamped and cut by the law.
 * @param {number} plainLanding @param {number} face
 */
function cutLandingFromPlain(plainLanding, face) {
  const offset = face + 1 - plainLanding;
  return landingModifier((modifier) => cutHitChance(clampedHitChance(modifier + offset)) > face);
}

test('hero accuracy: each level past 10 cuts 1.5% of a foe\'s misses at the player, summed to 30% at level 30; Renown cuts none', () => {
  assert.equal(HERO_THREAT.level.missCut * (HERO_THREAT.level.to - HERO_THREAT.level.from), TOP_MISS_CUT);
  const byLevel = [[1, 0], [10, 0], [11, 1.5], [20, 15], [29, 28.5], [30, 30], [45, 30]];
  for (const [level, missCut] of byLevel) assert.equal(heroThreat(level, null).missCut, missCut, `level ${level}`);
  assert.equal(heroThreat(10, 50).missCut, 0, 'Renown alone cuts nothing');
  assert.equal(heroThreat(TOP_LEVEL, 50).missCut, TOP_MISS_CUT, 'and adds nothing to the level\'s');
});

test('hero accuracy: the scaling hands it on and the writer puts it on the foe; a foe built with no threat carries none', () => {
  const scaling = progressionScaling(null, 0, 0, 0, heroThreat(TOP_LEVEL, null));
  assert.equal(scaling?.heroMissCut, TOP_MISS_CUT);
  const scaled = applyProgressionScaling(orc(), scaling);
  assert.equal(scaled.heroMissCut, TOP_MISS_CUT);
  assert.equal(scaled.progression.hero.missCut, TOP_MISS_CUT, 'recorded beside the damage and the health');

  const placeOnly = progressionScaling(null, 0, 1, 1, null);
  assert.equal(placeOnly?.heroMissCut, 0);
  assert.equal(Object.hasOwn(applyProgressionScaling(orc(), placeOnly), 'heroMissCut'), false, 'the place alone cuts nothing');
  assert.equal(progressionScaling(null, 0, 0, 0, null), null, 'nothing to pay: no scaling');
});

test('hero accuracy: another client\'s foe strikes me at my own miss cut, as it strikes at my own damage', () => {
  _resetForTests();
  setPref('lootRarity', true);
  try {
    const threat = heroThreatOf(player(TOP_LEVEL), { puppet: true });
    assert.deepEqual([threat?.missCut, threat?.health], [TOP_MISS_CUT, 1]);
  } finally {
    _resetForTests();
  }
});

test('hero accuracy: a foe\'s blow at a player misses that share less often, under the cap, and a likelier blow stays likelier', () => {
  const cut = (/** @type {number} */ hitChance) => hitChanceWithHeroAccuracy(orc(TOP_MISS_CUT), player(), hitChance, MOST_HIT_CHANCE);
  assert.equal(cut(50), 65, 'half its blows missed; now 35 in 100 do');
  assert.equal(cut(80), 86);
  assert.ok(Math.abs(cut(LEAST_HIT_CHANCE) - 32.1) < 1e-9, 'the floor\'s 97 misses lose 29.1 of them');
  assert.equal(cut(96), MOST_HIT_CHANCE, 'never past the cap');
  assert.equal(cut(MOST_HIT_CHANCE), MOST_HIT_CHANCE, 'a blow at the cap still misses 3 in 100');
  const chances = [LEAST_HIT_CHANCE, 20, 40, 60, 80].map(cut);
  assert.ok(chances.every((chance, index) => index === 0 || chance > chances[index - 1]), 'the cut keeps the order of the chances');
  assert.equal(hitChanceWithHeroAccuracy({ isPlayer: false, heroMissCut: 250 }, player(), 50, MOST_HIT_CHANCE), MOST_HIT_CHANCE, 'a cut past the whole miss stops at the cap');
});

test('hero accuracy: only a foe\'s blow at a player is cut', () => {
  assert.equal(hitChanceWithHeroAccuracy(orc(TOP_MISS_CUT), orc(), 50, MOST_HIT_CHANCE), 50, 'a foe striking a foe');
  assert.equal(hitChanceWithHeroAccuracy({ ...player(), heroMissCut: TOP_MISS_CUT }, orc(), 50, MOST_HIT_CHANCE), 50, 'a player\'s blow');
  assert.equal(hitChanceWithHeroAccuracy(orc(), player(), 50, MOST_HIT_CHANCE), 50, 'a foe built with no threat');
  assert.equal(hitChanceWithHeroAccuracy({ isPlayer: false, heroMissCut: Number.NaN }, player(), 50, MOST_HIT_CHANCE), 50, 'not a number');
  assert.equal(hitChanceWithHeroAccuracy({ isPlayer: false, heroMissCut: -20 }, player(), 50, MOST_HIT_CHANCE), 50, 'below none');
  assert.equal(hitChanceWithHeroAccuracy(null, player(), 50, MOST_HIT_CHANCE), 50);
  assert.equal(hitChanceWithHeroAccuracy(orc(TOP_MISS_CUT), null, 50, MOST_HIT_CHANCE), 50);
});

test('hero accuracy: both combat cores cut the clamped chance, so a blow at the floor lands 32 in 100 and one at the cap never more', () => {
  const MIDDLE_FACE = 50;
  const plain = landingModifiers(orc(), player(), MIDDLE_FACE);
  const threatening = landingModifiers(orc(TOP_MISS_CUT), player(), MIDDLE_FACE);
  for (const core of /** @type {const} */ (['stock', 'overhaul'])) {
    const plainLanding = plain[core];
    assert.ok(plainLanding !== null && plainLanding > -SWEEP, `${core}: the sweep crosses the landing point`);
    assert.equal(threatening[core], cutLandingFromPlain(plainLanding, MIDDLE_FACE), `${core}: the law's landing point`);
    assert.equal(plainLanding - /** @type {number} */ (threatening[core]), 22, `${core}: a plain 51 to land becomes 29`);
  }
  const UNDER_THE_CUT_FLOOR = 30;
  assert.deepEqual(landingModifiers(orc(TOP_MISS_CUT), player(), UNDER_THE_CUT_FLOOR), { stock: -SWEEP, overhaul: -SWEEP }, 'cut after the clamp: the floor lands 32 in 100');
  const AT_THE_CAP = MOST_HIT_CHANCE;
  assert.deepEqual(landingModifiers(orc(TOP_MISS_CUT), player(), AT_THE_CAP), { stock: null, overhaul: null }, 'the cap still holds');
});

test('hero accuracy: a foe\'s blow at a foe and a player\'s blow land where they did', () => {
  for (const face of [30, 50, 80]) {
    assert.deepEqual(landingModifiers(orc(TOP_MISS_CUT), orc(), face), landingModifiers(orc(), orc(), face), `a foe striking a foe, face ${face}`);
    const armedPlayer = { ...player(), heroMissCut: TOP_MISS_CUT };
    assert.deepEqual(landingModifiers(armedPlayer, orc(), face), landingModifiers(player(), orc(), face), `a player's blow, face ${face}`);
  }
});
