// The vampire's day: in the sun it burns as a Damage from Sunlight class does, and its stats stand a quarter down.
// Out of the sun they stand a quarter up, past 100 if need be. A day never zeroes a stat (a live 0 kills - killIfAnyLiveStatZero). The skills'
// +30, holy ground's burn, the feeding and the rest it gates, and the travel rules stay DFU's.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  createVampirismCurse, vampirismMagicRound, vampireStatSign, vampireStatAmount, liveRaceTemplate, racialFastTravelBlock, racialRestBlock,
  VAMPIRE_STATS, VAMPIRE_STAT_SHARE, VAMPIRE_SKILL_MOD, SUNLIGHT_TRAVEL_TEXT, VAMPIRE_HOOD_TEXT, NOT_SATED_TEXT_ID,
} from '../../src/systems/vampirism.js';
import { VAMPIRE_CLANS } from '../../src/systems/infection.js';
import { liveStat, killIfAnyLiveStatZero, REFRESH_MODS_DELAY } from '../../src/systems/statMods.js';
import { passiveSpecialsMagicRound, setPassiveSpecialsHost, sunBurnAmount, SUN_DAMAGE_AMOUNT, HOLY_DAMAGE_AMOUNT } from '../../src/systems/passiveSpecials.js';
import { SPECIAL_ABILITY_BITS } from '../../src/systems/specialAdvantages.js';
import { MINUTES_PER_DAY } from '../../src/systems/gameDate.js';

const DAY = 400;   // a classic day number, far from the start
const at = (hour, minute = 0) => DAY * MINUTES_PER_DAY + hour * 60 + minute;
const mortal = (stats = {}) => ({
  isPlayer: true, name: 'Mac', race: 'Breton', gender: 'male', level: 10,
  stats: { strength: 60, intelligence: 50, willpower: 50, agility: 60, endurance: 60, personality: 50, speed: 60, luck: 50, ...stats },
  activeEffects: [], spells: [], health: 100, maxHealth: 100,
});
const vampire = (clan = VAMPIRE_CLANS.Lyrezi, stats = {}, now = at(19)) => {
  const p = mortal(stats);
  createVampirismCurse(p, clan, { now });
  return p;
};

test('VAMP-DAY: the curse moves a quarter of each of the character\'s own stats - up by night, down by day, 06:00 to 18:00 by the hour', () => {
  for (const [h, m] of [[0, 0], [5, 59], [18, 0], [23, 59]]) assert.equal(vampireStatSign(at(h, m)), 1, `${h}:${m} is night`);
  for (const [h, m] of [[6, 0], [12, 0], [17, 59]]) assert.equal(vampireStatSign(at(h, m)), -1, `${h}:${m} is day`);
  assert.equal(VAMPIRE_STAT_SHARE, 0.25);
  const amount = (n, over = {}) => vampireStatAmount({ stats: { strength: n }, ...over }, 'strength');
  assert.deepEqual([amount(60), amount(63), amount(100), amount(0)], [15, 16, 25, 0], 'whole points, rounded');
  assert.equal(amount(80, { _mentor: { statCut: { strength: 20 } } }), 15, 'mentor mode\'s overlay is the stat');
});

test('VAMP-DAY: the round sets the seven stats (and an Anthotis mind) by the clock\'s hour, and by night lifts their cap; the skills keep their +30', () => {
  const p = vampire(VAMPIRE_CLANS.Anthotis);
  vampirismMagicRound(p, { nowMinutes: at(12) });
  for (const stat of VAMPIRE_STATS) assert.equal(p.racialOverride.statMods[stat], -Math.round(p.stats[stat] / 4), `${stat} by day`);
  assert.equal(p.racialOverride.statMods.intelligence, -13, 'the Anthotis mind dims with the rest');
  assert.deepEqual(p.racialOverride.statMaxMods, {}, 'the day lifts no cap');
  assert.equal(p.racialOverride.skillMods[Object.keys(p.racialOverride.skillMods)[0]], VAMPIRE_SKILL_MOD, 'the skills are the curse\'s day and night');
  assert.deepEqual([liveStat(p, 'strength'), liveStat(p, 'intelligence')], [45, 37]);
  vampirismMagicRound(p, { nowMinutes: at(22) });
  for (const stat of VAMPIRE_STATS) assert.equal(p.racialOverride.statMods[stat], Math.round(p.stats[stat] / 4), `${stat} by night`);
  assert.deepEqual(p.racialOverride.statMaxMods, p.racialOverride.statMods, 'the night lifts each cap by its gain');
  assert.deepEqual([liveStat(p, 'strength'), liveStat(p, 'intelligence')], [75, 63]);
  const lyrezi = vampire(VAMPIRE_CLANS.Lyrezi);
  vampirismMagicRound(lyrezi, { nowMinutes: at(12) });
  assert.equal(lyrezi.racialOverride.statMods.intelligence, undefined, 'only the Anthotis touch the mind');
});

