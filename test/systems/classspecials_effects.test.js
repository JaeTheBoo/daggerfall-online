// What the class specials do where Daggerfall Online departs from DFU: a
// player's class Immunity is +50 on the save under its cap but whole against Paralysis and Poison, Bonus to Hit adds hit chance and a tenth of the blow against
// a group that files class foes as humanoid, the heals and burns scale with the maximum health, Rapid Healing heals out
// of a fight, the magery disadvantages need Increased Magery, a no-regen career rests to half its magicka online, the
// class's Spell Absorption is a 50% roll, Athleticism runs faster, a forbidden Hand-to-Hand forbids the fists, and a
// Critical Weakness doubles an element's damage or takes 30 off a status's save after the cap.
import '../modsOff.js';
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import {
  savingChance,
  savingThrow,
  EFFECT_FLAGS,
  CRITICAL_WEAKNESS_DAMAGE_SCALE,
  CRITICAL_WEAKNESS_STATUS_SAVE,
} from '../../src/systems/spellcast.js';
import { pvpWardKept } from '../../src/combat/pvpGuard.js';
import { resistanceRows } from '../../src/ui/statsCard.js';
import { applySpell, isEntityImmuneToParalysis, isEntityImmuneToDisease } from '../../src/systems/effects.js';
import { inflictPoison, POISONS } from '../../src/systems/poisons.js';
import { savedShare } from '../../src/net/gate/gateStrike.js';
import {
  pcaaoEnemyGroup,
  pcaaoBonusToHit,
  pcaaoBonusOrPenaltyByEnemyType,
  BONUS_TO_HIT_CHANCE,
} from '../../src/combat/pcaao.js';
import { ENEMY_GROUPS } from '../../src/combat/enemyGroups.js';
import {
  regenerateAmount,
  regenerateMostAmount,
  regenerateOverRounds,
  rapidHealingAmount,
  holyBurnAmount,
  sunBurnAmount,
  rapidHealingNow,
  passiveSpecialsMagicRound,
  setPassiveSpecialsHost,
  RAPID_HEALING_CALM_MS,
} from '../../src/systems/passiveSpecials.js';
import { markPlayerHarm, _resetHarmMarkForTests } from '../../src/systems/harmMark.js';
import { parseCareerData, cannotAdd, mageryUnbacked } from '../../src/systems/specialAdvantages.js';
import { restMagickaCeiling, restMagickaGain, RAPID_HEALING } from '../../src/systems/rest/rest.js';
import { tryAbsorption, CAREER_ABSORB_CHANCE, SPELL_ABSORPTION } from '../../src/systems/absorption.js';
import { runStrideOf, ATHLETICISM_RUN_SCALE } from '../../src/systems/skills.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { SUPPORT_MOST } from '../../src/systems/loot/supportAffixes.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { boundStats, readSeatStats } from '../../game-server/src/character.js';
import { fistsForbidden } from '../../src/systems/equip.js';
import { careerRegen, careerRapid } from '../../game-server/src/careerHeal.js';
import { ROUND_S } from '../../game-server/src/poolCount.js';

const STATS = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50 };
/** A custom class's career with `picks`, as the builder folds them (parseCareerData). */
const careerOf = (picks) => {
  const career = { abilityFlagsAndSpellPointsBitfield: 0, attackModifierFlags: 0, weaponArmorShieldsBitfield: 0 };
  parseCareerData(career, picks);
  return career;
};
const player = (picks = [], more = {}) => ({
  isPlayer: true, race: 'Breton', raceId: 1, level: 10, career: careerOf(picks), stats: { ...STATS }, skills: {},
  activeEffects: [], items: [], spells: [], health: 100, maxHealth: 100, magicka: 0, maxMagicka: 100, ...more,
});
const FIRE = 0;
const POISON = 2;

afterEach(() => {
  setPassiveSpecialsHost(null);
  _resetHarmMarkForTests();
  delete globalThis.location;
});

