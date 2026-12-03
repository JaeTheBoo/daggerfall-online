// @ts-check
// What a page says of how its body moved, beside each pose it sends (net/realm/stepLaw.js): a count of the times the
// game itself put the body somewhere (`jp`), for a while after each, and the top pace an accelerated journey ran at
// (`tv`), for a while after it ran. A page with nobody near says a pose only once a minute, so each word is said for
// longer than that: the relay's next pose still carries it. A pose that says neither keeps the bytes it always had.
import { onBodyPlaced, liveBody } from '../player/motor.js';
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

/** How many of the places the body stood as it said a pose are kept, to be put back to one. */
export const STEP_TRAIL_MAX = 512;
/** Each pose said, with the body that stood and where it stood less its origin's shifts, the newest last.
 *  @type {{ x: number, y: number, z: number, body: any, at: [number, number, number] }[]} */
let trail = [];

/** A pose is about to be said: where the live body stands is kept beside it. @param {{ x: number, y: number, z: number }} pose */
export function poseTrailed(pose) {
  const body = liveBody();
  if (!body?.pos || ![pose?.x, pose?.y, pose?.z].every(Number.isFinite)) return;
  const o = body.origin ?? [0, 0, 0];
  trail.push({ x: pose.x, y: pose.y, z: pose.z, body, at: [body.pos[0] - o[0], body.pos[1] - o[1], body.pos[2] - o[2]] });
  if (trail.length > STEP_TRAIL_MAX) trail = trail.slice(-STEP_TRAIL_MAX);
}

/**
 * A room's word that the body is put back at the pose `p` (server/src/stepWatch.js): the body is placed where it
 * stood when it said the pose nearest that one, as the game places it, so its next pose says the jump. Answers whether
 * it was placed. A body that is live no more is left where it stands. @param {any} p
 */
export function stepBack(p) {
  if (![p?.x, p?.y, p?.z].every(Number.isFinite)) return false;
  let best = null;
  let near = Infinity;
  for (const e of trail) {
    const d = (e.x - p.x) ** 2 + (e.z - p.z) ** 2 + (e.y - p.y) ** 2;
    if (d <= near) {
      near = d;
      best = e;
    }
  }
  if (!best || best.body !== liveBody()) return false;
  const o = best.body.origin ?? [0, 0, 0];
  best.body.spawn(best.at[0] + o[0], best.at[1] + o[1], best.at[2] + o[2]);
  trail = [];
  return true;
}

/** For the tests: nothing said yet. */
export function _resetStepSay() {
  said = { placed: 0, until: 0, pace: 1, paceUntil: 0 };
  trail = [];
}
