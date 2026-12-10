// @ts-check
// A newborn realm character's makeup at its first save: what character creation makes, and nothing past it. After
// the first save the server keeps these fields (saveOwners.js), so this is the one time the page names them. A customs
// character brings the makeup it earned offline, and customs measures it instead (server-account/src/realm.js).
import { RACES } from '../../systems/races.js';
import { SKILL_COUNT } from '../../systems/skills.js';
import {
  SKILL_DEFAULT_MIN,
  SKILL_DEFAULT_MAX,
  PRIMARY_SKILL_MIN,
  MAJOR_SKILL_MIN,
  MINOR_SKILL_MIN,
  SKILL_BONUS_ROLL_MAX,
  BONUS_POOL_PER_SKILL_GROUP,
} from '../../systems/chargen.js';
import { HEARTH_MAX } from '../../systems/legacy/legacyLaw.js';
import { keptListsOf } from '../../systems/skillSwapKept.js';
import { PACED, newPractice, practiceClaim } from './practicePace.js';
import { LOAN_AMNESTY } from './realmGoldLaw.js';
import { deedsOfHouses } from '../homeLaw.js';
import { rewardBookEmpty } from './rewardBook.js';

/** The reflex settings character creation offers: 0, very high, to 4, very low. */
const REFLEX_MAX = 4;
/** The biography's six modifiers. */
export const BIOGRAPHY_MODS = Object.freeze([
  'biographyResistDiseaseMod',
  'biographyResistMagicMod',
  'biographyAvoidHitMod',
  'biographyResistPoisonMod',
  'biographyFatigueMod',
  'biographyReactionMod',
]);
/** The range the game's biography files give a modifier: -10, -5, or none. */
export const BIOGRAPHY_MIN = -10;
export const BIOGRAPHY_MAX = 0;

const absent = (/** @type {unknown} */ v) => v == null;
/** A bank account as creation opens one: no gold, no loan, no due date and no default. @param {any} a */
const accountBlank = (a) =>
  a == null || (typeof a === 'object' && !a.accountGold && !a.loanTotal && !a.loanDueDate && a.hasDefaulted !== true);
/** Whether a save's decor refunds are none. @param {unknown} v */
const nonePaid = (v) =>
  absent(v) || (typeof v === 'object' && !Array.isArray(v) && Object.keys(/** @type {object} */ (v)).length === 0);

/**
 * Why a newborn's bank is none creation opens, or null. The server keeps the accounts, deeds and ship from the first
 * save on, so a newborn starts with blank accounts, no deed, no ship, no decor paid, no loan's due date and the
 * amnesty every new save carries. @param {any} save
 */
function bankBirthRefusal(save) {
  const accounts = save.bankAccounts;
  if (!absent(accounts) && !(Array.isArray(accounts) && accounts.every(accountBlank))) return 'accounts';
  if (!absent(save.houses) && !(Array.isArray(save.houses) && deedsOfHouses(save.houses).length === 0)) return 'deeds';
  if (!absent(save.ownedShip) && save.ownedShip !== -1) return 'ship';
  if (!absent(save.shipCrossed) && save.shipCrossed !== false) return 'ship';
  if (!nonePaid(save.sceneDecorPaid)) return 'decor';
  if (!absent(save.loanHeldDue) && save.loanHeldDue !== 0) return 'accounts';
  const amnesty = save.loanAmnesty;
  if (!absent(amnesty) && amnesty !== 0 && amnesty !== LOAN_AMNESTY) return 'accounts';
  return null;
}

/**
 * Why a newborn's paid services are none creation makes, or null: no coven's prince drawn, no room rented and an empty
 * book, since only the services' acts write them from the first save on. @param {any} save
 */