test('a class Immunity is +50 on the save and stays under the 95 cap; a foe whose career is immune still takes none', () => {
  const plain = savingChance(FIRE, EFFECT_FLAGS.Fire, player());
  const immune = savingChance(FIRE, EFFECT_FLAGS.Fire, player([{ primary: 'immunity', secondary: 'toFire' }]));
  assert.equal(immune.immune, false, 'a player is never wholly immune by its class');
  assert.equal(immune.chance, 95, 'the cap holds it');
  assert.ok(plain.chance < immune.chance);
  const geared = player([{ primary: 'resistance', secondary: 'toFire' }], { _mods: { resist: { fire: 200 } } });
  assert.equal(savingChance(FIRE, EFFECT_FLAGS.Fire, geared).immune, false, 'nor by its gear');
  const foe = { isPlayer: false, level: 10, career: careerOf([{ primary: 'immunity', secondary: 'toFire' }]), stats: { ...STATS }, activeEffects: [] };
  assert.equal(savingChance(FIRE, EFFECT_FLAGS.Fire, foe).immune, true);
});

/** A foe's touch that paralyses, its chance sure: Paralyze (0, 255) of the Magic element, for 1 round and 1 a level. */
const PARALYSING_TOUCH = {
  element: 4, rangeType: 1,
  effects: [{ type: 0, subType: -1, durationBase: 1, durationMod: 1, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1 }],
};
const FOE_LEVEL = 11;
/** What a cast of it on `target` answers: the chance rolls `chanceRoll`, and the save `saveRoll`. */
const paralyse = (target, chanceRoll, saveRoll, spell = PARALYSING_TOUCH) => {
  const rolls = [chanceRoll, saveRoll];
  return applySpell(spell, FOE_LEVEL, target, {}, () => rolls.shift() ?? 0.99);
};
const holdOf = (target) => target.activeEffects.find((active) => active.kind === 'paralyze') ?? null;

test('a class Immunity to Paralysis is whole for a player: no roll of the save holds them, and the Stats page says Immune', () => {
  const immune = player([{ primary: 'immunity', secondary: 'toParalysis' }]);
  assert.equal(isEntityImmuneToParalysis(immune), true);
  for (let roll = 0; roll < 100; roll++) {
    const answer = paralyse(immune, 0, roll / 100);
    assert.equal(holdOf(immune), null, `a save roll of ${roll + 1} holds nobody`);
    assert.deepEqual([answer.paralyzed ?? 0, answer.saved ?? 0], [0, 0], 'dropped before any save, so no line is said');
  }
  assert.equal(savingChance(4, EFFECT_FLAGS.Paralysis | EFFECT_FLAGS.Magic, immune).immune, true, 'the save says so too');
  assert.equal(savingChance(4, EFFECT_FLAGS.Magic, immune).immune, false, 'and of no other harm of the element');
  const paralysisRow = resistanceRows(immune).find((row) => row.label === 'Paralysis');
  assert.deepEqual([paralysisRow.immune, paralysisRow.total], [true, 100]);
  // a Resistance to it, or an Immunity to Magic, is still a save
  for (const pick of [{ primary: 'resistance', secondary: 'toParalysis' }, { primary: 'immunity', secondary: 'toMagic' }]) {
    const resistant = player([pick]);
    assert.equal(isEntityImmuneToParalysis(resistant), false);
    assert.equal(paralyse(resistant, 0, 0.99).paralyzed, 1, `${pick.primary} ${pick.secondary} can still be held`);
  }
});

test('a cast on a held player renews the hold only when its chance is made and the save fails; a held foe renews whatever they say', () => {
  const held = player();
  assert.equal(paralyse(held, 0, 0.99).paralyzed, 1);
  const whole = holdOf(held).roundsRemaining;
  holdOf(held).roundsRemaining = 1;
  assert.equal(paralyse(held, 0, 0).saved, 1, 'the save made, and said');
  assert.equal(holdOf(held).roundsRemaining, 1, 'so the hold runs out as it would');
  const unsure = { ...PARALYSING_TOUCH, effects: [{ ...PARALYSING_TOUCH.effects[0], chanceBase: 50 }] };
  assert.equal(paralyse(held, 0.99, 0.99, unsure).chanceFailed, 1);
  assert.equal(holdOf(held).roundsRemaining, 1, 'a chance that fails renews nothing');
  const renewed = paralyse(held, 0, 0.99);
  assert.equal(holdOf(held).roundsRemaining, whole, 'the save failed: as long as a fresh hold');
  assert.equal(renewed.paralyzed ?? 0, 0, 'and it is no new hold to say');
  assert.equal(held.activeEffects.length, 1);

  const foe = { ...player(), isPlayer: false, activeEffects: [] };
  assert.equal(paralyse(foe, 0, 0.99).paralyzed, 1);
  for (const [chanceRoll, saveRoll, spell] of [[0, 0, PARALYSING_TOUCH], [0.99, 0, unsure]]) {
    holdOf(foe).roundsRemaining = 1;
    paralyse(foe, chanceRoll, saveRoll, spell);
    assert.equal(holdOf(foe).roundsRemaining, whole, "DFU's AddState renews a foe's before either gate");
  }
});

