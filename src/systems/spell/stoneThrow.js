// @ts-check
// Stone's Throw's flight: where the stone rises to, how long it takes, and the line it is thrown down. The cast
// engine draws the stone and the game server flies it, both from this one law, so the two agree on its path.
// The aim's point is looked for on walls and ground alone: the server has no picture of the bodies the player saw.
import { rayHit } from '../../player/groundRay.js';

/** Seconds the stone takes to rise from the ground to eye height. It meets nothing until it is thrown. */
export const STONE_RISE_S = 0.45;
/** Metres in front of the eye the stone rises: clear of the caster's own body and hands. */
export const STONE_AHEAD_M = 1.4;
/** Metres right of the aim the stone rises, so it does not hide the crosshair while it rises. */
export const STONE_SIDE_M = 0.5;
/** Metres kept between the risen stone and a wall or slope in front of the caster. */
export const STONE_WALL_GAP_M = 0.35;
/** Metres the aim's point is looked for. Past it, the stone is thrown at the point this far along the aim. */
export const STONE_AIM_MAX_M = 120;

/** A horizontal length below this is a look straight up or down, which has no forward of its own. */
const LEVEL_EPSILON = 1e-6;

/**
 * The unit of `vector`, or null for a vector with no length.
 * @param {ArrayLike<number>} vector
 * @returns {number[] | null}
 */
function unitOf(vector) {
  const length = Math.hypot(vector[0], vector[1], vector[2]);
  return length > LEVEL_EPSILON ? [vector[0] / length, vector[1] / length, vector[2] / length] : null;
}

/**
 * The level forward and right of an aim. A look straight up or down keeps north as its forward.
 * @param {number[]} aim a unit aim
 * @returns {{ forward: number[], right: number[] }}
 */
function levelBasis(aim) {
  const level = Math.hypot(aim[0], aim[2]);
  const forward = level > LEVEL_EPSILON ? [aim[0] / level, 0, aim[2] / level] : [0, 0, 1];
  return { forward, right: [forward[2], 0, -forward[0]] };
}

/**
 * Where the stone rises to: eye height, ahead of the caster and right of the aim, brought back before a wall or a
 * slope that stands nearer.
 * @param {ArrayLike<number>} eye the caster's eye
 * @param {ArrayLike<number>} aim the caster's aim, of any length
 * @param {any} collider the walls and ground (groundRay's rayHit reads it); null for open air
 * @returns {number[]}
 */
export function stoneRisePoint(eye, aim, collider) {
  const unitAim = unitOf(aim) ?? [0, 0, 1];
  const { forward, right } = levelBasis(unitAim);
  const offset = [
    forward[0] * STONE_AHEAD_M + right[0] * STONE_SIDE_M,
    0,
    forward[2] * STONE_AHEAD_M + right[2] * STONE_SIDE_M,
  ];
  const reach = Math.hypot(offset[0], offset[2]);
  const toward = [offset[0] / reach, 0, offset[2] / reach];
  const clear = rayHit(Array.from(eye), toward, reach + STONE_WALL_GAP_M, collider);
  const along = Number.isFinite(clear) ? Math.max(0, Math.min(reach, clear - STONE_WALL_GAP_M)) : reach;
  return [eye[0] + toward[0] * along, eye[1], eye[2] + toward[2] * along];
}

/**
 * The point under the crosshair: the first wall or ground along the aim, or the point STONE_AIM_MAX_M along it.
 * @param {ArrayLike<number>} eye
 * @param {ArrayLike<number>} aim
 * @param {any} collider
 * @returns {number[]}
 */
export function stoneAimPoint(eye, aim, collider) {
  const unitAim = unitOf(aim) ?? [0, 0, 1];
  const hit = rayHit(Array.from(eye), unitAim, STONE_AIM_MAX_M, collider);
  const distance = Number.isFinite(hit) ? Math.min(hit, STONE_AIM_MAX_M) : STONE_AIM_MAX_M;
  return [eye[0] + unitAim[0] * distance, eye[1] + unitAim[1] * distance, eye[2] + unitAim[2] * distance];
}

/**
 * A stone's launch: it rises at `from`, waits `hold` seconds while it rises, then flies down the unit `dir` to the
 * point under the crosshair, even one at the caster's feet. A point where the stone already is gives the aim itself.
 * @param {ArrayLike<number>} eye the caster's eye
 * @param {ArrayLike<number>} aim the caster's aim, of any length
 * @param {any} collider the walls and ground; null for open air
 * @returns {{ from: number[], dir: number[], hold: number }}
 */
export function stoneLaunch(eye, aim, collider) {
  const unitAim = unitOf(aim) ?? [0, 0, 1];
  const from = stoneRisePoint(eye, unitAim, collider);
  const target = stoneAimPoint(eye, unitAim, collider);
  const toTarget = unitOf([target[0] - from[0], target[1] - from[1], target[2] - from[2]]);
  return { from, dir: toTarget ?? unitAim, hold: STONE_RISE_S };
}
