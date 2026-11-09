// @ts-check
// The realm acts that move a skill (net/realm/actKinds.js): the raise at a rest's end or a journey's arrival, a hall's
// training session and a quest's lesson. Each reads the character's own clock, `lastGameMinutes` (the save's on the
// judge, the world tick's on the page), and never a clock the act carries. A session's roll is seeded by the home
// (`a.r`, a keyed hash the page cannot know ahead), so waiting, moving a clock or practising rolls nothing again.
import { raiseSkills, skillCheckWait, SKILL_ADVANCEMENT_MULTIPLIER } from './advancement.js';
import { usesVirtueLeveling } from './oblivionLeveling.js';
import { tallySkill } from './skills.js';
import { trainSkill, trainingTooSoon, tooSkilledToTrain } from './guild/guildServiceActions.js';
import { TRAINING_SKILLS, TEMPLE_TRAINING_SKILLS } from './guild/guildServices.js';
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

/** A session's uses of skill `k`: 10 to 20, times the skill's own factor (TrainSkill, TrainPc). @param {number} k @param {() => number} roll */
const sessionTally = (k, roll) => (10 + Math.floor(roll() * 11)) * (SKILL_ADVANCEMENT_MULTIPLIER[k] ?? 1);

/**
 * The raise: DFU's pass on the character's clock, which needs more than six hours since the last. The level-up stays
 * its own act, so the pass never spends a level here, and only the classic leveling is played online.
 * @param {any} entity
 */
export function raiseRule(entity) {
  const minutes = minutesOf(entity);
  if (!entity.chargenDone || usesVirtueLeveling(entity) || skillCheckWait(entity, minutes) > 0) return refused();
  // an act's lists go whole, and a save that never passed 100 holds no progress yet: the pass's own start for it
  if (!Array.isArray(entity.skillProgress)) entity.skillProgress = new Array(entity.skillUses?.length ?? 35).fill(0);
  raiseSkills(entity, minutes, () => 0, () => {});
  return { ok: true, text: '' };
}

/**
 * A hall's training session (`a.g` the hall, `a.k` the skill), on the home's roll: DFU's stamp, then the tally.
 * @param {any} entity @param {any} a
 */
export function trainRule(entity, a) {
  if (!sessionSeed(a.r) || trainWhy(entity, a.g, a.k, minutesOf(entity))) return refused();
  const { tally } = trainSkill(entity, a.k, minutesOf(entity), seededRolls(`train:${a.r}`));
  tallySkill(entity, a.k, tally);
  return { ok: true, text: '' };
}

/**
 * A quest's lesson (`a.k`), on the home's roll: a session's tally with no cap and no hall. It stamps no training mark
 * of its own; the held clock's gate is the one it shares with training.
 * @param {any} entity @param {any} a
 */
export function lessonRule(entity, a) {
  if (!sessionSeed(a.r)) return refused();
  tallySkill(entity, a.k, sessionTally(a.k, seededRolls(`lesson:${a.r}`)));
  return { ok: true, text: '' };
}
