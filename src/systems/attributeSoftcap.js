// @ts-check
// Attributes past 100. A level-up stops a permanent attribute at 100 (statMods.js MAX_STAT_VALUE); gear, Fortify,
// potions and every other bonus carry the total past it with no hard cap. Up to 100 a point is a point; past it each
// attribute bends on its own curve: counts as = 100 + rate * knee * ln(1 + (total - 100) / knee). The first point
// past 100 is worth `rate` of a point, and `knee` says how fast the worth falls after it. A formula reads what the
// total counts as (statMods.js liveStat); a screen prints both. A leaf: statMods.js imports it.

/** The value up to which an attribute point is a whole point. */
export const ATTRIBUTE_SOFT_CAP = 100;

/**
 * Each attribute's curve past 100. `rate` is what the first point past 100 is worth; `knee` is how many points past
 * 100 it takes for a point to be worth half of that. Strength and Endurance start high, since a point of theirs pays
 * least late in the game, and bend soon, so worn gear gains more by it than a huge Fortify. Agility bends soon too, since
 * its formulas pay the most per point. Personality bends least, since trade and talk already hold it.
 */
export const ATTRIBUTE_CURVES = Object.freeze({
  strength: Object.freeze({ rate: 0.8, knee: 60 }),
  intelligence: Object.freeze({ rate: 0.35, knee: 60 }),
  willpower: Object.freeze({ rate: 0.5, knee: 100 }),
  agility: Object.freeze({ rate: 0.5, knee: 30 }),
  endurance: Object.freeze({ rate: 0.8, knee: 25 }),
  personality: Object.freeze({ rate: 1, knee: 150 }),
  speed: Object.freeze({ rate: 0.3, knee: 50 }),
  luck: Object.freeze({ rate: 0.3, knee: 50 }),
});

/**
 * What a total of `total` points counts as in a formula. Up to 100 it is the total itself. Past 100 it follows the
 * attribute's curve and is rounded down to a whole point, so a formula never reads a fraction it did not read before.
 * A name with no curve reads its total.
 * @param {string} key an attribute name, such as 'strength'
 * @param {number} total the attribute's total, every bonus and drain in it
 * @returns {number}
 */
export function effectiveAttribute(key, total) {
  const value = Number.isFinite(total) ? total : 0;
  const curve = ATTRIBUTE_CURVES[/** @type {keyof typeof ATTRIBUTE_CURVES} */ (key)];
  if (value <= ATTRIBUTE_SOFT_CAP || !curve) return value;
  const past = value - ATTRIBUTE_SOFT_CAP;
  return Math.floor(ATTRIBUTE_SOFT_CAP + curve.rate * curve.knee * Math.log1p(past / curve.knee));
}

/**
 * What one more point is worth at a total of `total`, as a share of a point below 100: 1 up to 100, then the curve's
 * slope. The sheet and the level-up screen tell a player this.
 * @param {string} key @param {number} total @returns {number}
 */
export function attributePointWorth(key, total) {
  const value = Number.isFinite(total) ? total : 0;
  const curve = ATTRIBUTE_CURVES[/** @type {keyof typeof ATTRIBUTE_CURVES} */ (key)];
  if (value < ATTRIBUTE_SOFT_CAP || !curve) return 1;
  return curve.rate / (1 + (value - ATTRIBUTE_SOFT_CAP) / curve.knee);
}