test('VAMP-DAY: a day never kills - a quarter never takes a stat to 0, a drain with it stops at 1 - and the night keeps its whole gain past 100', () => {
  const p = vampire(VAMPIRE_CLANS.Lyrezi, { luck: 15, personality: 20, speed: 1 });
  vampirismMagicRound(p, { nowMinutes: at(9) });
  assert.deepEqual([liveStat(p, 'luck'), liveStat(p, 'personality'), liveStat(p, 'speed')], [11, 15, 1]);
  let hurt = 0;
  assert.equal(killIfAnyLiveStatZero(p, { hurt: (n) => { hurt += n; } }, REFRESH_MODS_DELAY + 0.01), false, 'no dawn death');
  assert.equal(hurt, 0);
  // a drain between two rounds: the day's penalty yields to it, never below the live 1
  p.activeEffects.push({ kind: 'drainAttribute', stat: 'strength', magnitude: 45 });
  assert.equal(liveStat(p, 'strength'), 1, '60 - 45 = 15, and the day\'s 15 takes it to 1, not 0');
  vampirismMagicRound(p, { nowMinutes: at(21) });
  assert.deepEqual([liveStat(p, 'luck'), liveStat(p, 'strength')], [19, 30]);
  // the cap rises with the night's gain, so a strong vampire keeps all of it
  const strong = vampire(VAMPIRE_CLANS.Lyrezi, { strength: 95, agility: 100 });
  vampirismMagicRound(strong, { nowMinutes: at(21) });
  assert.deepEqual([liveStat(strong, 'strength'), liveStat(strong, 'agility')], [119, 125]);
  strong.activeEffects.push({ kind: 'fortifyAttribute', stat: 'strength', magnitude: 50 });
  assert.equal(liveStat(strong, 'strength'), 124, 'a Fortify on top stops at the lifted cap');
});

test('VAMP-DAY: the sun burns a vampire as it burns a sun-cursed CAREER - half under a hood, never indoors - and holy ground burns the vampire', () => {
  const prev = setPassiveSpecialsHost({ isInside: () => false, inPrison: () => false, isHolyPlace: () => false });
  try {
    const noon = at(12);   // on the 4-round cadence
    assert.equal(noon % 4, 0);
    const v = vampire();
    assert.equal(v.racialOverride.sunDamage, true);
    let hurt = 0;
    passiveSpecialsMagicRound(v, { nowMinutes: noon, sinks: { hurt: (n) => { hurt += n; } } });
    assert.equal(hurt, sunBurnAmount(v), 'a burn at noon, outside');
    assert.equal(hurt, SUN_DAMAGE_AMOUNT, 'never under DFU\'s 12');
    const career = mortal();
    career.career = { abilityFlagsAndSpellPointsBitfield: SPECIAL_ABILITY_BITS.sunDamage };
    let burnt = 0;
    passiveSpecialsMagicRound(career, { nowMinutes: noon, sinks: { hurt: (n) => { burnt += n; } } });
    assert.equal(burnt, hurt, 'the curse and the career burn alike');
    setPassiveSpecialsHost({ isInside: () => true, isHolyPlace: () => true });
    hurt = 0;
    passiveSpecialsMagicRound(v, { nowMinutes: noon, sinks: { hurt: (n) => { hurt += n; } } });
    assert.equal(hurt, HOLY_DAMAGE_AMOUNT, 'indoors the sun cannot reach, and a temple burns a vampire');
  } finally { setPassiveSpecialsHost(prev); }
});

test('VAMP-DAY: the sheet lists damage from sunlight and holy places, and the travel and feeding rules stand', () => {
  const v = vampire();
  const race = liveRaceTemplate(v);
  assert.equal(race.specialAbilities & SPECIAL_ABILITY_BITS.sunDamage, SPECIAL_ABILITY_BITS.sunDamage, 'the sun on the sheet');
  assert.equal(race.specialAbilities & SPECIAL_ABILITY_BITS.holyDamage, SPECIAL_ABILITY_BITS.holyDamage);
  assert.deepEqual(racialFastTravelBlock(v, at(12)), { text: SUNLIGHT_TRAVEL_TEXT, hint: VAMPIRE_HOOD_TEXT }, 'no fast travel by day - bare-headed (VAMP-HOOD)');
  assert.equal(racialFastTravelBlock(v, at(22)), null);
  assert.deepEqual(racialRestBlock(v, at(19) + MINUTES_PER_DAY + 1), { textId: NOT_SATED_TEXT_ID }, 'an unfed vampire cannot rest');
});
