// @ts-check
// Stone's Throw's flight: how big its stones are, where each rises to, how long it waits, and the line it is thrown
// down. The cast engine draws the stones and the game server flies them, both from this one law, so the two agree on
// every path. Each side names the bodies it holds, so a volley meets at the foe under the crosshair, not past it.
import { rayHit } from '../../player/groundRay.js';
import { averageMagnitude, sphereOverlapsCapsule } from '../spellcast.js';
import { stoneThrowEffectOf, stoneCountOf } from './stoneEffect.js';

/** Seconds the stones take to rise from the ground to eye height. None meets anything until it is thrown. */
export const STONE_RISE_S = 0.45;
/** Seconds between one stone's throw and the next, so a volley lands as a run of blows, not one. */
export const STONE_THROW_GAP_S = 0.15;
/** Metres the aim's point is looked for. Past it, a stone is thrown at the point this far along the aim. */
export const STONE_AIM_MAX_M = 120;

/** A stone's width in metres, at the least and at the most. */
export const STONE_SIZE_MIN_M = 0.25;
export const STONE_SIZE_MAX_M = 1.2;
/** The width of a stone whose magnitude is not known: a peer's pose that names none. */
export const STONE_SIZE_DEFAULT_M = 0.5;
/** A stone's width at no magnitude, and what it gains with the square root of its magnitude: it grows fast at first
 *  and slowly past the magnitudes a caster of middle level reaches, so a strong spell does not fill the view. */
const STONE_SIZE_BASE_M = 0.2;
const STONE_SIZE_PER_ROOT_M = 0.08;
/** A width is whole centimetres, as a pose carries it, so the page, its peers and the game server agree on it. */
export const CENTIMETRES_PER_METRE = 100;

/** How far from the eye a stone rises, in its own widths, and never nearer than STONE_REACH_MIN_M: clear of the
 *  caster's body, and far enough out that a big stone does not fill the view. */
const STONE_REACH_WIDTHS = 3;
const STONE_REACH_MIN_M = 1.2;
/** The first stone's bearing right of the aim, so it does not hide the crosshair. The second rises as far left, and
 *  the rest step outward, right and left in turn. */
const STONE_FIRST_BEARING_DEG = 20;
/** The widest bearing a stone rises at, either side: a volley stays in front of its caster. */
const STONE_BEARING_MAX_DEG = 75;
/** Room between two risen stones' centres, in their widths, so each turns clear of the next. */
const STONE_SPACING_WIDTHS = 1.25;
/** Metres kept between a risen stone's face and a wall or slope in front of the caster. */
const STONE_WALL_GAP_M = 0.1;

/** A body's height where it names none, as spellcast.js sphereOverlapsCapsule takes one. */
const BODY_HEIGHT_M = 1.8;

const RADIANS_PER_DEGREE = Math.PI / 180;
/** A horizontal length below this is a look straight up or down, which has no forward of its own. */
const LEVEL_EPSILON = 1e-6;

/** @typedef {{ count: number, size: number }} StoneVolley A cast's stones: how many, and each one's width in metres. */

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
 * A stone's width in metres for the magnitude it deals: STONE_SIZE_MIN_M to STONE_SIZE_MAX_M, in whole centimetres.
 * @param {number} magnitude
 * @returns {number}
 */
export function stoneSizeOf(magnitude) {
  const width = STONE_SIZE_BASE_M + STONE_SIZE_PER_ROOT_M * Math.sqrt(Math.max(0, Number(magnitude) || 0));
  const held = Math.min(STONE_SIZE_MAX_M, Math.max(STONE_SIZE_MIN_M, width));
  return Math.round(held * CENTIMETRES_PER_METRE) / CENTIMETRES_PER_METRE;
}

/**
 * The stones a cast of `spell` at `casterLevel` throws: its Stone's Throw's count, each as wide as the magnitude it
 * deals on average. Null for a spell that throws none.
 * @param {any} spell
 * @param {number} casterLevel
 * @returns {StoneVolley | null}
 */
export function stoneVolleyOf(spell, casterLevel) {
  const effect = stoneThrowEffectOf(spell);
  return effect ? { count: stoneCountOf(effect), size: stoneSizeOf(averageMagnitude(effect, casterLevel)) } : null;
}

/**
 * Where a volley's stones stand round the caster: the distance out, and each stone's bearing from the aim in radians
 * (right positive), in the order they are thrown. A volley too wide for the bearings stands further out instead.
 * @param {StoneVolley} volley
 * @returns {{ radius: number, bearings: number[] }}
 */
function volleyBearings({ count, size }) {
  const spacing = size * STONE_SPACING_WIDTHS;
  const first = STONE_FIRST_BEARING_DEG * RADIANS_PER_DEGREE;
  const widest = STONE_BEARING_MAX_DEG * RADIANS_PER_DEGREE;
  const stonesEachSide = Math.ceil(count / 2);
  let radius = Math.max(STONE_REACH_MIN_M, size * STONE_REACH_WIDTHS);
  let step = 2 * Math.asin(Math.min(1, spacing / (2 * radius)));
  if (stonesEachSide > 1 && first + (stonesEachSide - 1) * step > widest) {
    step = (widest - first) / (stonesEachSide - 1);
    radius = spacing / (2 * Math.sin(step / 2));
  }
  const bearings = Array.from({ length: count }, (_, i) => (i % 2 === 0 ? 1 : -1) * (first + Math.floor(i / 2) * step));
  return { radius, bearings };
}

