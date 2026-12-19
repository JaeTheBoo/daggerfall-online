// @ts-check
// A player's Dodging rolls after the clamp (combat/dodgeRoll.js): a share of a foe's hits is dodged, and a share of
// what still lands only grazes, for half its damage. Both shares grow a fixed rate up to trained Dodging's most, then
// ever more slowly. The blow's one roll is split into bands, so no die is added and no Dodging lands as Dice100 does.
// A player's blow and a blow between foes keep Dodging in the sum.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  BLOW_BANDS,
  DODGE_CURVE,
  GRAZE_CURVE,
  GRAZE_KEEPS,
  blowBand,
  dodgeChance,
  dodgingShare,
  dodgingWord,
  grazeChance,
  grazedDamage,
  isFoeBlowAtPlayer,
  landsPastDodging,
} from '../../src/combat/dodgeRoll.js';
import {
  calculateAttackDamage,
  calculateSuccessfulHit,
  dice100,
  registerAttackResolutionListener,
  registerFormulaOverride,
} from '../../src/combat/formulas.js';
import { installPcaao, pcaaoSuccessfulHit, pcaaoModules, uninstallPcaao } from '../../src/combat/pcaao.js';
import { computeCombatStats } from '../../src/combat/combatStats.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { GS_HARM_DODGING, readGsHarm } from '../../src/net/gsWire.js';
import { mountHitNumbers, showDodgingWord, unmountHitNumbers } from '../../src/ui/hitNumbers.js';
import { SKILLS } from '../../src/systems/skills.js';

const ORC = 7;
/** Trained Dodging's most, where each curve starts to slow. */
const TRAINED_MOST = 140;
/** Both cores' cap on a hit chance. */
const MOST_HIT_CHANCE = 97;
/** A chance-to-hit modifier far past either clamp, up or down. */
const PAST_THE_CLAMP = 1000;
/** How many even rolls a sweep takes, from 0 up to 1. */
const SWEEP_ROLLS = 10000;
/** The miss cut a level-30 player's foe carries (systems/heroThreat.js HERO_THREAT). */
const TOP_MISS_CUT = 30;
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
/** A level-30 player with average stats, skills at 40, no armour and `dodging` live Dodging. */
const player = (/** @type {number} */ dodging) => ({
  isPlayer: true,
  level: 30,
  raceId: 1,
  stats: stats(),
  skills: skillsAt(40),
  skillOverrides: { [SKILLS.Dodging]: dodging },
  career: { weaponArmorShieldsBitfield: 0, abilityFlagsAndSpellPointsBitfield: 0 },
  health: 500,
  maxHealth: 500,
  items: [],
  armorValues: new Array(7).fill(100),
  reflexes: 2,
  biographyAvoidHitMod: 0,
});
/** An orc built at level 12, with `dodging` live Dodging where one is given and a `heroMissCut` where one is given. */
const orc = ({ dodging = /** @type {number|null} */ (null), heroMissCut = 0 } = {}) => {
  const entity = makeEnemyEntity(ORC, ENEMY_BASICS[ORC], { ...stats(), attackModifierFlags: 0 }, 12, () => 0.5);
  if (dodging !== null) Object.assign(entity, { skillOverrides: { [SKILLS.Dodging]: dodging } });
  return heroMissCut > 0 ? Object.assign(entity, { heroMissCut }) : entity;
};

/** The game's own die, held at 0: a monster's every attack passes the player's Reflexes gate and rolls. */
const passesReflexes = () => 0;
/** A roll in the middle of each whole face, 0 to 99, for sweeps that roll a whole blow. */
const faceRolls = () => Array.from({ length: 100 }, (_, face) => (face + 0.5) / 100);
/** The even rolls of a sweep, from 0 up to 1. */
const sweepRolls = () => Array.from({ length: SWEEP_ROLLS }, (_, index) => index / SWEEP_ROLLS);

/** The share of a sweep's rolls on which `lands(roll)` holds. @param {(roll: number) => boolean} lands */
const landingShare = (lands) => sweepRolls().filter(lands).length / SWEEP_ROLLS;

/** That a sweep's share is the law's, give or take the one roll a band's edge can fall either side of. */
const assertShare = (/** @type {number} */ actual, /** @type {number} */ expected, /** @type {string} */ message) =>
  assert.ok(Math.abs(actual - expected) <= 1 / SWEEP_ROLLS + 1e-12, `${message}: ${actual} is not ${expected}`);

