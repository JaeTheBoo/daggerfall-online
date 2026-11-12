// @ts-check
// What a page says of how its body moved, beside each pose it sends (net/realm/stepLaw.js): a count of the times the
// game itself put the body somewhere (`jp`), for a while after each, and the top pace an accelerated journey ran at
// (`tv`), for a while after it ran. A page with nobody near says a pose only once a minute, so each word is said for
// longer than that: the relay's next pose still carries it. A pose that says neither keeps the bytes it always had.
import { onBodyPlaced } from '../player/motor.js';
import { timeScale } from '../systems/timeScale.js';
import { STEP_PACE_MAX, STEP_PLACED_MAX, STEP_SAY_MS } from './realm/stepLaw.js';

/** The placement count and until when it is said, and the top pace held and until when. */
let said = { placed: 0, until: 0, pace: 1, paceUntil: 0 };

/** The game put the body somewhere: counted, round past its top and never to nothing. @param {number} [now] */
export function bodyPlaced(now = Date.now()) {
  said = { ...said, placed: (said.placed % STEP_PLACED_MAX) + 1, until: now + STEP_SAY_MS };
}
// every mode's motor is the player's body: the dungeon's, the street's and the world's each place it
onBodyPlaced(() => bodyPlaced());

/** The pose's step words now. @param {number} [now] @returns {{ jp?: number, tv?: number }} */
export function stepWords(now = Date.now()) {
  if (now >= said.paceUntil) said.pace = 1;
  const pace = Math.min(STEP_PACE_MAX, Math.ceil(timeScale()));
  // the top pace stands for its while; a slower one takes its place only once that has run out
  if (pace > 1 && pace >= said.pace) said = { ...said, pace, paceUntil: now + STEP_SAY_MS };
  return { ...(said.placed > 0 && now < said.until ? { jp: said.placed } : {}), ...(said.pace > 1 ? { tv: said.pace } : {}) };
}

/** For the tests: nothing said yet. */
export function _resetStepSay() {
  said = { placed: 0, until: 0, pace: 1, paceUntil: 0 };
}
