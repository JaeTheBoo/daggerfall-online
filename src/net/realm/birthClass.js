// @ts-check
// A newborn realm character's class at its first save: its career and career index, its stats, its maximum health and
// its leveling. The server keeps all of them from the first save on (saveOwners.js), so a class forged here would stay.
// A stock class is the career creation hands out, number for number (stockClassTable.js). A custom class is rebuilt
// from what its flags say was picked, with the class builder's own functions, and must come out the same. Every class
// and roll the creator can make passes; nothing else does.
import { STOCK_CAREERS } from './stockClassTable.js';
import { bareCareer, canonical } from './saveOwners.js';
import {
  HP_MIN,
  HP_MAX,
  DIFFICULTY_MIN,
  DIFFICULTY_MAX,
  FREE_EDIT_MIN,
  FREE_EDIT_MAX,
  difficultyPoints,
  advancementMultiplier,
  buildCustomCareer,
  classAffinityIndex,
} from '../../systems/customClass.js';
import {
  MAX_ITEMS,
  advDisAdjustment,
  classSpecials,
  parseCareerData,
  secondaryListFor,
} from '../../systems/specialAdvantages.js';
import {
  STAT_KEYS_ORDER,
  STAT_MAX_BONUS_ROLL,
  STAT_MAX_BONUS_POOL,
  rollMaxHealthLevel1,
} from '../../systems/chargen.js';
import { MAX_STAT_VALUE } from '../../systems/statMods.js';
import { SKILL_COUNT } from '../../systems/skills.js';
import { ONLINE_LEVELING_SYSTEM } from '../../systems/oblivionLeveling.js';
import { BLOOD_MAX } from '../../systems/legacy/legacyLaw.js';

/** The longest custom class name: the builder's box takes a character while it holds fewer than 31 (ui/chargen.js
 *  NAME_MAX_CHARACTERS), and that last character may take two UTF-16 units. */
export const CLASS_NAME_MAX = 32;
/** The picks whose flag holds one value, so a later pick of the kind writes over an earlier one (parseCareerData).
 *  The earlier pick leaves no flag, only its cost in the multiplier. */
const OVERWRITTEN = Object.freeze(['rapidHealing', 'spellAbsorption', 'regenerateHealth']);

const record = (/** @type {unknown} */ value) => !!value && typeof value === 'object' && !Array.isArray(value);
const absentOr = (/** @type {unknown} */ value, /** @type {unknown} */ want) => value == null || value === want;

/** Three primary, three major and six minor skills, twelve different skills in all. @param {any} career */
function skillListsOk(career) {
  const groups = [career.primarySkills, career.majorSkills, career.minorSkills];
  if (!groups.every((group, i) => Array.isArray(group) && group.length === [3, 3, 6][i])) return false;
  const ids = groups.flat();
  return ids.every((id) => Number.isInteger(id) && id >= 0 && id < SKILL_COUNT) && new Set(ids).size === ids.length;
}

/**
 * Whether `saved` is a multiplier the builder stores for these picks: its formula over the hit points and the picks'
 * costs, the tally inside the builder's bounds. An overwritten pick may have cost points and left no flag, so any
 * set of the other choices of a kind read back counts too, within the seven picks a list holds.
 * @param {unknown} saved @param {number} hitPoints @param {ReturnType<typeof classSpecials>} picks
 */
function multiplierOk(saved, hitPoints, picks) {
  const cost = (/** @type {typeof picks} */ list) =>
    list.reduce((n, pick) => n + advDisAdjustment(pick.primary, pick.secondary), 0);
  const adv = picks.filter((pick) => pick.kind === 'advantage');
  const dis = picks.filter((pick) => pick.kind === 'disadvantage');
  if (dis.length > MAX_ITEMS) return false;
  const hidden = adv
    .filter((pick) => OVERWRITTEN.includes(pick.primary))
    .flatMap((pick) =>
      (secondaryListFor(pick.primary) ?? [])
        .filter((secondary) => secondary !== pick.secondary)
        .map((secondary) => advDisAdjustment(pick.primary, secondary)),
    );
  for (let set = 0; set < 1 << hidden.length; set++) {
    const taken = hidden.filter((_, i) => set & (1 << i));
    if (adv.length + taken.length > MAX_ITEMS) continue;
    const points = difficultyPoints(hitPoints, cost(adv) + taken.reduce((a, b) => a + b, 0), cost(dis));
    if (points >= DIFFICULTY_MIN && points <= DIFFICULTY_MAX && advancementMultiplier(points) === saved) return true;
  }
  return false;
}

