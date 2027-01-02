// @ts-check
// A pack's animated model: steps gone through from first to last, over and over, each round starting where the last one
// ended. A move is along its block's axes, a turn about the model's own, a wait is a pause. Pure: the page and the game
// server work out the same pose from the same time. world/actionSystem.js owns the object and moves its walls.
import { multiply, quatToMat4, trs } from '../mat4.js';

/** @typedef {import('./packFormat.js').PackAnimation} PackAnimation */
/** Where a model is in its animation: the step it is on, how far into it (seconds), and where its rounds have brought it.
 *  @typedef {{ step: number, elapsed: number, moved: number[], turned: number[] }} AnimationClock */

/** The most steps gone through in one frame: a clock that slept for hours stops here and goes on. */
const STEPS_PER_FRAME_MAX = 100;
/** Uses of one switch closer together than this, in seconds, count as one: a step on a plate uses it every moment. */
export const SAME_USE_S = 0.3;

const IDENTITY_TURN = Object.freeze([0, 0, 0, 1]);

/** @returns {AnimationClock} */
export const animationClock = () => ({ step: 0, elapsed: 0, moved: [0, 0, 0], turned: [...IDENTITY_TURN] });

/** The turn `a`, then `b` about the axes `a` left: quaternions, x y z w.
 *  @param {readonly number[]} a @param {readonly number[]} b @returns {[number, number, number, number]} */
function turnedBy([ax, ay, az, aw], [bx, by, bz, bw]) {
  const [x, y, z, w] = [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx, aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz];
  const size = Math.hypot(x, y, z, w) || 1;
  return [x / size, y / size, z / size, w / size];
}

/** What `part` (0 to 1) of a turn step turns: its degrees about its own direction. @param {import('./packFormat.js').PackStep} step @param {number} part */
function turnOf(step, part) {
  const degrees = step.do === 'turn' ? Math.hypot(...step.by) : 0;
  if (!degrees) return IDENTITY_TURN;
  const half = (degrees * part * Math.PI) / 360;
  return [...step.by.map((v) => (v / degrees) * Math.sin(half)), Math.cos(half)];
}
/** @param {import('./packFormat.js').PackStep} step @param {number} part */
const moveOf = (step, part) => (step.do === 'move' ? step.by.map((v) => v * part) : [0, 0, 0]);
const sum = (/** @type {readonly number[]} */ a, /** @type {readonly number[]} */ b) => a.map((v, i) => v + b[i]);

/**
 * Takes the clock on by `seconds`, into its next steps where it finishes some.
 * @param {PackAnimation} animation @param {AnimationClock} clock @param {number} seconds
 */
export function advanceAnimation({ steps }, clock, seconds) {
  clock.elapsed += seconds;
  for (let passed = 0; clock.elapsed >= steps[clock.step].seconds; passed++) {
    const done = steps[clock.step];
    clock.elapsed = passed < STEPS_PER_FRAME_MAX ? clock.elapsed - done.seconds : 0;
    clock.moved = sum(clock.moved, moveOf(done, 1));
    clock.turned = turnedBy(clock.turned, turnOf(done, 1));
    clock.step = (clock.step + 1) % steps.length;
  }
}

/** How long one round takes, in seconds. @param {PackAnimation} animation */
export const roundSeconds = ({ steps }) => steps.reduce((total, step) => total + step.seconds, 0);

/** How far through its round a clock is, from 0 up to 1. @param {PackAnimation} animation @param {AnimationClock} clock */
export function roundPart(animation, clock) {
  const before = animation.steps.slice(0, clock.step).reduce((total, step) => total + step.seconds, 0);
  return Math.min((before + clock.elapsed) / roundSeconds(animation), 1);
}

/** The clock `part` of the way through a round, its rounds' own travel kept. @param {PackAnimation} animation @param {AnimationClock} clock @param {number} part */
export function clockAtPart(animation, clock, part) {
  const now = roundPart(animation, clock);
  // the place its round began: a clock already part way there is taken back by going on to the next round's start
  const ahead = part - now;
  if (Math.abs(ahead) < 1e-6) return;
  advanceAnimation(animation, clock, (ahead < 0 ? ahead + 1 : ahead) * roundSeconds(animation));
}

/** A matrix's own size along each axis. @param {ArrayLike<number>} m */
const sizesOf = (m) => [0, 4, 8].map((c) => Math.hypot(m[c], m[c + 1], m[c + 2]) || 1);

/**
 * The model's matrix now: placed by `base`, moved along the block's axes and turned about its own. Its size stays its
 * own: a turn comes before the scale, so a stretched wheel turns as a wheel and does not shear.
 * @param {PackAnimation} animation @param {AnimationClock} clock @param {ArrayLike<number>} base
 */
export function animatedMatrix({ steps }, clock, base) {
  const step = steps[clock.step];
  const part = clock.elapsed / step.seconds;
  const [x, y, z] = sum(clock.moved, moveOf(step, part));
  const sizes = sizesOf(base);
  const placed = multiply(base, trs(0, 0, 0, 0, 0, 0, ...sizes.map((size) => 1 / size)));
  const turned = quatToMat4(turnedBy(clock.turned, turnOf(step, part)));
  return multiply(trs(x, y, z, 0, 0, 0), multiply(placed, multiply(turned, trs(0, 0, 0, 0, 0, 0, ...sizes))));
}