test('a class Immunity to Poison is whole for a player: no dose, spell or boss strike of poison harms them', () => {
  const immune = player([{ primary: 'immunity', secondary: 'toPoison' }]);
  const noRoll = () => assert.fail('dropped before any roll');
  assert.equal(inflictPoison(immune, POISONS.Arsenic, false, { rolls: noRoll }), null, "a blade's dose");
  assert.equal(inflictPoison(immune, POISONS.Aegrotat, true, { rolls: noRoll }), null, 'a dose that asks no save');
  assert.deepEqual(immune.activeEffects, []);
  // a potion's Weakness to Poison opens no way in
  immune.activeEffects.push({ kind: 'elementWeakness', element: 'poison', magnitude: 50, roundsRemaining: 9 });
  for (let roll = 0; roll < 100; roll++) {
    const share = savingThrow(POISON, EFFECT_FLAGS.Poison, immune, 0, () => roll / 100);
    assert.equal(share, 0, `a save roll of ${roll + 1} lets nothing land`);
    assert.equal(savedShare(400, share), 0, 'nor any of a poison strike of a boss');
  }
  const toxic = { element: POISON, rangeType: 1, effects: [{ type: 4, subType: 0, magnitudeBaseLow: 40, magnitudeBaseHigh: 40, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1 }] };
  const harmOf = (target) => {
    let harm = 0;
    applySpell(toxic, FOE_LEVEL, target, { hurt: (points) => (harm += points) }, () => 0.99);
    return harm;
  };
  assert.deepEqual([harmOf(immune), harmOf(player()) > 0], [0, true]);
  const rowOf = (label) => resistanceRows(immune).find((row) => row.label === label);
  assert.deepEqual([rowOf('Poison').immune, rowOf('Poison').total], [true, 100], 'the Stats page says Immune');
  // the pick is of poison alone: a disease, of the same element, is still a save, and so is a Resistance to poison
  assert.equal(rowOf('Disease').immune, false);
  assert.equal(savingChance(POISON, EFFECT_FLAGS.Disease, immune).immune, false);
  const resistant = player([{ primary: 'resistance', secondary: 'toPoison' }], { _mods: { resist: { poison: 200 } } });
  assert.equal(savingChance(POISON, EFFECT_FLAGS.Poison, resistant).immune, false);
  assert.notEqual(inflictPoison(resistant, POISONS.Arsenic, false, { rolls: () => 0.99 }), null, 'gear makes nobody immune');
});

test('a class Immunity to Disease is no hard block for a player, and still one for a foe', () => {
  const p = player([
    { primary: 'immunity', secondary: 'toParalysis' },
    { primary: 'immunity', secondary: 'toDisease' },
    { primary: 'immunity', secondary: 'toPoison' },
  ]);
  assert.equal(isEntityImmuneToDisease(p), false);
  const foe = { ...p, isPlayer: false };
  assert.equal(isEntityImmuneToParalysis(foe), true);
  assert.equal(isEntityImmuneToDisease(foe), true);
  assert.equal(inflictPoison(foe, POISONS.Nux_Vomica, true), null, "a foe's veto stands");
});

