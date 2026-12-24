// Attributes past 100: each attribute's curve, the total a screen prints and the value a formula reads, the Luck a
// loot roll reads, Endurance's health, Willpower's magicka, and the guards that keep formulas sane past 100.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  ATTRIBUTE_CURVES,
  ATTRIBUTE_SOFT_CAP,
  effectiveAttribute,
  attributePointWorth,
} from '../../src/systems/attributeSoftcap.js';
import {
  liveStat,
  liveStatTotal,
  lootLuck,
  steadyLuck,
  enduranceHealthOf,
  MAX_STAT_VALUE,
  STAT_KEYS_ORDER,
} from '../../src/systems/statMods.js';
import { defineLiveMaxHealth } from '../../src/systems/chargen.js';
import {
  attributeVitalsRound,
  willpowerRegenPct,
  WILLPOWER_REGEN_PER_POINT,
  ROUNDS_PER_REAL_MINUTE,
} from '../../src/systems/attributeVitals.js';
import { SPECIAL_ABILITY } from '../../src/systems/rest/rest.js';
import { _resetPlayerHealForTests } from '../../src/systems/playerHeal.js';
import { countsAsText, magickaRegenPerMinute } from '../../src/ui/attributeText.js';
import {
  critLuckDivisor,
  pcaaoCriticalStrike,
  pcaaoDamageModifier,
  pcaaoNaturalDamageResistance,
  pcaaoShieldBlockChanceCalculation,
  NATURAL_RESIST_MAX,
} from '../../src/combat/pcaao.js';
import { pvpSpellCrit } from '../../src/combat/pvpSpellCrit.js';
import { criticalModel } from '../../src/combat/combatStats.js';
import { calculateTradePrice } from '../../src/systems/shopStock.js';
import { swingPacePct } from '../../src/characters/weaponStates.js';
import { SWING_SPEED_PAST_PCT } from '../../src/combat/swingLaw.js';

const stats = (v, over = {}) => ({ ...Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, v])), ...over });

test('ATTR-SOFTCAP: up to 100 a point is a point; past it each attribute bends on its own curve, with no hard cap', () => {
  assert.equal(ATTRIBUTE_SOFT_CAP, MAX_STAT_VALUE);
  assert.deepEqual(Object.keys(ATTRIBUTE_CURVES), [...STAT_KEYS_ORDER], 'one curve for each attribute');
  for (const k of STAT_KEYS_ORDER) {
    assert.deepEqual([0, 37, 99.5, 100].map((v) => effectiveAttribute(k, v)), [0, 37, 99.5, 100], `${k}: whole up to 100`);
    let last = 100;
    for (let v = 101; v <= 400; v++) {
      const counts = effectiveAttribute(k, v);
      assert.ok(counts >= last && counts <= v, `${k} ${v}: never falls back, never counts more than its total`);
      last = counts;
    }
    assert.ok(last > 110, `${k}: still climbing at 400 - no hard cap`);
  }
  const at = (k) => [110, 150, 200].map((v) => effectiveAttribute(k, v));
  assert.deepEqual(at('strength'), [107, 129, 147]);
  assert.deepEqual(at('willpower'), [104, 120, 134]);
  assert.deepEqual(at('intelligence'), [103, 112, 120]);
  assert.deepEqual(at('agility'), [104, 114, 121]);
  assert.deepEqual(at('endurance'), [106, 121, 132]);
  assert.deepEqual(at('personality'), [109, 143, 176]);
  assert.deepEqual(at('speed'), [102, 110, 116]);
  assert.deepEqual(at('luck'), [102, 110, 116]);
  assert.equal(effectiveAttribute('mercantile', 150), 150, 'a name with no curve reads its total');
  assert.equal(effectiveAttribute('strength', NaN), 0);
  assert.equal(attributePointWorth('strength', 80), 1);
  assert.equal(attributePointWorth('strength', 100), ATTRIBUTE_CURVES.strength.rate, 'the first point past 100 is worth the rate');
  const { rate, knee } = ATTRIBUTE_CURVES.agility;
  assert.equal(attributePointWorth('agility', 100 + knee), rate / 2, 'and half of it a knee further on');
});

