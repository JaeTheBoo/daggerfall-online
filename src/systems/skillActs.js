// @ts-check
// The realm acts that move a skill (net/realm/actKinds.js): the raise at a rest's end or a journey's arrival, a hall's
// training session and a quest's lesson. Each reads the character's own clock, `lastGameMinutes` (the save's on the
// judge, the world tick's on the page), and never a clock the act carries. A session's roll is seeded by the home
// (`a.r`, a keyed hash the page cannot know ahead), so waiting, moving a clock or practising rolls nothing again.
import { raiseSkills, skillCheckWait, SKILL_ADVANCEMENT_MULTIPLIER } from './advancement.js';
import { usesVirtueLeveling } from './oblivionLeveling.js';
import { tallySkill } from './skills.js';
import { trainSkill, trainingTooSoon, tooSkilledToTrain, trainingPriceAt } from './guild/guildServiceActions.js';
import { TRAINING_SKILLS, TEMPLE_TRAINING_SKILLS, trainingMax } from './guild/guildServices.js';
import { templeOf } from './guild/guildVariants.js';
import { permanentSkillValue } from './skills.js';
import { totalGoldAmount, deductGold } from './court.js';
import {
  rrRefinedTrainingOn,
  rrSetting,
  rrTrainingCost,
  rrIntensiveCost,
  rrIntensiveOffered,
  RR_INTENSIVE_SKILL_POINTS,
} from './roleplayRealism/rrRealism.js';
import { actPlaceOf } from './actPlace.js';
import { BUILDING_TYPES } from '../world/buildingNames.js';
import { chapterFactorRefusal, hallFactionOfKey } from './chapterAct.js';
import { GUILDS, membershipOf, activeMemberships, isMember } from './guild/guilds.js';
import { seededRolls } from './seededRolls.js';
import { t } from './textManager.js';
import { sessionSeed } from '../net/realm/actKinds.js';

/** A hall's key: a divine's name for a temple, a guild's for a guild (guildServices.js trainingSkills). */
export const hallKey = (/** @type {unknown} */ v) =>
  typeof v === 'string' && (Object.hasOwn(TEMPLE_TRAINING_SKILLS, v) || Object.hasOwn(TRAINING_SKILLS, v));
/** The hall's key of `guild`, the record the hall's windows hold. @param {any} guild */
export const hallKeyOf = (guild) => (guild?.divine ? String(guild.divine) : String(guild?.name ?? ''));

/** The rule's own refusal: the page asks only what it allows, so a judge's refusal is a forged ask's. */
const refused = () => ({ ok: false, text: t('realm.act.refused', 'The realm refused this change. Try again later.') });
const poorText = () => t('realm.act.trainGold', 'You cannot afford the training.');
/** The buildings a hall stands in: a guild's hall, a temple. */
const HALL_BUILDING = BUILDING_TYPES.GuildHall;
const TEMPLE_BUILDING = BUILDING_TYPES.Temple;
const minutesOf = (/** @type {any} */ entity) => Math.max(0, Math.floor(Number(entity.lastGameMinutes) || 0));

/**
 * Why hall `g` would not train skill `k` now, or null: `skill` a skill it does not train, `member` a guild's hall for a
 * player not in the guild (the membership is the page's word until quests are the server's), `skilled` a value past
 * training's cap, `soon` inside the twelve hours on the character's clock.
 * @param {any} entity @param {unknown} g @param {number} k @param {number} minutes
 * @returns {'skill' | 'member' | 'skilled' | 'soon' | null}
 */
export function trainWhy(entity, g, k, minutes) {
  if (!hallKey(g)) return 'skill';
  const key = /** @type {string} */ (g);
  const temple = Object.hasOwn(TEMPLE_TRAINING_SKILLS, key);
  /** @type {readonly number[] | undefined} */
  const list = temple
    ? TEMPLE_TRAINING_SKILLS[/** @type {keyof typeof TEMPLE_TRAINING_SKILLS} */ (key)]
    : TRAINING_SKILLS[/** @type {keyof typeof TRAINING_SKILLS} */ (key)];
  if (!list?.includes(k)) return 'skill';
  const guild = temple ? null : GUILDS[/** @type {keyof typeof GUILDS} */ (key)];
  if (!temple && !(guild && isMember(membershipOf(activeMemberships(entity), guild)))) return 'member';
  if (tooSkilledToTrain(entity, null, k)) return 'skilled';
  if (trainingTooSoon(entity, minutes)) return 'soon';
  return null;
}

/** The hall record of key `g`: a temple's for a divine, else the guild's. @param {string} g */
const hallGuild = (g) => templeOf(g) ?? GUILDS[/** @type {keyof typeof GUILDS} */ (g)] ?? null;

/**
 * Why hall `a.g` is not where the act's seat stands (the judge's run), or null. A guild's hall is its guild's own
 * building. A temple's building names a child of its divine's faction, which the judge does not read, so any temple
 * takes a divine's key; a building the files do not name takes the hall's word, and so does a hall whose guild they
 * do not name. @param {any} a
 */
export function hallSeatRefusal(a) {
  const place = actPlaceOf(a);
  if (place === null) return null;
  if (!place || place.kind !== 'interior') return 'seat';
  const b = place.building;
  if (!b) return null;
  const hall = b.type === HALL_BUILDING || b.type === TEMPLE_BUILDING;
  if (b.factionId == null) return hall ? null : 'seat';
  if (b.factionId === hallFactionOfKey(a.g)) return null;
  return b.type === TEMPLE_BUILDING && templeOf(a.g) ? null : hall ? 'hall' : 'seat';
}

/**
 * Whether the act's seat is a building the judge's files give no type (a pack-laid one, one past the Bay): no hall a
 * session could be asked in, so a session there trains nothing. @param {any} a
 */
