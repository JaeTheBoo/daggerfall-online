// @ts-check
// The Mastery Scroll read: one mastered skill undone. The skill goes back to 100 and frees its group's slot, its
// climb past 100 leaves the level's sum, and a path built on it is cleared. Each level that climb earned is taken
// back with its health roll and five attribute points the player chooses, since no record says where they went.
// The page reads the plan before it asks; the judge runs the same rule on the home's copy (realmActRules.js).
import { forgetMasteryPractice, isMasteredSkill, masteredSkills } from '../masterSkills.js';
import { SKILL_SOFT_CAP } from '../skillSoftcap.js';
import { SKILL_NAMES, levelUpSkillSum } from '../skills.js';
import { heldSum, sumsFinite } from '../levelClimb.js';
import { checkForLevelUp, earnedLevel } from '../advancement.js';
import { levelRollsAt } from '../levelUpAct.js';
import { hitPointsPerLevelUp } from '../chargen.js';
import { ONLINE_BONUS_POOL } from '../levelEven.js';
import { LEVEL_CAP } from '../levelCap.js';
import { usesVirtueLeveling } from '../oblivionLeveling.js';
import { refreshOnlineLayer } from '../renownLayer.js';
import { STAT_KEYS_ORDER } from '../statMods.js';
import { pathOf } from '../arcanePaths.js';
import { martialPathOf } from '../martialPaths.js';
import { progressWhole } from '../skillActs.js';
import { scrollsHeld } from '../../net/scrollLaw.js';
import { takeScroll } from './scrolls.js';
import { t } from '../textManager.js';

/** The most levels one read takes back: every level above the first. */
export const MASTERY_LEVELS_MOST = LEVEL_CAP - 1;
/** The most attribute points one read gives back: five for each of those levels. */
export const MASTERY_GIVE_BACK_MOST = MASTERY_LEVELS_MOST * ONLINE_BONUS_POOL;
/** The lowest an attribute may fall to with no class base to read. */
const ATTRIBUTE_FLOOR_LEAST = 1;
/** The least a maximum health can fall to. */
const HEALTH_LEAST = 1;

/**
 * What a read on one skill does, worked out before it is made.
 * @typedef {{ id: number, lost: number, level: number, pool: number, health: number, sum: number, floors: number[],
 *   paths: { family: 'arcane' | 'martial', name: string }[] }} MasteryReadPlan
 */

/** The slots a mastered skill keeps its climb past 100 in. */
const CLIMB_SLOTS = Object.freeze(['skillUses', 'skillProgress']);

/**
 * Why a Mastery Scroll cannot be read on skill `id` now, or null: no scroll in the pack, a skill not mastered, a
 * character on another leveling, or sums that are not numbers.
 * @param {any} entity @param {unknown} id
 */
export function masteryScrollRefusal(entity, id) {
  if (scrollsHeld(entity?.items, 'mastery') <= 0) return t('scrolls.mastery.none', 'You do not carry a Mastery Scroll.');
  if (!Number.isInteger(id) || !isMasteredSkill(entity, id))
    return t('scrolls.mastery.notMastered', 'That skill is not mastered.');
  if (usesVirtueLeveling(entity)) return t('realm.act.levelUp.virtue', 'This character levels up another way.');
  if (!sumsFinite(entity)) return t('levelup.refuse.sums', 'Your skills cannot be read. Load your character again first.');
  return null;
}

/**
 * The lowest each attribute may give back to, in STAT_KEYS_ORDER: the class's own base, the least a creation rolls
 * (chargen.js rollStats).
 * @param {any} entity
 */
export function attributeFloors(entity) {
  return STAT_KEYS_ORDER.map((key) => {
    const base = entity?.career?.[key];
    return Number.isFinite(base) && base >= ATTRIBUTE_FLOOR_LEAST ? Math.trunc(base) : ATTRIBUTE_FLOOR_LEAST;
  });
}

