// @ts-check
// The name the balance log gives each harm no enemy dealt (src/systems/harmCause.js). Only the log and its dashboard
// show them, so they are English in every language and stay out of the page, which sends a cause's code alone.
import { HARM_CAUSES } from '../../src/systems/harmCause.js';

/** Each cause's name in a log line. @type {Readonly<Record<import('../../src/systems/harmCause.js').HarmCause, string>>} */
export const HARM_CAUSE_NAMES = Object.freeze({
  fall: 'Fall',
  trap: 'Trap',
  drowning: 'Drowning',
  exhaustion: 'Exhaustion',
  sunlight: 'Sunlight',
  holyGround: 'Holy ground',
  poison: 'Poison',
  disease: 'Disease',
  survival: 'Cold, heat or thirst',
  drainedAttribute: 'Drained attribute',
  wornItem: 'Worn item',
  spell: 'Own or lingering spell',
  player: 'Another player',
  bleeding: 'Bleeding',
  dragon: 'Dragon',
  seaSerpent: 'Sea serpent',
  invasion: 'Invasion',
  longFuse: 'Long Fuse',
  bloodCasting: 'Blood Casting',
});

/** Each cause's name by its code. */
const NAME_BY_CODE = new Map(Object.entries(HARM_CAUSES).map(([cause, code]) => [code, HARM_CAUSE_NAMES[/** @type {import('../../src/systems/harmCause.js').HarmCause} */ (cause)]]));

/**
 * The name a log line gives the cause of `code`: a code this build does not know keeps its number, and no code at all
 * is null.
 * @param {number | null | undefined} code
 * @returns {string | null}
 */
export const harmCauseName = (code) => (code == null ? null : (NAME_BY_CODE.get(code) ?? `Cause ${code}`));
