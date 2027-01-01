// @ts-check
// Fixed random numbers and small curves for the gem effects: a look draws any moment of itself from its time alone, so
// every particle needs the same numbers on every frame.

/** A whole turn, in radians. */
export const FULL_TURN = Math.PI * 2;
/** An eighth of a turn: the steps that a flung piece turns by. */
export const EIGHTH = FULL_TURN / 8;
/** How many pictures a second an effect moves in, like the game's own animations. */
export const PICTURES_A_SECOND = 12;

/** `value` held between `least` and `most`. @param {number} value */
export const heldBetween = (value, least = 0, most = 1) => Math.max(least, Math.min(most, value));
/** The number `share` of the way from `a` to `b`. @param {number} a @param {number} b @param {number} share */
export const partWay = (a, b, share) => a + (b - a) * share;
/** The picture that shows at a time. @param {number} seconds */
export const pictureNow = (seconds) => Math.floor(seconds * PICTURES_A_SECOND);

/** A number from 0 to 1 that never changes, for one `use` of one particle. @param {number} particle @param {number} [use] */
export function fixedRandom(particle, use = 0) {
  let hash = Math.imul(particle + 1, 374761393) ^ Math.imul(use + 7, 668265263);
  hash = Math.imul(hash ^ (hash >>> 13), 1274126177);
  return ((hash ^ (hash >>> 16)) >>> 0) / 4294967296;
}
