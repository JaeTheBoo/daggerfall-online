// @ts-check
// The page's own skills measured against their paces (src/net/realm/skillPace.js) where `ownMode` says
// `skills:measure`. At each checkpoint the home reads the rise of the page's practice and logs it, with the held time
// it came in and what a pace would hold back. It keeps the page's word: the measure moves nothing but its own record
// on the held clock. The five motion skills keep their own pace (practicePace.js).
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { skillPaceMeasured } from '../../src/net/realm/skillPace.js';
import { SKILLS } from '../../src/systems/skills.js';
import { ownModesNow } from './characterHome.js';

const SKILL_NAMES = Object.freeze(Object.fromEntries(Object.entries(SKILLS).map(([name, id]) => [id, name])));
const MS_A_SECOND = 1000;

/**
 * Counts by slot as a log line says them: each skill's name and its count, in slot order.
 * @param {Record<string, number>} counts
 * @returns {string}
 */
export function skillCountsSaid(counts) {
  return Object.keys(counts)
    .map(Number)
    .sort((a, b) => a - b)
    .map((slot) => `${SKILL_NAMES[slot] ?? slot} ${counts[slot]}`)
    .join(', ');
}

/**
 * A checkpoint's practice measured, where the setting says `skills:measure`: the measure's record moves on the held
 * clock, and a `skills:` line names each skill that rose, the held seconds since the last checkpoint, and what a pace
 * would have held back.
 * @param {any} home the Character @param {any} held the held character @param {any} paged the checkpoint's save
 * @param {boolean} pupil whether a mentor stands by, as the motion pace reads it
 */
export function skillPaceChecked(home, held, paged, pupil) {
  if (ownModesNow(home.env).skills !== 'measure') return;
  const clock = heldOf(held.heldClock) ?? newHeld();
  const now = clock.seconds * MS_A_SECOND;
  const before = clock.sp?.pt ?? now;
  const { state, rise, over } = skillPaceMeasured(clock.sp ?? null, paged?.practice, now, { pupil });
  held.heldClock = { ...held.heldClock, sp: state };
  if (!Object.keys(rise).length) return;
  const seconds = Math.round((now - before) / MS_A_SECOND);
  const heldBack = Object.keys(over).length ? `; a pace holds back ${skillCountsSaid(over)}` : '';
  console.log(`skills: ${held.id} measure rose ${skillCountsSaid(rise)} in ${seconds} s${heldBack}`);
}