test('ATTR-SOFTCAP: a formula reads what the total counts as; a screen prints the total; a drain still takes it down', () => {
  const e = { stats: stats(100), activeEffects: [{ kind: 'fortifyAttribute', stat: 'strength', magnitude: 30 }], _mods: { stats: { strength: 38 } } };
  assert.equal(liveStatTotal(e, 'strength'), 168, 'gear and a Fortify carry the total past 100');
  assert.equal(liveStat(e, 'strength'), 136, 'and it counts as 136');
  e.activeEffects.push({ kind: 'drainAttribute', stat: 'strength', magnitude: 80 });
  assert.deepEqual([liveStatTotal(e, 'strength'), liveStat(e, 'strength')], [88, 88], 'under 100 the two agree');
  assert.equal(liveStatTotal(e, 'strength', ['fortifyAttribute', 'drainAttribute']), 138, 'a list of kinds left out');
  assert.equal(countsAsText(168, 136), '168 (counts as 136)');
  assert.equal(countsAsText(88, 88), '88');
});

test('ATTR-SOFTCAP: loot reads Luck with a spell or a potion counting only up to 100; gear carries it past (mutant: the buffs counted past 100)', () => {
  const fortify = { kind: 'fortifyAttribute', stat: 'luck', magnitude: 60 };
  const drug = { kind: 'poison', statMods: { luck: 30 } };
  assert.equal(lootLuck({ stats: stats(70), activeEffects: [fortify] }), 100, 'a Fortify still counts to 100');
  assert.equal(lootLuck({ stats: stats(70), activeEffects: [{ ...fortify, magnitude: 20 }] }), 90, 'under 100, all of it');
  assert.equal(lootLuck({ stats: stats(100), activeEffects: [fortify, drug] }), 100, 'never past 100 on spells and potions');
  const geared = { stats: stats(100), activeEffects: [fortify], _mods: { stats: { luck: 30 } } };
  assert.equal(lootLuck(geared), liveStat({ stats: stats(100), _mods: { stats: { luck: 30 } } }, 'luck'), 'gear carries it past, the Fortify adds nothing more');
  assert.ok(lootLuck(geared) > 100);
  const poisoned = { stats: stats(100), activeEffects: [{ kind: 'poison', statMods: { luck: -20 } }], _mods: { stats: { luck: 30 } } };
  assert.equal(lootLuck(poisoned), liveStat(poisoned, 'luck'), 'a poison that lowers Luck still lowers it');
  assert.equal(lootLuck(null), 50);
});

test('ATTR-SOFTCAP: Strength and Endurance past 100 pay a fighter - damage a blow and health by what gear and a large Fortify add', () => {
  const past = [0, 50, 100, 1000];
  const wearing = (stat, points) => ({ isPlayer: true, level: 30, stats: stats(100), _mods: { stats: { [stat]: points } } });
  const damageOf = (points) => pcaaoDamageModifier(liveStat(wearing('strength', points), 'strength'));
  assert.deepEqual(past.map(damageOf), [5, 7, 9, 18], 'a one-handed blow; a two-handed one and a bow take it twice');
  assert.deepEqual(past.map((points) => enduranceHealthOf(wearing('endurance', points))), [0, 60, 92, 214], 'health at level 30');
  for (const stat of ['strength', 'endurance']) {
    assert.equal(attributePointWorth(stat, 100), 0.8, `${stat}: the first point past 100`);
    assert.ok(attributePointWorth(stat, 200) < attributePointWorth(stat, 100) / 2, `${stat}: worth less than half of it by 200`);
  }
});