/** The points attribute `index` holds above its floor. @param {any} stats @param {number[]} floors @param {number} index */
export const pointsAbove = (stats, floors, index) =>
  Math.max(0, Math.trunc((stats?.[STAT_KEYS_ORDER[index]] ?? 0) - floors[index]));

/** The character as the read would leave its masteries and skills, a view over it that writes nothing. @param {any} entity @param {number} id */
function undoneView(entity, id) {
  const view = Object.create(entity);
  view.masteredSkills = masteredSkills(entity).filter((skill) => skill !== id);
  view.skills = entity.skills.map((value, skill) => (skill === id && value > SKILL_SOFT_CAP ? SKILL_SOFT_CAP : value));
  return view;
}

/** The paths a read on skill `id` clears: each held path whose pair holds it. @param {any} entity @param {number} id */
function pathsBuiltOn(entity, id) {
  /** @type {{ family: 'arcane' | 'martial', name: string }[]} */
  const paths = [];
  const arcane = pathOf(entity);
  if (arcane?.schools.includes(id)) paths.push({ family: 'arcane', name: arcane.name });
  const martial = martialPathOf(entity);
  if (martial?.skills.includes(id)) paths.push({ family: 'martial', name: martial.name });
  return paths;
}

/**
 * The maximum health levels `from` + 1 to `to` added: each one's seeded roll (levelUpAct.js levelRollsAt) at the
 * Endurance the character holds now, so earning the level again gives the same back.
 * @param {any} entity @param {number} from @param {number} to
 */
function healthOfLevels(entity, from, to) {
  let health = 0;
  for (let level = from + 1; level <= to; level++) {
    const roll = hitPointsPerLevelUp(entity.career, entity.stats?.endurance ?? 0, levelRollsAt(entity, level));
    if (Number.isFinite(roll)) health += roll;
  }
  return health;
}

/**
 * What reading a Mastery Scroll on skill `id` would do, changing nothing; null where it is refused
 * (masteryScrollRefusal). The stored sum loses what the skill's climb past 100 adds to it now. The levels above the one
 * that sum earns are taken back (`lost`), with `pool` points to give back: five a level, or fewer only where the
 * attributes hold fewer above their floors.
 * @param {any} entity @param {number} id @returns {MasteryReadPlan | null}
 */
export function masteryReadPlan(entity, id) {
  if (masteryScrollRefusal(entity, id)) return null;
  const view = undoneView(entity, id);
  const drop = levelUpSkillSum(entity) - levelUpSkillSum(view);
  view.currentLevelUpSkillSum = heldSum(entity) - drop;
  const levelNow = Number.isSafeInteger(entity.level) && entity.level >= 1 ? entity.level : 1;
  const lost = Math.max(0, levelNow - earnedLevel(view));
  const floors = attributeFloors(entity);
  let above = 0;
  for (let index = 0; index < STAT_KEYS_ORDER.length; index++) above += pointsAbove(entity.stats, floors, index);
  return {
    id,
    lost,
    level: levelNow - lost,
    pool: Math.min(lost * ONLINE_BONUS_POOL, above),
    health: healthOfLevels(entity, levelNow - lost, levelNow),
    sum: view.currentLevelUpSkillSum,
    floors,
    paths: pathsBuiltOn(entity, id),
  };
}

/**
 * Why the points `give` cannot be given back for `plan`, or null: eight whole numbers, none taking an attribute below
 * its floor, adding up to the plan's pool.
 * @param {any} entity @param {MasteryReadPlan} plan @param {unknown} give
 */
