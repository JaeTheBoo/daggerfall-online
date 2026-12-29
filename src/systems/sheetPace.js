// @ts-check
// A character's own top speeds, in metres a second, by the game's formulas (player/motor.js, skills.js): the run on
// foot, the gallop on the best horse there is, and the speed its jump leaves the ground at. Its live Speed, Running
// and Jumping go in, so what it wears, the effects on it, its powers and a skill mastered past 100 count as the game
// counts them. One formula for both ends: the judge runs it on the server's copy (game-server/src/character.js
// recordPace), and a page runs it on its own sheet to know when its pace moved (sheetWatch.js). A piece that slows the
// run (skills.js runStrideOf) is left out: this is the most the body may cover, and such a piece may come off.
import { runSpeed, JUMP_SPEED } from '../player/motor.js';
import { liveStat } from './statMods.js';
import { skillValue, jumpSpeedMultiplier, careerStrideOf, SKILLS } from './skills.js';
import { steedSpeedScale } from './steedCare.js';
import { DF_RIDE_BASE } from './transport.js';

/** A horse's Speed past which its pace rises no more (steedCare.js steedSpeedScale): the best horse there is. */
const STEED_SPEED_TOP = 1000;
const two = (/** @type {number} */ n) => Math.round(n * 100) / 100;

/**
 * The pace of the sheet `entity`: `{ foot, ride, jump }`. A sheet with no Speed yet runs as Speed 50, as its motor
 * does (scenes/shared.js motorStats). @param {any} entity
 */
export function paceOfSheet(entity) {
  const speed = entity?.stats?.speed != null ? liveStat(entity, 'speed') : 50;
  const running = skillValue(entity, SKILLS.Running);
  return {
    foot: two(runSpeed(speed, running) * careerStrideOf(entity)),
    ride: two(runSpeed(speed, running, false, DF_RIDE_BASE) * steedSpeedScale(STEED_SPEED_TOP)),
    // Jumping, Athleticism and a Jump spell on it
    jump: two(JUMP_SPEED * jumpSpeedMultiplier(entity)),
  };
}