/**
 * Whether a career is one the class builder makes: a name, 4 to 30 hit points a level, twelve skills, eight
 * attributes of 10 to 75, and flags and a multiplier the picks it reads back give. The attributes need not sum to
 * 400: the builder's hidden pool reset (Ctrl-U) lets a class out with points kept back or overspent. A Project Legacy
 * birth may inherit a parent's class with skills swapped, so its skills need not pick its index.
 * @param {Record<string, any>} career @param {number} index @param {boolean} legacy
 */
function customOk(career, index, legacy) {
  const { name, hitPointsPerLevel: hitPoints } = career;
  if (typeof name !== 'string' || name.length < 1 || name.length > CLASS_NAME_MAX) return false;
  if (!Number.isInteger(hitPoints) || hitPoints < HP_MIN || hitPoints > HP_MAX) return false;
  if (!skillListsOk(career)) return false;
  /** @type {Record<string, number>} */
  const stats = {};
  for (const k of STAT_KEYS_ORDER) {
    const value = career[k];
    if (!Number.isInteger(value) || value < FREE_EDIT_MIN || value > FREE_EDIT_MAX) return false;
    stats[k] = value;
  }
  const skills = [...career.primarySkills, ...career.majorSkills, ...career.minorSkills];
  const picks = classSpecials(career);
  const built = parseCareerData(buildCustomCareer({ name, hp: hitPoints, skills, stats }), picks);
  built.advancementMultiplier = career.advancementMultiplier;
  if (canonical(built) !== canonical(career) || !multiplierOk(career.advancementMultiplier, hitPoints, picks))
    return false;
  return legacy || index === classAffinityIndex(skills, STOCK_CAREERS);
}

/**
 * Whether stats are ones some creation roll gives: each stat a class's attribute and 0 to 10, and a pool of up to 14
 * points on any of them, none past 100. The stats screen's Load Roll brings back a roll saved under another class,
 * and a custom class's attributes run 10 to 75, so the roll is held to every class's reach, not this one's. A Project
 * Legacy birth adds its blood, up to BLOOD_MAX a stat. An honest pool can come out short, so only its top is held.
 * @param {unknown} stats @param {boolean} legacy
 */
function statsOk(stats, legacy) {
  if (!record(stats)) return false;
  const byKey = /** @type {Record<string, unknown>} */ (stats);
  if (Object.keys(byKey).length !== STAT_KEYS_ORDER.length) return false;
  const free = FREE_EDIT_MAX + STAT_MAX_BONUS_ROLL + (legacy ? BLOOD_MAX : 0);
  let pool = 0;
  for (const k of STAT_KEYS_ORDER) {
    const value = /** @type {number} */ (byKey[k]);
    if (!Number.isInteger(value) || value < FREE_EDIT_MIN || value > MAX_STAT_VALUE) return false;
    pool += Math.max(0, value - free);
  }
  return pool <= STAT_MAX_BONUS_POOL;
}

/**
 * Why a newborn's class is none creation makes, or null: its career and index ('class'), stats no creation roll gives
 * ('stats'), a maximum health other than the class's first ('health'), or leveling other than an online
 * character's ('leveling'). A Project Legacy birth (`legacy`) carries its blood on its stats and may inherit a class
 * with skills swapped.
 * @param {any} save @param {{ legacy?: boolean }} [o]
 */
export function birthClassRefusal(save, { legacy = false } = {}) {
  const index = save?.careerIndex;
  if (!Number.isInteger(index) || index < 0 || index >= STOCK_CAREERS.length) return 'class';
  const bare = bareCareer(save.career);
  if (!record(bare)) return 'class';
  const { swapped, ...career } = /** @type {Record<string, any>} */ (bare);
  if (swapped !== undefined && !(legacy && swapped === true)) return 'class';
  const stock = STOCK_CAREERS[index];
  const asStock = swapped
    ? { ...career, primarySkills: stock.primarySkills, majorSkills: stock.majorSkills, minorSkills: stock.minorSkills }
    : career;
  const isStock = canonical(asStock) === canonical(stock) && skillListsOk(career);
  if (!isStock && !customOk(career, index, legacy)) return 'class';
  if (!statsOk(save.stats, legacy)) return 'stats';
  if (save.maxHealth !== rollMaxHealthLevel1(career)) return 'health';
  if (!absentOr(save.levelingSystem, ONLINE_LEVELING_SYSTEM)) return 'leveling';
  if (!absentOr(save.levelProgress, 0) || !absentOr(save.levelRollUp, 0)) return 'leveling';
  return null;
}