export function serviceBirthRefusal(save) {
  const unset = (/** @type {unknown} */ v) => absent(v) || v === 0;
  if (!unset(save.daedraSummonDay) || !unset(save.daedraSummonIndex)) return 'summon';
  if (!absent(save.rentedRooms) && !(Array.isArray(save.rentedRooms) && save.rentedRooms.length === 0)) return 'rooms';
  if (!rewardBookEmpty(save.rewardBook)) return 'book';
  return null;
}

const raceOk = (/** @type {unknown} */ race) => typeof race === 'string' && Object.hasOwn(RACES, race);

/**
 * Why a newborn's makeup is none character creation makes, or null: a mastery, a path (or a path's mirror in the
 * career, which a restore reads where the path's own field is left out), a prompt already asked, reflexes, a race or
 * a biography modifier out of creation's range, a held clock or a night slept, or a bank creation does not open
 * (bankBirthRefusal). A field left out is creation's default.
 * @param {any} save
 */
export function birthMakeupRefusal(save) {
  // the home starts the held clock at the first checkout, and a newborn has slept no night it could take
  if (!absent(save.held)) return 'held';
  if (!absent(save.restNightAt)) return 'night';
  const m = save.masteredSkills;
  if (!absent(m) && !(Array.isArray(m) && m.length === 0)) return 'masteries';
  if (!absent(save.arcanePath) || !absent(save.martialPath)) return 'paths';
  if (save.career?.arcaneMirror?.path != null || save.career?.martialMirror?.path != null) return 'paths';
  if (save.pathPrompted === true || save.martialPrompted === true) return 'prompts';
  const r = save.reflexes;
  if (!absent(r) && !(Number.isInteger(r) && r >= 0 && r <= REFLEX_MAX)) return 'reflexes';
  if (!absent(save.race) && !raceOk(save.race)) return 'race';
  if (!absent(save.raceId) && !(raceOk(save.race) && save.raceId === RACES[save.race])) return 'race';
  for (const k of BIOGRAPHY_MODS) {
    const v = save[k];
    if (!absent(v) && !(Number.isInteger(v) && v >= BIOGRAPHY_MIN && v <= BIOGRAPHY_MAX)) return 'biography';
  }
  return bankBirthRefusal(save) ?? serviceBirthRefusal(save);
}

/** Real milliseconds in a minute of the character's own clock online: 12 game minutes a real minute (net/wire.js
 *  ONLINE_MINUTES_PER_MS, pinned by test). */
export const OWN_MINUTE_MS = 5000;
/** The most uses a tally keeps of a skill (skills.js addUses). */
const USES_MAX = 20_000;
/** Each class group's floor: primary, major, minor (chargen.js rollSkills). */
const FLOORS = Object.freeze([PRIMARY_SKILL_MIN, MAJOR_SKILL_MIN, MINOR_SKILL_MIN]);

/**
 * The hearths an heir's realm parent may have handed down, one for each career it held: the current one, or one its
 * swaps gave up, since the line recorded it before any swap. Each is that career's primary and major skills, a gift of
 * `floor(parent / 20)` held to 0..3 (family.js hearthOf). @param {any} heir @returns {Map<number, number>[]}
 */
function hearthsOf(heir) {
  const career = heir?.career ?? {};
  const careers = [
    [career.primarySkills, career.majorSkills],
    ...keptListsOf(heir?.swappedFrom).map((e) => e.slice(0, 2)),
  ];
  const skills = Array.isArray(heir?.skills) ? heir.skills : [];
  return careers.map((lists) => {
    /** @type {Map<number, number>} */
    const gift = new Map();
    for (const id of lists.flatMap((list) => (Array.isArray(list) ? list.filter(Number.isInteger) : []))) {
      const v = Math.min(HEARTH_MAX, Math.max(0, Math.floor((Number(skills[id]) || 0) / 20)));
      if (v > 0) gift.set(id, v);
    }
    return gift;
  });
}

/** The most game minutes a first save may stand past creation's stamps on the skill check and a session: six hours. */
const BIRTH_CLOCK_MINUTES = 360;