export function giveBackRefusal(entity, plan, give) {
  if (!Array.isArray(give) || give.length !== STAT_KEYS_ORDER.length || !give.every((n) => Number.isSafeInteger(n) && n >= 0))
    return t('levelup.refuse.spread', 'Those points do not add up.');
  let total = 0;
  for (let index = 0; index < give.length; index++) {
    if (give[index] > pointsAbove(entity.stats, plan.floors, index))
      return t('scrolls.mastery.floor', 'No attribute can go below the starting value of your class.');
    total += give[index];
  }
  if (total !== plan.pool)
    return t('scrolls.mastery.points', 'Choose {pool, plural, one {# point} other {# points}} to give back.', { pool: plan.pool });
  return null;
}

/**
 * The words for a read made: the skill back at 100, the paths cleared and the level it left.
 * @param {MasteryReadPlan} plan
 */
export function masteryReadText(plan) {
  const lines = [t('scrolls.mastery.done', '{skill} is no longer mastered and stands at 100.', { skill: SKILL_NAMES[plan.id] })];
  for (const path of plan.paths)
    lines.push(t('scrolls.mastery.donePath', 'Your specialization {name} is cleared.', { name: path.name }));
  if (plan.lost > 0) lines.push(t('scrolls.mastery.doneLevel', 'You are now level {level, number}.', { level: plan.level }));
  return lines.join(' ');
}

/** The skill as one never mastered: out of the masteries, at 100 at most, its climb's practice gone. @param {any} entity @param {number} id */
function undoSkill(entity, id) {
  entity.masteredSkills = masteredSkills(entity).filter((skill) => skill !== id);
  if (entity.skills[id] > SKILL_SOFT_CAP) entity.skills[id] = SKILL_SOFT_CAP;
  progressWhole(entity);
  for (const key of CLIMB_SLOTS) if (Array.isArray(entity[key]) && id < entity[key].length) entity[key][id] = 0;
  forgetMasteryPractice(entity, id);
}

/** The levels `plan` takes back: the level, each one's health roll and the points `give`. @param {any} entity @param {MasteryReadPlan} plan @param {number[]} give */
function takeLevelsBack(entity, plan, give) {
  entity.level = plan.level;
  STAT_KEYS_ORDER.forEach((key, index) => {
    entity.stats[key] -= give[index];
  });
  const raw = Number.isFinite(entity.rawMaxHealth) ? entity.rawMaxHealth : entity.maxHealth;
  entity.maxHealth = Math.max(HEALTH_LEAST, raw - plan.health);
  if (Number.isFinite(entity.health) && entity.health > entity.maxHealth) entity.health = entity.maxHealth;
}

/**
 * The read act (actKinds.js masteryScroll): `a.id` the skill, `a.n` the levels the page's plan takes back and `a.s` the
 * points given back for them. Refused where the plan the rule works out now differs, so a screen left open over a
 * raise never gives back the wrong points. One scroll leaves the pack.
 * @param {any} entity @param {any} a @returns {{ ok: boolean, text: string }}
 */
export function readMasteryScroll(entity, a) {
  const why = masteryScrollRefusal(entity, a?.id);
  if (why) return { ok: false, text: why };
  const plan = /** @type {MasteryReadPlan} */ (masteryReadPlan(entity, a.id));
  if (a.n !== plan.lost) return { ok: false, text: t('scrolls.mastery.moved', 'Your levels changed. Open the scroll again.') };
  const giveWhy = giveBackRefusal(entity, plan, a.s);
  if (giveWhy) return { ok: false, text: giveWhy };
  takeScroll(entity.items, 'mastery');
  undoSkill(entity, plan.id);
  for (const path of plan.paths) entity[path.family === 'arcane' ? 'arcanePath' : 'martialPath'] = null;
  entity.currentLevelUpSkillSum = plan.sum;
  if (plan.lost > 0) takeLevelsBack(entity, plan, a.s);
  entity.readyToLevelUp = false;
  entity.pendingLevel = null;
  entity.pendingBonusPool = null;
  checkForLevelUp(entity);
  refreshOnlineLayer(entity, { keepHealth: true });
  return { ok: true, text: masteryReadText(plan) };
}
