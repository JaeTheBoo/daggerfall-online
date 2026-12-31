// @ts-check
// What a line's points pay. A piece keeps the points its roll gave it, and a seeded or crafted piece mints the same
// piece again from its record, so a line is made stronger or weaker here and never in its band. The powers, the card,
// the market's filter and the judges all read a line's worth from this file. A leaf: it imports nothing.

/** The share of a foe's hit, per cent, that a thorns line of each number of points gives back: 10 to 20 on a Magic
 *  piece (1 to 3 points), 20 to 35 on a Rare (3 to 6), 35 to 50 on a Legendary (6 to 10). */
export const THORNS_SHARE = Object.freeze([0, 10, 15, 20, 25, 30, 35, 39, 43, 47, 50]);
/** The most of one hit, per cent, that all the thorns a player wears give back together: the hit itself. */
export const THORNS_SHARE_MOST = 100;
/** The share of maximum magicka, per cent, that each wellspring point gives back on a kill. */
export const WELLSPRING_PER_POINT = 0.5;
/** The most of maximum magicka, per cent, that all the wellspring a player wears gives back on one kill. */
export const WELLSPRING_MOST = 5;
/** How many times its points a slayer line pays against each kind of foe. Class foes are about half of all kills and
 *  keep the plain worth. The other three kinds are met far less often, so a line against one of them pays double. */
export const SLAYER_WORTH = Object.freeze({ undead: 2, daedra: 2, humanoid: 1, animal: 2 });
/** The per cent less damage for each enemy near that a Hold Fast point gives: half, since a Magic piece gives half of one. */
export const HOLD_FAST_PER_POINT = 0.5;
/** The Strength it takes for one per cent more weapon damage, by a Brawn line's points: a Magic, a Rare, a Legendary. */
export const BRAWN_STRENGTH = Object.freeze([0, 20, 12, 8]);
/** The share of its points that a line for magic damage pays. Most casters deal it, so its values are lower. */
const ATTUNEMENT_SHARE = 5 / 6;
/** The points of one element's resistance that raise the saving throw. Points past these cut what still lands. */
export const RESIST_SAVE_POINTS = 45;
/** Points past RESIST_SAVE_POINTS for each per cent off what lands of that element. */
export const RESIST_PAST_POINTS_PER_CENT = 5;
/** The most, per cent, that resistance past RESIST_SAVE_POINTS takes off what lands. */
export const RESIST_PAST_MOST = 20;

/** The share of a hit, per cent, that a thorns line gives back. @param {number} points */
export const thornsShare = (points) => THORNS_SHARE[Math.max(0, Math.min(THORNS_SHARE.length - 1, Math.trunc(points)))];

/** The per cent of maximum magicka a wellspring line gives back on a kill. @param {number} points */
export const wellspringShare = (points) => points * WELLSPRING_PER_POINT;

/** The per cent more a slayer line's blow does to its kind of foe. @param {string} foeKind @param {number} points */
export const slayerShare = (foeKind, points) =>
  points * (SLAYER_WORTH[/** @type {keyof typeof SLAYER_WORTH} */ (foeKind)] ?? 1);

/** The per cent that `points` of one element's worn resistance take off what lands of it. @param {number} points */
export const resistPastCut = (points) =>
  Math.min(RESIST_PAST_MOST, Math.max(0, points - RESIST_SAVE_POINTS) / RESIST_PAST_POINTS_PER_CENT);

/** The Strength a Brawn line of `points` asks for each per cent it adds. @param {number} points */
export const brawnStrength = (points) =>
  BRAWN_STRENGTH[Math.max(1, Math.min(BRAWN_STRENGTH.length - 1, Math.trunc(points)))];

/** The kinds whose worth is not their points: `(points, param) -> worth`. */
const WORTH_OF = Object.freeze({
  thorns: (/** @type {number} */ points) => thornsShare(points),
  wellspring: (/** @type {number} */ points) => wellspringShare(points),
  holdFast: (/** @type {number} */ points) => points * HOLD_FAST_PER_POINT,
  slayer: (/** @type {number} */ points, /** @type {any} */ foeKind) => slayerShare(foeKind, points),
  brawn: (/** @type {number} */ points) => brawnStrength(points),
  elementPower: (/** @type {number} */ points, /** @type {any} */ element) =>
    element === 'magic' ? Math.floor(points * ATTUNEMENT_SHARE) : points,
});
/** The kinds whose worth falls as their points rise. */
const LESS_IS_MORE = Object.freeze(['brawn']);

/**
 * What `points` of a line of kind `id` pay, as its card says it. A kind with no rule here pays its points.
 * @param {string} id @param {any} param @param {number} points @returns {number}
 */
export function lineWorth(id, param, points) {
  const worth = Object.hasOwn(WORTH_OF, id) ? WORTH_OF[/** @type {keyof typeof WORTH_OF} */ (id)] : null;
  return worth ? worth(points, param) : points;
}

/**
 * A line's value as text, each whole number in it read as points and given as its worth. The value is a number, or a
 * band in words ("3-6", "3 to 6").
 * @param {string} id @param {any} param @param {number | string} value @returns {string}
 */
export const worthText = (id, param, value) =>
  String(value).replace(/\d+/g, (points) => String(lineWorth(id, param, Number(points))));

/**
 * The fewest points, from 1 to `most`, that pay `worth` or better, or `most` where none do. The market's filter asks the
 * service in points for the worth a player typed.
 * @param {string} id @param {any} param @param {number} worth @param {number} most @returns {number}
 */
export function pointsForWorth(id, param, worth, most) {
  const pays = (/** @type {number} */ points) => {
    const paid = lineWorth(id, param, points);
    return LESS_IS_MORE.includes(id) ? paid <= worth : paid >= worth;
  };
  for (let points = 1; points < most; points++) if (pays(points)) return points;
  return most;
}