/**
 * Where each stone of a volley rises to: eye height in front of the caster, short of a nearer wall or slope.
 * @param {ArrayLike<number>} eye the caster's eye
 * @param {ArrayLike<number>} aim the caster's aim, of any length
 * @param {any} collider the walls and ground (groundRay's rayHit reads it); null for open air
 * @param {StoneVolley} volley
 * @returns {number[][]}
 */
export function stoneRisePoints(eye, aim, collider, volley) {
  const { forward, right } = levelBasis(unitOf(aim) ?? [0, 0, 1]);
  const { radius, bearings } = volleyBearings(volley);
  const clearance = volley.size / 2 + STONE_WALL_GAP_M;
  return bearings.map((bearing) => {
    const along = Math.cos(bearing);
    const across = Math.sin(bearing);
    const toward = [forward[0] * along + right[0] * across, 0, forward[2] * along + right[2] * across];
    const wall = rayHit(Array.from(eye), toward, radius + clearance, collider);
    const reach = Number.isFinite(wall) ? Math.max(0, Math.min(radius, wall - clearance)) : radius;
    return [eye[0] + toward[0] * reach, eye[1], eye[2] + toward[2] * reach];
  });
}

/**
 * How far along the unit aim the nearest body stands that the aim passes through, or Infinity: the aim's point
 * nearest each body's middle, taken where it lies inside that body.
 * @param {ArrayLike<number>} eye
 * @param {number[]} unitAim
 * @param {Iterable<any>} bodies each with `ai.feet`, and `ai.height` and `ai.radius` where it has them
 * @returns {number}
 */
function bodyAlongAim(eye, unitAim, bodies) {
  let nearest = Infinity;
  for (const body of bodies) {
    const feet = body?.ai?.feet;
    if (!feet || body.dead) continue;
    const height = body.ai.height ?? BODY_HEIGHT_M;
    const middleHeight = feet[1] + height / 2;
    const along = (feet[0] - eye[0]) * unitAim[0] + (middleHeight - eye[1]) * unitAim[1] + (feet[2] - eye[2]) * unitAim[2];
    if (!(along > 0) || along >= nearest) continue;
    const point = [eye[0] + unitAim[0] * along, eye[1] + unitAim[1] * along, eye[2] + unitAim[2] * along];
    if (sphereOverlapsCapsule(point, 0, feet, height, body.ai.radius)) nearest = along;
  }
  return nearest;
}

/**
 * The point under the crosshair: the first body, wall or ground along the aim, or the point STONE_AIM_MAX_M along it.
 * @param {ArrayLike<number>} eye
 * @param {ArrayLike<number>} aim
 * @param {any} collider
 * @param {Iterable<any>} [bodies] the bodies a stone may be thrown at, each as a foe names its own
 * @returns {number[]}
 */
export function stoneAimPoint(eye, aim, collider, bodies = []) {
  const unitAim = unitOf(aim) ?? [0, 0, 1];
  const hit = rayHit(Array.from(eye), unitAim, STONE_AIM_MAX_M, collider);
  const wall = Number.isFinite(hit) ? Math.min(hit, STONE_AIM_MAX_M) : STONE_AIM_MAX_M;
  const distance = Math.min(wall, bodyAlongAim(eye, unitAim, bodies));
  return [eye[0] + unitAim[0] * distance, eye[1] + unitAim[1] * distance, eye[2] + unitAim[2] * distance];
}

/**
 * A volley's launches, in throwing order: each stone rises at `from`, waits `hold` seconds, then flies down the unit
 * `dir` to the point under the crosshair, even one at the caster's feet. All rise at once, thrown STONE_THROW_GAP_S apart.
 * @param {ArrayLike<number>} eye the caster's eye @param {ArrayLike<number>} aim the caster's aim, of any length
 * @param {any} collider the walls and ground; null for open air @param {StoneVolley} volley
 * @param {Iterable<any>} [bodies] the bodies a stone may be thrown at (stoneAimPoint)
 * @returns {{ from: number[], dir: number[], hold: number }[]}
 */
export function stoneVolley(eye, aim, collider, volley, bodies = []) {
  const unitAim = unitOf(aim) ?? [0, 0, 1];
  const target = stoneAimPoint(eye, unitAim, collider, bodies);
  return stoneRisePoints(eye, unitAim, collider, volley).map((from, order) => {
    const toTarget = unitOf([target[0] - from[0], target[1] - from[1], target[2] - from[2]]);
    return { from, dir: toTarget ?? unitAim, hold: STONE_RISE_S + order * STONE_THROW_GAP_S };
  });
}
