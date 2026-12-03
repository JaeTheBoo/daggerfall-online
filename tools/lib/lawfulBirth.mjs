// @ts-check
// A NEWBORN AS CREATION MAKES ONE, for a fixture's first save. The realm judges a first save's class, stats, maximum
// health and leveling (src/net/realm/birthClass.js), its skills (birthSkillOk) and its book (birthBook.js), so a
// test's or a bot's character is born the way a player's is. The class is one the class builder makes: skills 0 to 4,
// Thaumaturgy and 6 to 11, 25 hit points a level (50 health), every attribute 50, and Increased Magery at one times
// Intelligence (50 magicka). The stats are a typical roll over those attributes, Intelligence kept at 50. Thaumaturgy
// is a major skill, so creation hands the class Buoyancy, the spell the cheat bots' kit holds (gsCheatScenarios.mjs
// kitSave).
import { STOCK_CAREERS } from '../../src/net/realm/stockClassTable.js';
import {
  STAT_DEFAULT,
  buildCustomCareer,
  classAffinityIndex,
  difficultyPoints,
} from '../../src/systems/customClass.js';
import { advDisAdjustment, parseCareerData } from '../../src/systems/specialAdvantages.js';
import { STAT_KEYS_ORDER, rollMaxHealthLevel1, spellPointMultiplier, spellPoints } from '../../src/systems/chargen.js';
import { FATIGUE_MULTIPLIER } from '../../src/systems/statMods.js';
import { SKILL_COUNT, SKILLS } from '../../src/systems/skills.js';
import { ROLLED_START_MIN } from '../../src/systems/levelClimb.js';
import { ONLINE_LEVELING_SYSTEM } from '../../src/systems/oblivionLeveling.js';

/** The class's twelve skills: three primary, three major (Thaumaturgy the third), then six minor. */
export const BIRTH_SKILLS = Object.freeze([0, 1, 2, 3, 4, SKILLS.Thaumaturgy, 6, 7, 8, 9, 10, 11]);
/** A fighting class's twelve, for a bot that must land its blows: a long blade, dodging and the critical strike first.
 *  The class above knows no weapon, and a newborn of it lands one swing in thirty on a bat. */
export const FIGHTER_SKILLS = Object.freeze([
  SKILLS.LongBlade,
  SKILLS.Dodging,
  SKILLS.CriticalStrike,
  SKILLS.Running,
  SKILLS.Medical,
  SKILLS.Swimming,
  SKILLS.Jumping,
  SKILLS.Climbing,
  SKILLS.Stealth,
  SKILLS.Streetwise,
  SKILLS.Etiquette,
  SKILLS.Mercantile,
]);
const CLASS_NAME = 'Wayfarer';
const HIT_POINTS = 25;
const PICKS = Object.freeze([{ primary: 'increasedMagery', secondary: 'intInSpellPoints' }]);
/** Each stat's own creation roll of 0 to 10 over the class's attribute. Intelligence rolls nothing, so magicka stays
 *  50. @type {Readonly<Record<string, number>>} */
const ROLLED = Object.freeze({
  strength: 7,
  intelligence: 0,
  willpower: 4,
  agility: 6,
  endurance: 5,
  personality: 2,
  speed: 8,
  luck: 3,
});
/** The bonus pool creation then hands out (6 to 14 points), spent whole. @type {Readonly<Record<string, number>>} */
const POOL = Object.freeze({ strength: 3, agility: 2, endurance: 4 });
/** The minute of its own clock a newborn was made at, the skill check stamped then; its first save comes two later. */
const BORN_AT = 600_000;
/** The skills creation gives the class: the least each group's roll and pool can give (ROLLED_START_MIN). */
const GROUP_SKILL = Object.freeze({ primary: 30, major: 20, minor: 14, other: 3 });

/** The skills creation gives a career: each group's least, by the career's own lists. @param {any} career */
export function birthSkillsOf(career) {
  const skills = new Array(SKILL_COUNT).fill(GROUP_SKILL.other);
  for (const id of career.primarySkills) skills[id] = GROUP_SKILL.primary;
  for (const id of career.majorSkills) skills[id] = GROUP_SKILL.major;
  for (const id of career.minorSkills) skills[id] = GROUP_SKILL.minor;
  return skills;
}

/** A first save's text for the realm character `id`: the realm takes a first save only when it names its own
 *  character (server-account/src/realm.js firstSaveRefusal). @param {string} text @param {string} id */
export const firstSaveFor = (text, id) => JSON.stringify({ ...JSON.parse(text), characterId: id });

/** A fresh newborn's fields, a new object each call: its class, stats, vitals, skills and leveling. `skills` is the
 *  class's twelve and `name` its name: the fixtures' class, or a fleet's fighting one. */
export function lawfulBirth({ skills: twelve = BIRTH_SKILLS, name = CLASS_NAME } = {}) {
  const attributes = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, STAT_DEFAULT]));
  const points = difficultyPoints(
    HIT_POINTS,
    PICKS.reduce((n, p) => n + advDisAdjustment(p.primary, p.secondary), 0),
  );
  const career = parseCareerData(
    buildCustomCareer({ name, hp: HIT_POINTS, skills: [...twelve], stats: attributes, points }),
    PICKS,
  );
  const stats = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, attributes[k] + ROLLED[k] + (POOL[k] ?? 0)]));
  const skills = birthSkillsOf(career);
  const maxHealth = rollMaxHealthLevel1(career);
  const maxMagicka = spellPoints(stats.intelligence, spellPointMultiplier(career.abilityFlagsAndSpellPointsBitfield));
  return {
    level: 1,
    careerIndex: classAffinityIndex(twelve, STOCK_CAREERS),
    career,
    stats,
    maxHealth,
    health: maxHealth,
    maxMagicka,
    magicka: maxMagicka,
    fatigue: (stats.strength + stats.endurance) * FATIGUE_MULTIPLIER,
    skills,
    startingLevelUpSkillSum: ROLLED_START_MIN,
    currentLevelUpSkillSum: ROLLED_START_MIN,
    levelingSystem: ONLINE_LEVELING_SYSTEM,
    levelProgress: 0,
    levelRollUp: 0,
    classicMinutes: BORN_AT + 2,
    lastSkillCheckTime: BORN_AT,
  };
}