test('ATTR-SOFTCAP: a critical roll reads a spell\'s or a potion\'s Luck only up to 100, in a blow, a PvP spell and the Stats page; gear carries it past', () => {
  const overhaul = { overhaul: true, modules: { criticalStrikesIncreaseDamage: true } };
  /** The chance of a critical hit as each reader has it: the blow's by its own roll over the hundred faces. */
  const chances = (entity) => {
    let landed = 0;
    for (let face = 0; face < 100; face++) if (pcaaoCriticalStrike(entity, () => face / 100)) landed++;
    return [landed / 100, pvpSpellCrit(entity).chance, criticalModel(entity, overhaul).chance];
  };
  const striker = (luck, extra = {}) => ({ isPlayer: true, stats: stats(luck), skills: new Array(35).fill(100), ...extra });
  const fortify = { kind: 'fortifyAttribute', stat: 'luck', magnitude: 1450 };
  const gear = { stats: { luck: 215 } };
  assert.ok(liveStat(striker(100, { activeEffects: [fortify] }), 'luck') >= 125, 'the Luck that would double the chance');
  assert.deepEqual(chances(striker(100)), [0.5, 0.5, 0.5], 'half of Critical Strike at 100 Luck');
  assert.deepEqual(chances(striker(100, { activeEffects: [fortify] })), [0.5, 0.5, 0.5], 'and no more for the largest Fortify Luck');
  assert.deepEqual(chances(striker(50, { activeEffects: [fortify] })), [0.5, 0.5, 0.5], 'which still carries 50 up to 100');
  assert.deepEqual(chances(striker(50)), [0.25, 0.25, 0.25]);
  assert.deepEqual(chances(striker(100, { _mods: gear })), [1, 1, 1], 'worn Luck counts past 100');
  assert.equal(steadyLuck(striker(100, { activeEffects: [fortify], _mods: gear })), liveStat(striker(100, { _mods: gear }), 'luck'));
});

test('ATTR-SOFTCAP: Endurance bonuses add health - a tenth a point a level past the first, gear below 100 too; a drain takes none (mutant: the getter leaves it out)', () => {
  const e = { stats: stats(60), level: 11, activeEffects: [] };
  assert.equal(enduranceHealthOf(e), 0, 'no bonus, no health');
  e._mods = { stats: { endurance: 20 } };
  assert.equal(enduranceHealthOf(e), 20, '(11 - 1) x 20 / 10');
  assert.equal(enduranceHealthOf(e, 21), 40, 'a preview names its own level');
  assert.equal(enduranceHealthOf({ ...e, level: 1 }), 0, 'a first-level character has taken no level-up');
  e.activeEffects.push({ kind: 'drainAttribute', stat: 'endurance', magnitude: 50 });
  assert.equal(enduranceHealthOf(e), 0, 'a drain takes nothing away');
  e.activeEffects.length = 0;
  e.stats.endurance = 100;
  e._mods.stats.endurance = 60;
  assert.equal(enduranceHealthOf(e), 10 * (effectiveAttribute('endurance', 160) - 100) / 10, 'past 100, what it counts as');
  defineLiveMaxHealth(e);
  e.maxHealth = 200;
  assert.equal(e.rawMaxHealth, 200);
  assert.equal(e.maxHealth, 200 + enduranceHealthOf(e), 'the live maximum carries it; the stored one never does');
});

test('ATTR-SOFTCAP: Willpower restores magicka each round - 0.6% at 100, more past it, none offline for a career that cannot regenerate, every career online', () => {
  _resetPlayerHealForTests();
  assert.ok(Math.abs(WILLPOWER_REGEN_PER_POINT * 100 * ROUNDS_PER_REAL_MINUTE - 7.2) < 1e-9, '7.2% a real minute at 100');
  const caster = () => ({ isPlayer: true, stats: stats(100), activeEffects: [], health: 50, maxHealth: 50, magicka: 0, maxMagicka: 1000, level: 1 });
  const p = caster();
  attributeVitalsRound(p);
  assert.equal(p.magicka, 6, '0.6% of 1000');
  p._mods = { stats: { willpower: 100 } };
  assert.ok(willpowerRegenPct(p) > 0.6 && willpowerRegenPct(p) < 1.2, 'past 100 more, on the curve');
  assert.equal(magickaRegenPerMinute(caster()), 7.2);
  const dead = { ...caster(), health: 0 };
  attributeVitalsRound(dead);
  assert.equal(dead.magicka, 0, 'the dead regenerate nothing');
  const peer = { ...caster(), peer: true };
  attributeVitalsRound(peer);
  assert.equal(peer.magicka, 0, "a peer's stand-in is never mine to run");
  const sorc = { ...caster(), career: { abilityFlagsAndSpellPointsBitfield: SPECIAL_ABILITY.NoRegenSpellPoints } };
  const was = globalThis.location;
  try {
    globalThis.location = { search: '' };
    attributeVitalsRound(sorc);
    assert.equal(sorc.magicka, 0, 'offline a no-regen career gets none');
    assert.equal(magickaRegenPerMinute(sorc), 0);
    globalThis.location = { search: '?online=1' };
    attributeVitalsRound(sorc);
    assert.equal(sorc.magicka, 6, 'online every career gets it');
  } finally {
    globalThis.location = was;
  }
});

