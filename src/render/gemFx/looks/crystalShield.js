// @ts-check
// The magic shield of the special gems: two six-sided pyramids joined at the base, round the player. Its sides come
// straight in from the air, and fly straight out when it breaks, each at a speed of its own. No side turns on the way,
// and all of it moves in steps, like an old animation.
import { heldBetween, partWay, FULL_TURN } from '../fixedRandom.js';

/** @typedef {import('./lookParts.js').Moment} Moment */
/** @typedef {import('../gemPainter.js').GemPainter} GemPainter */
/** @typedef {import('../gemPainter.js').Spot} Spot */
/** @typedef {readonly [readonly number[], readonly number[]]} Glass its dark and its light colour, 0 to 1 */

const SIDES = 6;
const FACES = SIDES * 2;
/** The steps a second that it moves in, and how many of them its sides take to close. */
const STEPS_A_SECOND = 8;
const CLOSING_STEPS = 6;
/** How long it takes to close, in seconds. */
export const SHIELD_CLOSES_S = CLOSING_STEPS / STEPS_A_SECOND;
/** How long its sides fly once it breaks, at most, in seconds. */
export const SHIELD_FLIES_S = 1.1;
/** Where the light on its sides comes from. */
const LIGHT = Object.freeze([-0.42, 0.7, -0.58]);
/** Hydrophane Opal's sea green, and Mahogany Obsidian's violet. @type {Readonly<Record<'opal' | 'violet', Glass>>} */
export const GLASS = Object.freeze({
  opal: [
    [22 / 255, 96 / 255, 104 / 255],
    [214 / 255, 250 / 255, 240 / 255],
  ],
  violet: [
    [70 / 255, 22 / 255, 150 / 255],
    [206 / 255, 150 / 255, 255 / 255],
  ],
});

/** A corner of the base, at 1 from the middle. @param {number} index @returns {Spot} */
const baseCorner = (index) => [Math.cos((index / SIDES) * FULL_TURN), 0, Math.sin((index / SIDES) * FULL_TURN)];
/** Its faces, three corners each. @type {readonly (readonly Spot[])[]} */
const SHAPE = Object.freeze(
  Array.from({ length: FACES }, (_, face) => [
    /** @type {Spot} */ ([0, face < SIDES ? 1 : -1, 0]),
    baseCorner(face % SIDES),
    baseCorner((face % SIDES) + 1),
  ]),
);

/** How much a face shines, 0 to 1. @param {readonly Spot[]} corners */
function shineOf([top, one, other]) {
  const [a, b] = [one, other].map((corner) => corner.map((at, axis) => at - top[axis]));
  const normal = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  return Math.abs(normal.reduce((sum, part, axis) => sum + part * LIGHT[axis], 0)) / Math.hypot(...normal);
}

/**
 * One face of the shield, where it is now.
 * @param {number} index @param {{ wide: number, high: number, turn: number }} form
 * @param {{ coming: number, broken: number, fast: number }} motion how far its sides have come, 0 to 1, how long ago it
 *   broke, or under 0, and how fast they then fly
 */
function placeFace(index, { wide, high, turn }, { coming, broken, fast }) {
  const pace = ((index * 5) % FACES) / (FACES - 1);
  const life = broken > 0 ? broken / partWay(1.05, 0.7, pace) : 0;
  if (life >= 1 || coming <= 0) return null;
  const [cos, sin] = [Math.cos(turn), Math.sin(turn)];
  const corners = SHAPE[index].map(
    ([x, y, z]) => /** @type {Spot} */ ([(x * cos - z * sin) * wide, y * high, (x * sin + z * cos) * wide]),
  );
  const middle = [0, 1, 2].map((axis) => corners.reduce((sum, corner) => sum + corner[axis], 0) / corners.length);
  const long = Math.hypot(...middle);
  const way = [middle[0] / long, (middle[1] / long) * 0.55 + 0.12, middle[2] / long];
  const far = broken > 0 ? broken * fast * partWay(0.3, 1, pace) : (1 - coming) * partWay(1.4, 3.2, pace);
  return {
    shine: shineOf(corners),
    left: (1 - heldBetween((life - 0.4) / 0.6)) * heldBetween(coming / 0.4),
    corners: corners.map((corner) => corner.map((at, axis) => at + way[axis] * far)),
  };
}

/**
 * The shield round where the brush stands. `made` is how long ago it began to close, `broken` how long ago it broke
 * (under 0 for whole) and `struck` how long ago a blow last landed on it. From inside it is almost clear.
 * @param {GemPainter} brush @param {Moment} moment @param {Glass} glass
 * @param {{ made: number, broken: number, struck: number, fast: number }} times
 */
export function drawCrystalShield(brush, { amount, isInside }, [dark, light], { made, broken, struck, fast }) {
  const inSteps = (/** @type {number} */ time) => Math.floor(time * STEPS_A_SECOND + 1e-6) / STEPS_A_SECOND;
  const flareOf = (/** @type {number} */ since, /** @type {number} */ long) =>
    since < 0 ? 0 : 1 - heldBetween(inSteps(since) / long);
  const isWhole = broken < 0;
  const coming = heldBetween((inSteps(made) * STEPS_A_SECOND + 1) / (CLOSING_STEPS + 1));
  const isApart = coming < 1 || !isWhole;
  const flare =
    coming < 1 ? 0.7 : Math.max(flareOf(made - SHIELD_CLOSES_S, 0.4), flareOf(struck, 0.3), flareOf(broken, 0.9));
  const solid = (isInside ? 0.12 + flare * (isApart ? 0.4 : 0.2) : 0.4 + flare * 0.3) * amount;
  const line = (isInside && !isApart ? 0.4 : 0.8) + flare * 0.5;
  const turn = inSteps(made - Math.max(0, broken)) * 0.55 + 0.25;
  const form = isInside ? { wide: 1.75, high: 1.9, turn } : { wide: 1.08, high: 1.36, turn };
  const motion = { coming, broken: isWhole ? -1 : inSteps(broken) + 1 / STEPS_A_SECOND, fast };
  const middle = isInside ? 1.35 : 1.12;
  const edge = light.map((part) => partWay(part, 1, 0.45));
  for (let index = 0; index < FACES; index++) {
    const face = placeFace(index, form, motion);
    if (!face) continue;
    const { corners, shine, left } = face;
    const fill = dark.map((part, axis) => partWay(part, light[axis], 0.1 + shine * 0.8));
    const placed = corners.map(([x, y, z]) => [x, y + middle, z]);
    brush.face(placed, fill, edge, heldBetween(solid * (0.7 + shine * 0.6)) * left, heldBetween(line) * left);
  }
}