/** Whether each core lands `attacker`'s blow at `target` with `modifier`, every die on `roll`. */
const coresLand = (/** @type {any} */ attacker, /** @type {any} */ target, /** @type {number} */ modifier) => ({
  stock: (/** @type {number} */ roll) => calculateSuccessfulHit(attacker, target, modifier, 3, () => roll),
  overhaul: (/** @type {number} */ roll) => pcaaoSuccessfulHit(attacker, target, modifier, 3, () => roll, overhaulModules),
});

/** The least modifier in a sweep at which a core lands a blow every die of which is on `roll`, or null. */
function landingModifier(/** @type {(modifier: number) => boolean} */ lands) {
  for (let modifier = -400; modifier <= 400; modifier++) if (lands(modifier)) return modifier;
  return null;
}

/** A minimal document: the hit numbers' layer and its nodes (test/ui/enhanced/tell9_screen.test.js's own shape). */
function fakeDocument() {
  /** @type {any[]} */
  const nodes = [];
  const fakeElement = (/** @type {string} */ tag) => {
    /** @type {any} */
    const element = {
      tag,
      children: [],
      style: { setProperty() {} },
      dataset: {},
      className: '',
      textContent: '',
      isConnected: true,
      append(/** @type {any[]} */ ...children) {
        this.children.push(...children);
        for (const child of children) child.parent = this;
      },
      addEventListener() {},
      remove() {
        this.isConnected = false;
        this.parent?.children.splice(this.parent.children.indexOf(this), 1);
      },
      setAttribute() {},
    };
    nodes.push(element);
    return element;
  };
  const body = fakeElement('body');
  /** @type {any} */ (globalThis).document = { createElement: fakeElement, getElementById: () => null, body };
  const layer = () => body.children.find((/** @type {any} */ child) => child.id === 'enhanced-hitnums');
  return {
    words: () =>
      (layer()?.children ?? []).filter((/** @type {any} */ node) => node.isConnected).map((/** @type {any} */ node) => [node.className, node.textContent]),
  };
}

test('dodge roll: each point pays a fixed share up to trained Dodging\'s most, then less, never reaching the limit', () => {
  const close = (/** @type {number} */ actual, /** @type {number} */ expected, /** @type {string} */ message) =>
    assert.ok(Math.abs(actual - expected) < 1e-9, `${message}: ${actual} is not ${expected}`);
  close(dodgeChance(0), 0, 'no Dodging dodges nothing');
  close(dodgeChance(100), 25, 'a quarter point a point');
  close(dodgeChance(TRAINED_MOST), 35, 'at trained Dodging\'s most');
  close(dodgeChance(200), 42.5, 'gear past it still adds');
  close(dodgeChance(300), 35 + (15 * 160) / 220, 'and more past that');
  close(grazeChance(100), 15, 'the graze pays 0.15 a point');
  close(grazeChance(TRAINED_MOST), 21, 'at trained Dodging\'s most');
  close(grazeChance(200), 25.5, 'gear past it still adds');
  for (const curve of [DODGE_CURVE, GRAZE_CURVE]) {
    const limit = curve.perPoint * curve.knee + curve.room;
    const firstPointPast = dodgingShare(curve.knee + 1, curve) - dodgingShare(curve.knee, curve);
    assert.ok(firstPointPast < curve.perPoint && firstPointPast > curve.perPoint * 0.98, 'the slope runs on past the knee, unbroken');
    let previous = dodgingShare(curve.knee, curve);
    for (let dodging = curve.knee + 10; dodging <= 2000; dodging += 10) {
      const share = dodgingShare(dodging, curve);
      assert.ok(share > previous && share < limit, `${dodging}: each point still adds, and the limit is never reached`);
      previous = share;
    }
    assert.ok(dodgingShare(1e9, curve) < limit);
  }
  assert.equal(dodgeChance(-20), 0, 'below none is none');
  assert.equal(dodgeChance(Number.NaN), 0);
});

test('dodge roll: with no Dodging a foe\'s roll lands exactly as Dice100 does, whole chances and parts alike', () => {
  for (const hitChance of [3, 32.1, 50, 64.5, 96.9, MOST_HIT_CHANCE]) {
    for (const roll of sweepRolls()) {
      const band = blowBand(hitChance, 0, roll);
      assert.equal(band === BLOW_BANDS.hit, dice100(hitChance, roll), `chance ${hitChance}, roll ${roll}`);
      assert.ok(band === BLOW_BANDS.hit || band === BLOW_BANDS.miss, 'no dodge and no graze');
    }
  }
});

