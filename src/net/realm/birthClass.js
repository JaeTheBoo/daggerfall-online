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
  mageryUnbacked,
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
import { bloodGift } from '../../systems/legacy/legacyLaw.js';
import { keptListsOf } from '../../systems/skillSwapKept.js';

/** The longest custom class name: the builder's box takes a character while it holds fewer than 31 (ui/chargen.js
 *  NAME_MAX_CHARACTERS), and that last character may take two UTF-16 units. */
export const CLASS_NAME_MAX = 32;
/** The picks whose flag holds one value, so a later pick of the kind writes over an earlier one (parseCareerData).
 *  The earlier pick leaves no flag, only its cost in the multiplier. */
const OVERWRITTEN = Object.freeze(['rapidHealing', 'spellAbsorption', 'regenerateHealth']);

/**
 * What the server holds of an heir's realm parent: the parent's kept save's career, career index, stats, skills and the
 * lists its swaps gave up (server-account/src/realm.js realmParentOf).
 * @typedef {{ career?: unknown, careerIndex?: unknown, stats?: unknown, skills?: unknown, swappedFrom?: unknown }} Heir
 */

const record = (/** @type {unknown} */ value) => !!value && typeof value === 'object' && !Array.isArray(value);
const absentOr = (/** @type {unknown} */ value, /** @type {unknown} */ want) => value == null || value === want;
/** No lists given up: a newborn has made no swap. @param {unknown} value */
const noneGivenUp = (value) => value == null || (Array.isArray(value) && value.length === 0);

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
 * attributes of 10 to 75, flags and a multiplier the picks it reads back give, no magery disadvantage without Increased
 * Magery, and the index its skills pick. The
 * attributes need not sum to 400: the builder's hidden pool reset (Ctrl-U) lets a class out with points kept back or
 * overspent.
 * @param {Record<string, any>} career @param {number} index
 */
function customOk(career, index) {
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
  if (mageryUnbacked(picks)) return false;
  const built = parseCareerData(buildCustomCareer({ name, hp: hitPoints, skills, stats }), picks);
  built.advancementMultiplier = career.advancementMultiplier;
  if (canonical(built) !== canonical(career) || !multiplierOk(career.advancementMultiplier, hitPoints, picks))
    return false;
  return index === classAffinityIndex(skills, STOCK_CAREERS);
}

/** The index Project Legacy records for a parent's career (family.js careerFields): its own when it is one of the
 *  eighteen, else the first. @param {unknown} index */
const recordedIndex = (index) =>
  Number.isInteger(index) && /** @type {number} */ (index) >= 0 && /** @type {number} */ (index) < STOCK_CAREERS.length
    ? /** @type {number} */ (index)
    : 0;
/** A career's fields but its three skill lists, as one text. @param {Record<string, any>} career */
const withoutLists = (career) =>
  canonical({ ...career, primarySkills: undefined, majorSkills: undefined, minorSkills: undefined });
/** A career's three skill lists, as one text. @param {Record<string, any>} career */
const listsOf = (career) => canonical([career.primarySkills, career.majorSkills, career.minorSkills]);

/**
 * Whether a newborn's class is the one its realm parent hands down (family.js careerFields and inheritCareer): the
 * index the line records for the parent, and the parent's kept career whole but for its skill lists. A swap stays only
 * when the parent's career is swapped, since nothing clears the flag. The lists are the parent's own, or lists its
 * swaps gave up: an heir recorded before a swap carries the lists its parent held then. So a class an older build or
 * a DOS import made passes as its parent kept it.
 * @param {Record<string, any>} career @param {unknown} swapped @param {number} index @param {Heir} heir
 */
function inheritedOk(career, swapped, index, heir) {
  const parent = bareCareer(heir.career);
  if (index !== recordedIndex(heir.careerIndex) || !record(parent)) return false;
  const { swapped: parentSwapped, ...kept } = /** @type {Record<string, any>} */ (parent);
  if (swapped !== undefined && !(swapped === true && parentSwapped === true)) return false;
  if (withoutLists(career) !== withoutLists(kept) || !skillListsOk(career)) return false;
  const lists = listsOf(career);
  return lists === listsOf(kept) || keptListsOf(heir.swappedFrom).some((given) => canonical(given) === lists);
}

/**
 * Whether stats are ones some creation roll gives: each stat a class's attribute and 0 to 10, and a pool of up to 14
 * points on any of them, none past 100. The stats screen's Load Roll brings back a roll saved under another class,
 * and a custom class's attributes run 10 to 75, so the roll is held to every class's reach, not this one's. An heir
 * adds on each stat the blood its realm parent's kept stat hands down. An honest pool can come out short, so only its
 * top is held.
 * @param {unknown} stats @param {unknown} parentStats the realm parent's kept stats, or null for a newborn with none
 */
function statsOk(stats, parentStats) {
  if (!record(stats)) return false;
  const byKey = /** @type {Record<string, unknown>} */ (stats);
  if (Object.keys(byKey).length !== STAT_KEYS_ORDER.length) return false;
  const parent = /** @type {Record<string, unknown>} */ (record(parentStats) ? parentStats : {});
  let pool = 0;
  for (const k of STAT_KEYS_ORDER) {
    const value = /** @type {number} */ (byKey[k]);
    if (!Number.isInteger(value) || value < FREE_EDIT_MIN || value > MAX_STAT_VALUE) return false;
    pool += Math.max(0, value - (FREE_EDIT_MAX + STAT_MAX_BONUS_ROLL + bloodGift(parent[k])));
  }
  return pool <= STAT_MAX_BONUS_POOL;
}

/**
 * Why a newborn's class is none creation makes, or null: its career and index ('class'), stats no creation roll gives
 * ('stats'), a maximum health other than the class's first ('health'), or leveling other than an online
 * character's ('leveling'). An heir of a realm parent (`heir`) carries the blood its parent's kept stats hand down,
 * and may carry the class its parent hands down. A newborn has given up no skill lists.
 * @param {any} save @param {{ heir?: Heir | null }} [o]
 */
export function birthClassRefusal(save, { heir = null } = {}) {
  const index = save?.careerIndex;
  if (!Number.isInteger(index) || index < 0 || index >= STOCK_CAREERS.length) return 'class';
  const bare = bareCareer(save.career);
  if (!record(bare)) return 'class';
  const { swapped, ...career } = /** @type {Record<string, any>} */ (bare);
  const isStock = canonical(career) === canonical(STOCK_CAREERS[index]) && skillListsOk(career);
  const plain = swapped === undefined && (isStock || customOk(career, index));
  if (!plain && !(heir && inheritedOk(career, swapped, index, heir))) return 'class';
  if (!noneGivenUp(save.swappedFrom)) return 'class';
  if (!statsOk(save.stats, heir?.stats ?? null)) return 'stats';
  if (save.maxHealth !== rollMaxHealthLevel1(career)) return 'health';
  if (!absentOr(save.levelingSystem, ONLINE_LEVELING_SYSTEM)) return 'leveling';
  if (!absentOr(save.levelProgress, 0) || !absentOr(save.levelRollUp, 0)) return 'leveling';
  return null;
}
