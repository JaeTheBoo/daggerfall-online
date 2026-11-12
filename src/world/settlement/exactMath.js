// @ts-check
// THE SAME ANSWER ON EVERY ENGINE. Every client lays
// out a settlement from its own ground, so two browsers must reach the same plan bit for bit. Math.sin, cos, atan2 and hypot
// may differ in their last bit between engines; +, -, *, / and Math.sqrt are rounded exactly by IEEE 754. These are built
// from those alone, in a fixed order, accurate to about 1e-15. Pure, and imports nothing. Not a DFU member.

const PI = 3.141592653589793;
const TAU = 6.283185307179586;
const HALF_PI = 1.5707963267948966;
const QUARTER_PI = 0.7853981633974483;

/** sin on [-pi/4, pi/4], Taylor to x^17. @param {number} x */
function sinCore(x) {
  const squared = x * x;
  let term = x, sum = x;
  for (let n = 1; n <= 8; n++) { term = (-term * squared) / ((2 * n) * (2 * n + 1)); sum += term; }
  return sum;
}
/** cos on [-pi/4, pi/4], Taylor to x^16. @param {number} x */
function cosCore(x) {
  const squared = x * x;
  let term = 1, sum = 1;
  for (let n = 1; n <= 8; n++) { term = (-term * squared) / ((2 * n - 1) * (2 * n)); sum += term; }
  return sum;
}
/** x reduced to [-pi/4, pi/4] and its quarter turn. @param {number} x */
function reduce(x) {
  const wrapped = x - Math.round(x / TAU) * TAU;
  const quarter = Math.round(wrapped / HALF_PI);
  return { r: wrapped - quarter * HALF_PI, q: ((quarter % 4) + 4) % 4 };
}

/** @param {number} x */
export function dsin(x) {
  const { r: reduced, q: quarter } = reduce(x);
  return quarter === 0 ? sinCore(reduced) : quarter === 1 ? cosCore(reduced) : quarter === 2 ? -sinCore(reduced) : -cosCore(reduced);
}
/** @param {number} x */
export function dcos(x) {
  const { r: reduced, q: quarter } = reduce(x);
  return quarter === 0 ? cosCore(reduced) : quarter === 1 ? -sinCore(reduced) : quarter === 2 ? -cosCore(reduced) : sinCore(reduced);
}
/** sqrt(a^2 + b^2), Math.sqrt being exact. @param {number} a @param {number} b */
export const dhypot = (a, b) => Math.sqrt(a * a + b * b);

/** atan on [-1, 1]: halved twice (atan x = 2 atan(x / (1 + sqrt(1 + x^2)))), then Taylor to x^31. @param {number} x */
function atanCore(x) {
  let y = x, k = 1;
  for (let i = 0; i < 2; i++) { y /= 1 + Math.sqrt(1 + y * y); k *= 2; }
  const squared = y * y;
  let term = y, sum = y;
  for (let n = 1; n <= 15; n++) { term *= -squared; sum += term / (2 * n + 1); }
  return k * sum;
}
/** The angle of (x, y) from the x axis, in (-pi, pi], as Math.atan2(y, x). @param {number} y @param {number} x */
export function datan2(y, x) {
  if (x === 0 && y === 0) return 0;
  const absX = Math.abs(x), absY = Math.abs(y);
  let a = absY <= absX ? atanCore(absY / absX) : HALF_PI - atanCore(absX / absY);
  if (x < 0) a = PI - a;
  return y < 0 ? -a : a;
}

export { PI, TAU, HALF_PI, QUARTER_PI };