test('dodge roll: the roll is split into a miss, a dodge, a graze and a clean hit, each its curve\'s share', () => {
  const counts = { hit: 0, graze: 0, dodge: 0, miss: 0 };
  for (const roll of sweepRolls()) counts[/** @type {keyof typeof counts} */ (blowBand(80, 100, roll))]++;
  assert.deepEqual(counts, { hit: 5100, graze: 900, dodge: 2000, miss: 2000 }, '80 to hit: a quarter of it dodged, 15% of the rest grazes');
  assert.equal(blowBand(80, 100, 0), BLOW_BANDS.hit, 'the lowest roll is a clean hit');
  assert.equal(blowBand(80, 100, 0.999), BLOW_BANDS.miss, 'the highest misses');
});

test('dodge roll: a dodge and a graze are noted on the blow, a graze only on its first landing', () => {
  /** @type {any} */
  const dodged = {};
  assert.equal(landsPastDodging(80, 100, 0.7, dodged), false);
  assert.deepEqual(dodged, { dodged: true });
  /** @type {any} */
  const grazed = {};
  assert.equal(landsPastDodging(80, 100, 0.55, grazed), true);
  assert.deepEqual(grazed, { grazed: true });
  /** @type {any} */
  const alreadyHit = { hit: true };
  assert.equal(landsPastDodging(80, 100, 0.55, alreadyHit), true);
  assert.deepEqual(alreadyHit, { hit: true }, 'a monster\'s later attack does not graze a blow that already hit clean');
  /** @type {any} */
  const clean = {};
  assert.equal(landsPastDodging(80, 100, 0.2, clean), true);
  assert.deepEqual(clean, {});
  assert.equal(landsPastDodging(80, 100, 0.9, null), false, 'no notes to write is no fault');
});

test('dodge roll: a graze keeps half the damage, never less than 1; the words are said only of what happened', () => {
  assert.equal(GRAZE_KEEPS, 0.5);
  assert.equal(grazedDamage(10, { grazed: true }), 5);
  assert.equal(grazedDamage(3, { grazed: true }), 2);
  assert.equal(grazedDamage(1, { grazed: true }), 1, 'never less than 1');
  assert.equal(grazedDamage(0.6, { grazed: true }), 1, 'a part of a point still hurts 1');
  assert.equal(grazedDamage(0, { grazed: true }), 0, 'a blow armour stopped stays stopped');
  assert.equal(grazedDamage(10, {}), 10);
  assert.equal(grazedDamage(10, null), 10);
  assert.equal(dodgingWord({ dodged: true }, 0), 'dodge');
  assert.equal(dodgingWord({ dodged: true }, 6), null, 'a monster\'s other attack landed: no dodge to say');
  assert.equal(dodgingWord({ grazed: true }, 4), 'graze');
  assert.equal(dodgingWord({ grazed: true }, 0), null, 'a graze that did no harm says nothing');
  assert.equal(dodgingWord({}, 4), null);
  assert.equal(dodgingWord(null, 0), null);
});

test('dodge roll: only a foe\'s blow at a player rolls past the player\'s Dodging', () => {
  assert.equal(isFoeBlowAtPlayer(orc(), player(0)), true);
  assert.equal(isFoeBlowAtPlayer(player(0), orc()), false, 'a player\'s blow');
  assert.equal(isFoeBlowAtPlayer(orc(), orc()), false, 'a foe striking a foe');
  assert.equal(isFoeBlowAtPlayer(player(0), player(0)), false, 'a blow between players');
  assert.equal(isFoeBlowAtPlayer(null, player(0)), false);
  assert.equal(isFoeBlowAtPlayer(orc(), null), false);
});

test('dodge roll: both cores dodge that share of a foe\'s hits at a player, at the cap and at the floor', () => {
  for (const dodging of [0, 100, TRAINED_MOST, 200]) {
    const lands = (/** @type {number} */ reach) => (reach * (1 - dodgeChance(dodging) / 100)) / 100;
    const atCap = coresLand(orc(), player(dodging), PAST_THE_CLAMP);
    const atFloor = coresLand(orc(), player(dodging), -PAST_THE_CLAMP);
    for (const core of /** @type {const} */ (['stock', 'overhaul'])) {
      assertShare(landingShare(atCap[core]), lands(MOST_HIT_CHANCE), `${core}, Dodging ${dodging}: at the cap`);
      assertShare(landingShare(atFloor[core]), lands(3), `${core}, Dodging ${dodging}: at the floor`);
    }
  }
});