test('a class Critical Weakness to an element leaves the save alone and doubles what lands, which no gear lifts; a foe keeps the -50', () => {
  const plain = player();
  const weakTo = (secondary, more) => player([{ primary: 'criticalWeakness', secondary }], more);
  const base = savingChance(FIRE, EFFECT_FLAGS.Fire, plain);
  const weak = savingChance(FIRE, EFFECT_FLAGS.Fire, weakTo('toFire'));
  assert.deepEqual([weak.chance, weak.scale, base.scale], [base.chance, CRITICAL_WEAKNESS_DAMAGE_SCALE, 1]);
  assert.equal(savingThrow(FIRE, EFFECT_FLAGS.Fire, weakTo('toFire'), 0, () => 0.99), 100 * CRITICAL_WEAKNESS_DAMAGE_SCALE, 'a whole landing, doubled');
  assert.equal(savingThrow(FIRE, EFFECT_FLAGS.Fire, plain, 0, () => 0.99), 100);
  assert.equal(savingThrow(FIRE, EFFECT_FLAGS.Fire, weakTo('toFire'), 0, () => 0), 0, 'a save made is still none');
  const geared = savingChance(FIRE, EFFECT_FLAGS.Fire, weakTo('toFire', { _mods: { resist: { fire: 200 } } }));
  assert.deepEqual([geared.chance, geared.scale], [95, CRITICAL_WEAKNESS_DAMAGE_SCALE], 'gear raises the save, never lifts the double');
  assert.equal(pvpWardKept(weakTo('toFire'))[FIRE], 100, 'PvP: all of it lands, held to the whole');
  assert.ok(pvpWardKept(plain)[FIRE] < 100);
  const fireRow = (e) => resistanceRows(e).find((r) => r.label === 'Fire');
  assert.deepEqual([fireRow(weakTo('toFire')).weak, fireRow(plain).weak], [true, false], 'the Stats page says so');
  const foe = (picks) => ({ isPlayer: false, level: 10, career: careerOf(picks), stats: { ...STATS }, activeEffects: [] });
  const foeWeak = savingChance(FIRE, EFFECT_FLAGS.Fire, foe([{ primary: 'criticalWeakness', secondary: 'toFire' }]));
  assert.deepEqual([foeWeak.chance, foeWeak.scale], [savingChance(FIRE, EFFECT_FLAGS.Fire, foe([])).chance - 50, 1], "DFU's for a foe");
});

test('a class Critical Weakness to Paralysis, Disease or Poison takes 30 off the save after its cap, so gear never makes it whole', () => {
  const base = savingChance(POISON, EFFECT_FLAGS.Poison, player());
  const weakTo = (secondary, more) => player([{ primary: 'criticalWeakness', secondary }], more);
  const weak = savingChance(POISON, EFFECT_FLAGS.Poison, weakTo('toPoison'));
  assert.deepEqual([weak.chance, weak.scale], [base.chance - CRITICAL_WEAKNESS_STATUS_SAVE, 1], 'no double for a status');
  const geared = savingChance(POISON, EFFECT_FLAGS.Poison, weakTo('toPoison', { _mods: { resist: { poison: 200 } } }));
  assert.equal(geared.chance, 95 - CRITICAL_WEAKNESS_STATUS_SAVE, 'the best save is 65');
  const para = savingChance(FIRE, EFFECT_FLAGS.Paralysis, weakTo('toParalysis'));
  assert.equal(para.chance, savingChance(FIRE, EFFECT_FLAGS.Paralysis, player()).chance - CRITICAL_WEAKNESS_STATUS_SAVE);
  const sick = savingChance(POISON, EFFECT_FLAGS.Disease, weakTo('toDisease'));
  assert.equal(sick.chance, savingChance(POISON, EFFECT_FLAGS.Disease, player()).chance - CRITICAL_WEAKNESS_STATUS_SAVE);
  assert.equal(savingChance(FIRE, EFFECT_FLAGS.Paralysis, weakTo('toFire')).chance, savingChance(FIRE, EFFECT_FLAGS.Paralysis, player()).chance, "an element's weakness takes nothing off a status");
});