/**
 * Why a newborn's skills are none creation makes, or null. A skill outside the class rolls 3 to 6, and a class skill
 * its group's floor plus up to 3, with the group's pool of 6 on any of its skills ('skills'). An heir (`heir`) may
 * carry one of its realm parent's hearths over the roll (hearthsOf). The skill check and any session were
 * stamped at creation, at most six hours back ('clock'), and no progress is past 100 ('progress'). The server's skills
 * hold at most their pace's uses since then, and the page's are its word ('uses').
 * @param {any} save @param {{ heir?: any }} [o]
 */
export function birthSkillsRefusal(save, { heir = null } = {}) {
  const skills = save?.skills;
  const c = save?.career;
  const groups = [c?.primarySkills, c?.majorSkills, c?.minorSkills];
  if (!Array.isArray(skills) || skills.length !== SKILL_COUNT || !groups.every(Array.isArray)) return 'skills';
  /** @type {Map<number, number>} */
  const groupOf = new Map();
  groups.forEach((list, g) => list.forEach((/** @type {number} */ id) => groupOf.set(id, g)));
  const hearths = heir ? [new Map(), ...hearthsOf(heir)] : [new Map()];
  if (!hearths.some((hearth) => rolledOk(skills, groupOf, hearth))) return 'skills';
  const now = save.classicMinutes;
  const since = (/** @type {unknown} */ at) => (Number.isFinite(at) && Number.isFinite(now) ? now - Number(at) : NaN);
  const checked = since(save.lastSkillCheckTime);
  if (!(checked >= 0 && checked <= BIRTH_CLOCK_MINUTES)) return 'clock';
  const trained = save.timeOfLastSkillTraining == null ? 0 : since(save.timeOfLastSkillTraining);
  if (!(trained >= 0 && trained <= BIRTH_CLOCK_MINUTES)) return 'clock';
  if (!absent(save.skillProgress)) return 'progress';
  return usesRefusal(save.skillUses, checked);
}

/**
 * Whether `skills` are a roll creation gives, each above it by no more than `hearth` hands it: outside the class 3 to
 * 6, in a group its floor plus up to 3, and each group's pool of 6.
 * @param {number[]} skills @param {Map<number, number>} groupOf @param {Map<number, number>} hearth
 */
function rolledOk(skills, groupOf, hearth) {
  const pools = [0, 0, 0];
  for (let i = 0; i < SKILL_COUNT; i++) {
    const v = skills[i];
    if (!Number.isInteger(v)) return false;
    const rolled = v - (hearth.get(i) ?? 0);
    const g = groupOf.get(i);
    if (g === undefined) {
      if (v < SKILL_DEFAULT_MIN || rolled > SKILL_DEFAULT_MAX) return false;
    } else {
      if (v < FLOORS[g]) return false;
      pools[g] += Math.max(0, rolled - FLOORS[g] - SKILL_BONUS_ROLL_MAX);
    }
  }
  return pools.every((n) => n <= BONUS_POOL_PER_SKILL_GROUP);
}

/**
 * Why a newborn's uses are none its first minutes give, or null: whole counts within the tally's clamp, and the
 * paced skills' no more than the pace takes over `minutes` of the own clock. The creation stamp is floored to the
 * minute, so one minute more is counted. @param {unknown} uses @param {number} minutes
 */
function usesRefusal(uses, minutes) {
  if (absent(uses)) return null;
  if (!Array.isArray(uses) || uses.length !== SKILL_COUNT) return 'uses';
  if (!uses.every((n) => Number.isSafeInteger(n) && n >= 0 && n <= USES_MAX)) return 'uses';
  const counts = Object.fromEntries(PACED.map((i) => [i, uses[i]]));
  const { take } = practiceClaim(newPractice(), counts, (minutes + 1) * OWN_MINUTE_MS, null);
  return PACED.every((i) => uses[i] === 0 || take[i] === uses[i]) ? null : 'uses';
}
