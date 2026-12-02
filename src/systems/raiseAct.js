// @ts-check
// The raise through the character's home (skillActs.js raiseRule). At a rest's end or a journey's arrival the page asks
// the `raise` act, the judge runs DFU's pass on the server's uses, and the page then shows what the answer moved in the
// pass's own order: each raise line, a milestone past 100 or the mastery of a primary on 100, then the level-up. A
// refusal is silent, since the uses wait on the server for the next pass. An ask the realm did not keep is asked once
// more, and the act waits for the next checkpoint to land before it goes.
import { doAct, actThroughHome } from './realmActs.js';
import { setSkillRecentlyIncreased } from './skills.js';
import { checkForLevelUp } from './advancement.js';
import { milestoneAt, SKILL_SOFT_CAP } from './skillSoftcap.js';
import { ACT_NOT_KEPT } from '../net/realm/actKinds.js';
import { heldWaitMs } from './heldWaits.js';
import { t } from './textManager.js';
import { hudText } from './notify.js';

/** @typedef {(entity: any, minutes?: number, rolls?: () => number, onLevelUp?: ((e: any) => unknown) | null,
 *  onMastery?: ((id: number) => void) | null, onRaise?: ((id: number) => void) | null,
 *  onMilestone?: ((id: number, ms: any) => void) | null) => number[]} Pass */

/** What a told pass compares against: each skill's value before the ask. @param {any} entity */
export const passBefore = (entity) => ({ skills: Array.isArray(entity.skills) ? [...entity.skills] : [] });

/**
 * A pass with raiseSkills's arguments that runs nothing: it shows the raise the realm made since `before`. Each skill
 * that rose, in skill order, is marked and said, with its milestone past 100 or, for a primary on exactly 100, its
 * mastery. Then the level-up the pass's tail asks, and only through the host's own door: the level is its own act.
 * @param {{ skills: unknown[] }} before @returns {Pass}
 */
export function toldPass(before) {
  return (entity, _minutes, _rolls, onLevelUp = null, onMastery = null, onRaise = null, onMilestone = null) => {
    /** @type {number[]} */
    const raised = [];
    const skills = Array.isArray(entity.skills) ? entity.skills : [];
    for (let i = 0; i < skills.length; i++) {
      const was = Number(before.skills[i] ?? 0);
      const now = Number(skills[i] ?? 0);
      if (!(now > was)) continue;
      setSkillRecentlyIncreased(entity, i);
      raised.push(i);
      onRaise?.(i);
      const ms = was >= SKILL_SOFT_CAP ? milestoneAt(now) : null;
      if (ms) onMilestone?.(i, ms);
      else if (now === 100 && entity.career?.primarySkills?.includes(i)) onMastery?.(i);
    }
    if (checkForLevelUp(entity)) onLevelUp?.(entity);
    return raised;
  };
}

/** A refusal that says the realm did not keep the ask: away, busy or with no checkpoint yet. @param {unknown} why */
const notKept = (why) => why === 'offline' || (typeof why === 'string' && ACT_NOT_KEPT.includes(why));

/** The line for a raise the home's wait holds, by the minutes the home told are left. @param {number} ms */
export const raiseWaitLine = (ms) => {
  const m = Math.ceil(Math.max(0, ms) / 60_000);
  return m > 0
    ? t('realm.raise.wait', 'Your skills can rise again in about {minutes, plural, one {# minute} other {# minutes}}. What you earned is kept.', { minutes: m })
    : t('realm.raise.nextRest', 'Your skills can rise at your next rest. What you earned is kept.');
};
function raiseWaitSaid() {
  try {
    hudText(raiseWaitLine(heldWaitMs('raise')));
  } catch (e) {
    console.warn('[realm] the raise wait was not said', e);
  }
}

/**
 * The raise asked of the home, and `present` run with the told pass once it is kept. False when no home plays the
 * character: the page then runs DFU's pass itself. @param {any} entity @param {(pass: Pass) => unknown} present
 * @param {boolean} [again] whether an ask the realm did not keep is asked once more
 */
export function raiseThroughHome(entity, present, again = true) {
  if (!actThroughHome()) return false;
  const before = passBefore(entity);
  let done = false;
  const took = (/** @type {import('./realmActs.js').ActAnswer} */ out) => {
    if (done || out.why === 'timeout') return true;
    done = true;
    if (out.ok) present(toldPass(before));
    // the home's raise wait holds it: said, with the wait the home told beside its answer
    else if (out.why === 'soon') raiseWaitSaid();
    else if (again && notKept(out.why)) raiseThroughHome(entity, present, false);
    return true;
  };
  doAct(entity, 'raise', {}, { onLate: took }).then(took, () => {});
  return true;
}
