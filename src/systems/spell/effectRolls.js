// @ts-check
// A classic effect record's two rolls and the damage-health pair, with no imports, so the light spell modules
// (spellcost.js, which the account service loads) and the heavy ones (spellcast.js, effects.js) share one copy.

/** EntityEffect.GetMagnitude verbatim over a classic effect record:
 *  Range(baseLow, baseHigh+1) + Range(levelBase, levelHigh+1) x floor(casterLevel / perLevel).
 *  @param {RolledEffect} effect @param {number} casterLevel @param {() => number} [rolls] a die in [0, 1)
 *  @returns {number} */
export function rollMagnitude(effect, casterLevel, rolls = Math.random) {
  const range = (/** @type {number} */ lo, /** @type {number} */ hi) => lo + Math.floor(rolls() * (hi + 1 - lo));
  const base = range(effect.magnitudeBaseLow, effect.magnitudeBaseHigh);
  const plus = range(effect.magnitudeLevelBase, effect.magnitudeLevelHigh);
  const per = Math.max(1, effect.magnitudePerLevel);
  return base + plus * Math.floor(casterLevel / per);
}

/** The effect record's fields the rolls read.
 *  @typedef {{ magnitudeBaseLow: number, magnitudeBaseHigh: number, magnitudeLevelBase: number,
 *    magnitudeLevelHigh: number, magnitudePerLevel: number, durationBase: number, durationMod: number,
 *    durationPerLevel: number }} RolledEffect */

/** Duration in rounds, verbatim (no roll). The per-level multiplier clamps at 1, as DFU's SetDuration does, so a low
 *  level never loses a round; the max(1, per) guard on the divisor is ours.
 *  @param {RolledEffect} effect @param {number} casterLevel @returns {number} */
export function rollDuration(effect, casterLevel) {
  const per = Math.max(1, effect.durationPerLevel);
  let mult = Math.floor(casterLevel / per);
  if (mult < 1) mult = 1;
  return effect.durationBase + effect.durationMod * mult;
}

/** Damage Health, the classic (4,0).
 *  @param {{ type: number, subType: number }} effect
 *  @returns {boolean} */
export const isDamageHealth = (effect) => effect.type === 4 && effect.subType === 0;

/** Continuous Damage Health, the classic (1,0).
 *  @param {{ type: number, subType: number }} effect
 *  @returns {boolean} */
export const isContinuousDamage = (effect) => effect.type === 1 && effect.subType === 0;
