// @ts-check
// A NEWBORN AS CREATION MAKES ONE, for a fixture's first save. The realm judges a first save's class, stats, maximum
// health and leveling (src/net/realm/birthClass.js) and its skills (birthSkillOk), so a test's or a bot's character is
// born the way a player's is. The class is one the class builder makes, picked so the fixtures keep the numbers they
// had: skills 0 to 11, 25 hit points a level (50 health), every attribute 50 with nothing rolled, and Increased Magery
// at one times Intelligence (50 magicka).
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
import { SKILL_COUNT } from '../../src/systems/skills.js';
import { ROLLED_START_MIN } from '../../src/systems/levelClimb.js';
import { ONLINE_LEVELING_SYSTEM } from '../../src/systems/oblivionLeveling.js';

/** The class's twelve skills: three primary, three major, then six minor. */
export const BIRTH_SKILLS = Object.freeze([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
const CLASS_NAME = 'Wayfarer';
const HIT_POINTS = 25;
const PICKS = Object.freeze([{ primary: 'increasedMagery', secondary: 'intInSpellPoints' }]);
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

/** A fresh newborn's fields, a new object each call: its class, stats, vitals, skills and leveling. */
export function lawfulBirth() {
  const stats = Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, STAT_DEFAULT]));
  const points = difficultyPoints(
    HIT_POINTS,
    PICKS.reduce((n, p) => n + advDisAdjustment(p.primary, p.secondary), 0),
  );
  const career = parseCareerData(
    buildCustomCareer({ name: CLASS_NAME, hp: HIT_POINTS, skills: [...BIRTH_SKILLS], stats, points }),
    PICKS,
  );
  const skills = birthSkillsOf(career);
  const maxHealth = rollMaxHealthLevel1(career);
  const maxMagicka = spellPoints(stats.intelligence, spellPointMultiplier(career.abilityFlagsAndSpellPointsBitfield));
  return {
    level: 1,
    careerIndex: classAffinityIndex(BIRTH_SKILLS, STOCK_CAREERS),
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
  };
}
