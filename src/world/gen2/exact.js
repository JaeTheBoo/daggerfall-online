// @ts-check
// THE EXACT KIT. Every gameplay field World 2.0 makes is built from IEEE-754's
// correctly rounded operations alone (+ - * /, Math.sqrt, floor, round, abs, min, max, imul, bit operations), so two
// clients on one revision agree to the bit. Math.sin, exp, pow, the `**` operator and their kin are approximations
// each engine may round its own way; test/world/gen2/wg2_foundation.test.js sweeps world/gen2/ and world/settle2/ for them
// and for Math reached past EXACT_MATH.
import { hash32 } from '../blockHash.js';

/** The calls a gameplay field may not make (the sweep's list; Math.random and the clocks are not deterministic). */
export const INEXACT_CALLS = Object.freeze(['Math.random', 'Math.sin', 'Math.cos', 'Math.tan', 'Math.asin', 'Math.acos', 'Math.atan',
  'Math.atan2', 'Math.exp', 'Math.expm1', 'Math.log', 'Math.log1p', 'Math.log2', 'Math.log10', 'Math.pow', 'Math.hypot', 'Math.cbrt',
  'Math.sinh', 'Math.cosh', 'Math.tanh', 'Date.now', 'new Date', 'performance.now']);
/** Math's members a gameplay field may read, each exact on every engine: the correctly rounded operations and the
 *  constants. The sweep refuses Math read any other way - by another name, by a string, destructured or handed on. */
export const EXACT_MATH = Object.freeze(['abs', 'ceil', 'floor', 'imul', 'max', 'min', 'round', 'sign', 'sqrt', 'PI', 'SQRT2', 'SQRT1_2']);

const ATAN_P = [-8.750608600031904122785e-1, -1.615753718733365076637e1, -7.500855792314704667340e1, -1.228866684490136173410e2, -6.485021904942025371773e1];
const ATAN_Q = [2.485846490142306297962e1, 1.650270098316988542046e2, 4.328810604912902668951e2, 4.853903996359136964868e2, 1.945506571482613964425e2];
/** The angle of (x, y) from the x axis, radians in (-pi, pi]: Cephes' arctangent (its rational form on [0, 0.66], and
 *  pi/4 on from there), made of + - * / alone, so every engine answers it to the bit. @param {number} y @param {number} x */
export function atan2Exact(y, x) {
  if (x === 0 && y === 0) return 0;
  const absX = Math.abs(x), absY = Math.abs(y), swap = absY > absX, ratio = swap ? absX / absY : absY / absX;
  const high = ratio > 0.66, reduced = high ? (ratio - 1) / (ratio + 1) : ratio, square = reduced * reduced;
  const num = (((ATAN_P[0] * square + ATAN_P[1]) * square + ATAN_P[2]) * square + ATAN_P[3]) * square + ATAN_P[4];
  const den = ((((square + ATAN_Q[0]) * square + ATAN_Q[1]) * square + ATAN_Q[2]) * square + ATAN_Q[3]) * square + ATAN_Q[4];
  let angle = reduced * ((square * num) / den) + reduced;
  if (high) angle += Math.PI / 4 + 3.061616997868383e-17;
  if (swap) angle = Math.PI / 2 - angle;
  if (x < 0) angle = Math.PI - angle;
  return y < 0 ? -angle : angle;
}

/** A uniform number in [0, 1) from a seed and whole numbers. @param {number} seed @param {...number} numbers */
export const rand01 = (seed, ...numbers) => hash32(seed, ...numbers) / 4294967296;

/** A child seed: the stage's or the feature's own stream off the world's. @param {number} seed @param {string} salt */
export function seedOf(seed, salt) {
  let hash = seed >>> 0;
  for (let i = 0; i < salt.length; i++) hash = hash32(hash, salt.charCodeAt(i));
  return hash;
}

export const clampExact = (value, lo, hi) => (value < lo ? lo : value > hi ? hi : value);
export const lerpExact = (a, b, fraction) => a + (b - a) * fraction;
/** 0 below `a`, 1 above `b`, the cubic step between. */
export function smoothExact(a, b, value) {
  const fraction = clampExact((value - a) / (b - a), 0, 1);
  return fraction * fraction * (3 - 2 * fraction);
}

// Twelve gradient directions, the octagon's and its diagonals' (exact constants: 0.7071067811865476 is a double, and
// every engine reads the literal the same way).
const DIAGONAL = 0.7071067811865476;
const GRADIENT_X = Float64Array.of(1, -1, 0, 0, DIAGONAL, -DIAGONAL, DIAGONAL, -DIAGONAL, 1, -1, 0, 0);
const GRADIENT_Y = Float64Array.of(0, 0, 1, -1, DIAGONAL, DIAGONAL, -DIAGONAL, -DIAGONAL, 0, 0, 1, -1);
const fade = (fraction) => fraction * fraction * fraction * (fraction * (fraction * 6 - 15) + 10);

/** Seeded gradient noise in about [-1, 1], with no period (the lattice is hashed, not tabled). @param {number} seed
 *  @param {number} x @param {number} y */
export function noise2(seed, x, y) {
  const cellX = Math.floor(x), cellY = Math.floor(y), fractionX = x - cellX, fractionY = y - cellY;
  const dot = (i, j) => {
    const gradient = hash32(seed, cellX + i, cellY + j) % 12;
    return GRADIENT_X[gradient] * (fractionX - i) + GRADIENT_Y[gradient] * (fractionY - j);
  };
  const easeX = fade(fractionX), easeY = fade(fractionY);
  const a = lerpExact(dot(0, 0), dot(1, 0), easeX), b = lerpExact(dot(0, 1), dot(1, 1), easeX);
  return lerpExact(a, b, easeY) * 1.4142135623730951;
}

/** Fractal sum of `octaves` noise layers, each twice the frequency and `gain` the weight, normalised to about [-1, 1].
 *  @param {number} seed @param {number} x @param {number} y @param {number} octaves @param {number} [gain] */
export function fbmExact(seed, x, y, octaves, gain = 0.5) {
  let sum = 0, amp = 1, norm = 0, frequency = 1;
  for (let octave = 0; octave < octaves; octave++) {
    sum += amp * noise2(seed + octave * 7919, x * frequency, y * frequency);
    norm += amp;
    amp *= gain;
    frequency *= 2;
  }
  return sum / norm;
}

/** Ridged fractal noise in [0, 1]: sharp crests where the noise crosses zero, the shape of a ridge's spine.
 *  @param {number} seed @param {number} x @param {number} y @param {number} octaves */
export function ridgedExact(seed, x, y, octaves) {
  let sum = 0, amp = 1, norm = 0, frequency = 1, weight = 1;
  for (let octave = 0; octave < octaves; octave++) {
    let n = 1 - Math.abs(noise2(seed + octave * 104729, x * frequency, y * frequency));
    n *= n * weight;
    weight = clampExact(n * 2, 0, 1);
    sum += amp * n;
    norm += amp;
    amp *= 0.5;
    frequency *= 2;
  }
  return sum / norm;
}