test('dodge roll: the hero\'s accuracy cuts the foe\'s misses, never the player\'s dodge', () => {
  const heroChanceAtFloor = 100 - ((100 - 3) * (100 - TOP_MISS_CUT)) / 100;
  const dodgedShare = 1 - dodgeChance(100) / 100;
  const expected = (Math.ceil(heroChanceAtFloor) * dodgedShare) / 100;
  const cores = coresLand(orc({ heroMissCut: TOP_MISS_CUT }), player(100), -PAST_THE_CLAMP);
  for (const core of /** @type {const} */ (['stock', 'overhaul'])) assertShare(landingShare(cores[core]), expected, `${core}: 33 to hit, a quarter of it dodged`);
});

test('dodge roll: a player\'s blow and a blow between foes keep the target\'s Dodging in the sum; a foe\'s at a player does not', () => {
  const FACE_ROLL = 0.505;
  /** How much more a blow needs to land at `face` on a target with 80 Dodging than on one with none, in each core. */
  const shiftFor = (/** @type {any} */ attacker, /** @type {(dodging: number) => any} */ target) => {
    /** @type {Record<string, number>} */
    const shifts = {};
    for (const core of /** @type {const} */ (['stock', 'overhaul'])) {
      const landing = (/** @type {number} */ dodging) =>
        /** @type {number} */ (landingModifier((modifier) => coresLand(attacker, target(dodging), modifier)[core](FACE_ROLL)));
      shifts[core] = landing(80) - landing(0);
    }
    return shifts;
  };
  const foeTarget = (/** @type {number} */ dodging) => orc({ dodging });
  assert.deepEqual(shiftFor(player(0), foeTarget), { stock: 20, overhaul: 40 }, 'a player\'s blow: a quarter, and half in the overhaul');
  assert.deepEqual(shiftFor(orc(), foeTarget), { stock: 20, overhaul: 40 }, 'a foe striking a foe');
  // 51 to hit lands a roll of 50; with a fifth of the hits dodged it takes 64, and Dodging takes nothing off the sum
  assert.deepEqual(shiftFor(orc(), player), { stock: 13, overhaul: 13 }, 'a foe striking a player: the dodge band alone');
});

test('dodge roll: a grazing blow lands half its damage, noted as the graze step and heard by the listeners', () => {
  /** @type {any[]} */
  const heard = [];
  registerAttackResolutionListener('test:graze', (/** @type {any} */ resolution) => heard.push(resolution));
  try {
    const blowAt = (/** @type {number} */ dodging, /** @type {number} */ roll) =>
      calculateAttackDamage(orc(), player(dodging), { toHitMod: PAST_THE_CLAMP, rolls: () => roll, dfRand: passesReflexes, say: () => {} });
    const grazingRoll = faceRolls().find((roll) => blowAt(100, roll) > 0 && heard.at(-1)?.grazed);
    assert.ok(grazingRoll !== undefined, 'a roll in the sweep grazes');
    const grazed = heard.at(-1);
    const whole = blowAt(0, /** @type {number} */ (grazingRoll));
    assert.equal(heard.at(-1).grazed, undefined, 'the same roll with no Dodging lands clean');
    assert.ok(whole > 1, 'a blow with damage to halve');
    assert.equal(grazed.damage, Math.max(1, Math.round(whole * GRAZE_KEEPS)));
    assert.deepEqual(
      grazed.steps.filter((/** @type {any[]} */ [name]) => name === 'graze'),
      [['graze', grazed.damage - whole]],
      'the graze is its own step',
    );
    const dodgingRoll = faceRolls().find((roll) => blowAt(100, roll) === 0 && heard.at(-1)?.dodged);
    assert.ok(dodgingRoll !== undefined, 'a roll in the sweep is dodged');
    assert.equal(dodgingWord(heard.at(-1), heard.at(-1).damage), 'dodge');
  } finally {
    registerAttackResolutionListener('test:graze', null);
  }
});