test('ATTR-SOFTCAP: a rise in Endurance health heals nothing; when it ends, the round takes back what it lent, down to the lower maximum (mutants: never held; all of a fall taken)', () => {
  const p = { isPlayer: true, stats: stats(60), level: 11, activeEffects: [], magicka: 0, maxMagicka: 0 };
  defineLiveMaxHealth(p);
  p.maxHealth = 100;
  p.health = 100;
  attributeVitalsRound(p);
  p._mods = { stats: { endurance: 30 } };
  assert.equal(p.maxHealth, 130);
  attributeVitalsRound(p);
  assert.equal(p.health, 100, 'a rise heals nothing');
  p.health = 125;
  p._mods = { stats: {} };
  attributeVitalsRound(p);
  assert.equal(p.health, 100, 'the bonus ended: held to the maximum');
  p.maxHealthLimiter = 60;
  p.health = 90;
  attributeVitalsRound(p);
  assert.equal(p.health, 90, 'a maximum lowered by something else is not this round\'s to hold');
  p.health = 120;
  p._mods = { stats: { endurance: 30 } };
  attributeVitalsRound(p);
  assert.equal(p.health, 120, 'nor does a rise under it heal');
  p.maxHealthLimiter = undefined;
  p.health = 130;
  p._mods = { stats: {} };
  p.maxHealthLimiter = 60;
  attributeVitalsRound(p);
  assert.equal(p.health, 100, 'the bonus and a limiter end together: the round takes back its 30, the limiter\'s is the limiter\'s');
});

test('ATTR-SOFTCAP: formulas past 100 stay sane - the crit divisor never under 1, natural resistance within 0.2, a block never certain', () => {
  assert.deepEqual([0, 2, 3, 4, 9].map(critLuckDivisor), [4, 2, 1, 1, 1]);
  const lucky = { stats: stats(100, { luck: 100 }), _mods: { stats: { luck: 5000 } }, skills: [] };
  const { chance } = pvpSpellCrit(lucky);
  assert.ok(Number.isFinite(chance) && chance >= 0 && chance <= 1);
  const titan = { stats: stats(100), _mods: { stats: { endurance: 500, strength: 500, willpower: 500 } } };
  assert.equal(pcaaoNaturalDamageResistance(titan), NATURAL_RESIST_MAX);
  assert.ok(pcaaoNaturalDamageResistance({ stats: stats(1), _mods: { stats: {} } }) >= -NATURAL_RESIST_MAX);
  const tower = { templateIndex: 112 };
  const strong = (r) => pcaaoShieldBlockChanceCalculation(titan, true, tower, () => r);
  assert.deepEqual([strong(0.94), strong(0.955)], [true, false], 'the strong spot at 95 at most');
  const weak = (r) => pcaaoShieldBlockChanceCalculation(titan, false, { templateIndex: 109 }, () => r);
  assert.deepEqual([weak(0.49), weak(0.5)], [true, false], 'the weak spot at 50 at most');
});

test('ATTR-SOFTCAP: Personality past 100 haggles as 100 offline and online; Speed past 100 quickens a swing through the pace modifiers', () => {
  for (const online of [false, true]) {
    const at = (personality) => calculateTradePrice(1000, 15, { mercantile: 50, personality }, false, { online });
    assert.equal(at(143), at(100), `${online ? 'online' : 'offline'}: past 100 is 100`);
    assert.ok(at(90) > at(100), 'under it, every point still counts');
  }
  const runner = { isPlayer: true, stats: stats(100), _mods: { stats: { speed: 50 } } };
  assert.equal(swingPacePct({ entity: runner }), (liveStat(runner, 'speed') - 100) * SWING_SPEED_PAST_PCT);
  assert.equal(swingPacePct({ entity: { isPlayer: true, stats: stats(100) } }), 0, 'at 100, no pace of its own');
});