test('Bonus to Hit adds 5 to hit and a tenth of the blow against its group, a class foe is humanoid, and Phobia reads the same group', () => {
  const p = player([{ primary: 'bonusToHit', secondary: 'humanoid' }]);
  // a Nightblade's careerIndex is its class's (5), which the career switch files as an animal
  const nightblade = { isPlayer: false, affinity: 'Human', careerIndex: 5, level: 20, stats: { ...STATS } };
  const rat = { isPlayer: false, affinity: 'Animal', careerIndex: 0, level: 20, stats: { ...STATS } };
  assert.equal(pcaaoEnemyGroup(nightblade), ENEMY_GROUPS.Humanoid);
  assert.equal(pcaaoEnemyGroup(rat), ENEMY_GROUPS.Animals);
  assert.equal(pcaaoBonusToHit(p, nightblade), BONUS_TO_HIT_CHANCE);
  assert.equal(pcaaoBonusToHit(p, rat), 0);
  assert.equal(pcaaoBonusOrPenaltyByEnemyType(p, nightblade, () => 0.5, 40), 4, 'a tenth of 40, at level 20 as at 1');
  assert.equal(pcaaoBonusOrPenaltyByEnemyType(p, nightblade, () => 0.5, 3), 1, 'never under 1');
  assert.equal(pcaaoBonusOrPenaltyByEnemyType(p, rat, () => 0.5, 40), 0);
  const fearful = player([{ primary: 'phobia', secondary: 'humanoid' }]);
  assert.equal(pcaaoBonusOrPenaltyByEnemyType(fearful, nightblade, () => 0.5, 40), -10, "half the foe's level");
  assert.equal(pcaaoBonusToHit(fearful, nightblade), 0);
});

test('the heals and burns scale with the maximum health, never under DFU\'s points; Rapid Healing heals out of a fight', () => {
  assert.equal(regenerateAmount(50, 50), 1);
  assert.equal(regenerateAmount(400, 400), 4);
  assert.equal(rapidHealingAmount(400), 8);
  assert.equal(holyBurnAmount(100), 12);
  assert.equal(holyBurnAmount(1000), 20);
  assert.equal(sunBurnAmount({ maxHealth: 1000 }), 20);
  const p = player([{ primary: 'rapidHealing', secondary: 'general' }], { health: 50, maxHealth: 400 });
  assert.equal(p.career.rapidHealing, RAPID_HEALING.Always);
  setPassiveSpecialsHost({ now: () => 0, isInside: () => true });
  let healed = 0;
  passiveSpecialsMagicRound(p, { nowMinutes: 1, sinks: { heal: (n) => (healed += n), hurt: () => {} } });
  assert.equal(healed, 8, 'a round out of a fight');
  markPlayerHarm({ isPlayer: false });
  assert.equal(rapidHealingNow(p, 0), false, 'not within the calm of a harm');
  _resetHarmMarkForTests();
  assert.equal(rapidHealingNow({ ...p, health: 400 }, 0), false, 'nor at full health');
});

test('Regenerate Health heals every round: 1% of the maximum, 2% while under half', () => {
  assert.equal(regenerateAmount(400, 200), 4, 'at half: 1%');
  assert.equal(regenerateAmount(400, 199), 8, 'under half: 2%');
  assert.equal(regenerateAmount(50, 10), 1, 'never under a point');
  assert.equal(regenerateMostAmount(400), 8, 'its most is the low share');
  const regen = player([{ primary: 'regenerateHealth', secondary: 'general' }], { health: 50, maxHealth: 400 });
  const healed = [];
  const sinks = { heal: (n) => healed.push(n), hurt: () => {} };
  passiveSpecialsMagicRound(regen, { nowMinutes: 1, sinks });
  passiveSpecialsMagicRound({ ...regen, health: 300 }, { nowMinutes: 2, sinks });
  assert.deepEqual(healed, [8, 4], 'one round under half, the next over it');
});

test("Regenerate Health's rounds between rooms: 2% a round until the body passes half, then 1%, never past the maximum", () => {
  assert.equal(regenerateOverRounds(400, 100, 15), 13 * 8 + 2 * 4, 'thirteen rounds of 8 to 204, then two of 4');
  assert.equal(regenerateOverRounds(400, 250, 3), 12);
  assert.equal(regenerateOverRounds(400, 390, 5), 10, 'to the maximum');
  assert.equal(regenerateOverRounds(400, 400, 5), 0, 'full: nothing');
  assert.equal(regenerateOverRounds(400, 100, 0), 0, 'no rounds: nothing');
});