test('dodge roll: the overhaul\'s core grazes a blow once, ahead of the wear it rolls, so the gear wears by the graze', () => {
  const overhaulWithVanillaWear = /** @type {Record<string, boolean>} */ ({ ...OVERHAUL_ON, equipmentDamageEnhanced: false });
  installPcaao({ read: (/** @type {string} */ key) => overhaulWithVanillaWear[key], other: () => undefined });
  /** @type {number[]} */
  const worn = [];
  registerFormulaOverride('damageEquipment', (/** @type {any} */ _attacker, /** @type {any} */ _target, /** @type {number} */ damage) => {
    worn.push(damage);
    return false;
  });
  /** @type {any[]} */
  const heard = [];
  registerAttackResolutionListener('test:overhaulGraze', (/** @type {any} */ resolution) => heard.push(resolution));
  try {
    const blowAt = (/** @type {number} */ dodging, /** @type {number} */ roll) =>
      calculateAttackDamage(orc(), player(dodging), { toHitMod: PAST_THE_CLAMP, rolls: () => roll, dfRand: passesReflexes, say: () => {} });
    const grazingRoll = faceRolls().find((roll) => blowAt(100, roll) > 0 && heard.at(-1)?.grazed);
    assert.ok(grazingRoll !== undefined, 'a roll in the sweep grazes');
    const grazed = heard.at(-1);
    assert.equal(worn.at(-1), grazed.damage, 'the gear wears by the blow the graze left');
    assert.equal(grazed.steps.filter((/** @type {any[]} */ [name]) => name === 'graze').length, 1, 'grazed once, not again in the tail');
    const whole = blowAt(0, /** @type {number} */ (grazingRoll));
    assert.equal(grazed.damage, Math.max(1, Math.round(whole * GRAZE_KEEPS)));
  } finally {
    registerAttackResolutionListener('test:overhaulGraze', null);
    uninstallPcaao();
  }
});

test('dodge roll: the Stats card reads the dodge and the graze from the live skill', () => {
  const combatStats = computeCombatStats(player(100));
  assert.deepEqual([combatStats.dodging, combatStats.dodge, combatStats.graze], [100, 25, 15]);
});

test('dodge roll: a server-rolled blow carries the word on its frame, and nothing else is read as one', () => {
  assert.deepEqual({ ...GS_HARM_DODGING }, { dodge: 1, graze: 2 });
  assert.equal(readGsHarm({ t: 'harm', i: 0, dmg: 0, dw: GS_HARM_DODGING.dodge })?.dodging, 'dodge');
  assert.equal(readGsHarm({ t: 'harm', i: 0, dmg: 4, dw: GS_HARM_DODGING.graze })?.dodging, 'graze');
  assert.equal(Object.hasOwn(readGsHarm({ t: 'harm', i: 0, dmg: 4 }) ?? {}, 'dodging'), false, 'no word, no field');
  assert.equal(readGsHarm({ t: 'harm', i: 0, dmg: 4, dw: 3 }), null, 'an unknown word is a malformed frame');
  assert.equal(readGsHarm({ t: 'harm', i: 0, dmg: 4, dw: 'graze' }), null);
});

test('dodge roll: the enhanced HUD says "Dodge" and "Graze" for my page\'s rolls and the server\'s, never for another\'s', () => {
  assert.equal(showDodgingWord('dodge'), null, 'no enhanced HUD mounted: nothing drawn');
  const dom = fakeDocument();
  try {
    mountHitNumbers();
    showDodgingWord('graze');
    assert.deepEqual(dom.words().at(-1), ['hitnum hitnum-graze', 'Graze'], 'the server\'s word');
    assert.equal(showDodgingWord(null), null);
    assert.equal(showDodgingWord('parry'), null, 'only the two words');
    const blowAt = (/** @type {any} */ target) =>
      calculateAttackDamage(orc(), target, { toHitMod: PAST_THE_CLAMP, rolls: () => 0.8, dfRand: passesReflexes, say: () => {} });
    const before = dom.words().length;
    assert.equal(blowAt(player(100)), 0, 'the roll falls in the dodge band');
    assert.deepEqual(dom.words().slice(before), [['hitnum hitnum-dodge', 'Dodge']], 'my page\'s roll says it once');
    blowAt({ ...player(100), peer: true });
    blowAt(orc({ dodging: 100 }));
    assert.equal(dom.words().length, before + 1, 'a blow at another player or at a foe says nothing here');
  } finally {
    unmountHitNumbers();
    delete (/** @type {any} */ (globalThis).document);
  }
  assert.equal(showDodgingWord('dodge'), null, 'unmounted: nothing drawn');
});