export const untypedSeat = (a) => {
  const place = actPlaceOf(a);
  return !!place && place.kind === 'interior' && !place.building;
};

/**
 * A session's price at hall `a.g` (`a.f` its band, `a.x` 1 for an intensive one), or null when the hall offers no
 * such session: DFU's price with the band, and Refined Training's where it is on (rrRealism.js). An intensive session
 * is offered only under it, and only on a skill four or more below training's cap. @param {any} entity @param {any} a
 */
export function trainPrice(entity, a) {
  const guild = typeof a?.g === 'string' ? hallGuild(a.g) : null;
  if (!guild) return null;
  const membership = membershipOf(activeMemberships(entity), guild);
  const level = entity.level ?? 1;
  const base = trainingPriceAt(membership, level, typeof a.f === 'number' ? a.f : 1);
  const intensive = a.x === 1;
  if (!rrRefinedTrainingOn()) return intensive ? null : base;
  const max = trainingMax();
  const skill = permanentSkillValue(entity, a.k);
  const cost = rrTrainingCost(base, skill, max, rrSetting('RefinedTraining.variableTrainingPrice') === true);
  if (!intensive) return cost;
  return rrIntensiveOffered(rrSetting('RefinedTraining.intensiveTraining') === true, skill, max) ? rrIntensiveCost(cost, level) : null;
}

/** A session's uses of skill `k`: 10 to 20, times the skill's own factor (TrainSkill, TrainPc). @param {number} k @param {() => number} roll */
const sessionTally = (k, roll) => (10 + Math.floor(roll() * 11)) * (SKILL_ADVANCEMENT_MULTIPLIER[k] ?? 1);

/**
 * The raise: DFU's pass on the character's clock, which needs more than six hours since the last. The level-up stays
 * its own act, so the pass never spends a level here, and only the classic leveling is played online. The uses a
 * pass the held clock refused would have read (`a.o`, the home's) pass first, as that pass would have, and the pass
 * then weighs only the uses gained since.
 * @param {any} entity @param {any} [a]
 */
export function raiseRule(entity, a = {}) {
  const minutes = minutesOf(entity);
  if (!entity.chargenDone || usesVirtueLeveling(entity) || skillCheckWait(entity, minutes) > 0) return refused();
  // an act's lists go whole, and a save that never passed 100 holds no progress yet: the pass's own start for it
  if (!Array.isArray(entity.skillProgress)) entity.skillProgress = new Array(entity.skillUses?.length ?? 35).fill(0);
  if (Array.isArray(a?.o)) owedPass(entity, a.o, minutes);
  raiseSkills(entity, minutes, () => 0, () => {});
  return { ok: true, text: '' };
}

/**
 * The pass a refused raise owes: each skill weighs the uses it held then (`owed`), or fewer if it holds fewer now, and
 * gets back what it gained since. The check's stamp is left for the pass that follows.
 * @param {any} entity @param {number[]} owed @param {number} minutes
 */
function owedPass(entity, owed, minutes) {
  const uses = entity.skillUses;
  const gained = uses.map((/** @type {number} */ n, /** @type {number} */ i) => Math.max(0, n - (owed[i] ?? 0)));
  for (let i = 0; i < uses.length; i++) uses[i] = Math.min(uses[i], owed[i] ?? 0);
  const stamp = entity.lastSkillCheckTime;
  raiseSkills(
    entity,
    minutes,
    () => 0,
    () => {},
  );
  entity.lastSkillCheckTime = stamp;
  for (let i = 0; i < uses.length; i++) uses[i] += gained[i];
}

/**
 * A hall's training session (`a.g` the hall, `a.k` the skill), on the home's roll: paid at its price (trainPrice), at
 * the hall the seat stands in, a building of a type the files name, and its chapter's band, then DFU's stamp and the
 * tally.
 * @param {any} entity @param {any} a
 */
export function trainRule(entity, a) {
  if (!sessionSeed(a.r) || trainWhy(entity, a.g, a.k, minutesOf(entity)) || hallSeatRefusal(a) || untypedSeat(a)) return refused();
  const band = chapterFactorRefusal(a, 'training', { hall: hallFactionOfKey(a.g) });
  if (band) return { ok: false, text: band };
  const price = trainPrice(entity, a);
  if (price == null) return refused();
  if (totalGoldAmount(entity) < price) return { ok: false, text: poorText() };
  deductGold(entity, price);
  // TrainSkillIntense: four permanent points, then the fifth session; its four days are the page's own clock
  if (a.x === 1 && entity.skills && typeof entity.skills === 'object') entity.skills[a.k] = permanentSkillValue(entity, a.k) + RR_INTENSIVE_SKILL_POINTS;
  const { tally } = trainSkill(entity, a.k, minutesOf(entity), seededRolls(`train:${a.r}`));
  pupilOf(entity, a);
  tallySkill(entity, a.k, tally);
  return { ok: true, text: '' };
}

/** A pupil's session: the mentor the home's relay vouched for (`a.u`) stands by the tally (skills.js pupilUses). */
const pupilOf = (/** @type {any} */ entity, /** @type {any} */ a) => {
  if (Number.isSafeInteger(a?.u) && a.u > 0) entity._pupil = { mentor: a.u };
};

/**
 * A quest's lesson (`a.k`), on the home's roll: a session's tally with no cap and no hall. It stamps no training mark
 * of its own; the held clock's gate is the one it shares with training.
 * @param {any} entity @param {any} a
 */
export function lessonRule(entity, a) {
  if (!sessionSeed(a.r)) return refused();
  pupilOf(entity, a);
  tallySkill(entity, a.k, sessionTally(a.k, seededRolls(`lesson:${a.r}`)));
  return { ok: true, text: '' };
}