test('the magery disadvantages need Increased Magery beside them', () => {
  const dark = { primary: 'darknessPoweredMagery', secondary: 'unableToUseMagicInDaylight' };
  const more = { primary: 'increasedMagery', secondary: 'intInSpellPoints2' };
  assert.equal(cannotAdd(dark, [], []), true);
  assert.equal(cannotAdd(dark, [], [more]), false);
  assert.equal(mageryUnbacked([dark]), true);
  assert.equal(mageryUnbacked([dark, more]), false);
  assert.equal(cannotAdd({ primary: 'criticalWeakness', secondary: 'toFire' }, [], []), false, 'any other pick is untouched');
});

test('Inability to Regenerate Spell Points: a rest gives none offline, and online brings magicka to half and no further', () => {
  const p = player([{ primary: 'inabilityToRegen', secondary: '' }], { magicka: 10, maxMagicka: 100 });
  assert.equal(restMagickaCeiling(p), 0, 'offline');
  assert.equal(restMagickaGain(p), 0);
  globalThis.location = { search: '?online=1' };
  assert.equal(restMagickaCeiling(p), 50);
  assert.equal(restMagickaGain(p), 12, "an eighth of the pool an hour");
  assert.equal(restMagickaGain(p, 45), 5, 'never past half');
  assert.equal(restMagickaGain(p, 60), 0, 'and never takes any away');
  assert.equal(restMagickaCeiling(player()), 100, 'any other career rests to its maximum');
});

test("the class's Spell Absorption is a roll of 50% where its flag holds", () => {
  const target = player([], { magicka: 0, maxMagicka: 500 });
  target.career.spellAbsorptionFlags = SPELL_ABSORPTION.Always;
  const bolt = { key: 'Damage-Health', settings: { magnitudeBaseMin: 5, magnitudeBaseMax: 5 } };
  const under = (CAREER_ABSORB_CHANCE - 1) / 100;
  const over = CAREER_ABSORB_CHANCE / 100;
  assert.ok(tryAbsorption(bolt, 0, target, { rolls: () => under }) > 0, 'a roll under the chance drinks it');
  assert.equal(tryAbsorption(bolt, 0, target, { rolls: () => over }), 0, 'one at it does not');
});

test('Athleticism runs 10% faster on foot, its pace and the server body both', () => {
  const acrobat = player([{ primary: 'athleticism', secondary: '' }]);
  assert.equal(runStrideOf(acrobat), ATHLETICISM_RUN_SCALE);
  assert.equal(runStrideOf(player()), 1);
  const foot = paceOfSheet(player()).foot;
  assert.ok(Math.abs(paceOfSheet(acrobat).foot - foot * ATHLETICISM_RUN_SCALE) <= 0.01);
  const most = ATHLETICISM_RUN_SCALE + (SUPPORT_MOST.longStride + GEM_EFFECTS.wayfinder.speed) / 100;
  assert.equal(readSeatStats({ stride: 9 }).stride, most, 'a hello claims no more than the stride and the most Long Stride and Wayfinder give');
  assert.equal('stride' in readSeatStats({}), false);
  const record = { speed: 50, running: 30, swimming: 30, stride: 1 };
  assert.equal(boundStats({ speed: 50, running: 30, swimming: 30, stride: 1.1 }, record).stats.stride, 1, "held to the record's");
});

test('a forbidden Hand-to-Hand forbids the fists', () => {
  assert.equal(fistsForbidden(careerOf([{ primary: 'forbiddenWeaponry', secondary: 'handToHand' }])), true);
  assert.equal(fistsForbidden(careerOf([{ primary: 'forbiddenWeaponry', secondary: 'axe' }])), false);
  assert.equal(fistsForbidden(null), false);
});

test("the server credits the career's heals: Regenerate Health's rounds, and Rapid Healing's from the calm past the last harm", () => {
  const sheet = { career: careerOf([{ primary: 'regenerateHealth', secondary: 'inDarkness' }, { primary: 'rapidHealing', secondary: 'inLight' }]) };
  assert.equal(careerRegen(sheet, 400, ROUND_S * 3), 24, 'three rounds at its most: 2% of 400, whatever the health');
  assert.equal(careerRapid(sheet, 400, 0, 20_000, 0), ((20_000 - RAPID_HEALING_CALM_MS) / 1000 / ROUND_S) * 8);
  assert.equal(careerRapid(sheet, 400, 0, 5_000, 0), 0, 'nothing within the calm');
  assert.equal(careerRegen({ career: careerOf([]) }, 400, 100), 0);
});
