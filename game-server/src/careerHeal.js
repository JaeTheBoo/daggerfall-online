// @ts-check
// The class picks that heal a body by themselves (systems/passiveSpecials.js): Regenerate Health every round, more
// under half health, and Rapid Healing each round once no harm has reached the body for a while. The server does not
// run the light, the darkness or the water each flag asks for, nor the page's health between reports, so it counts
// each at its most: its credit pays a rise the page shows, and is never a rise of its own (seatVitals.js). A trade-off
// that stops the wearer's natural healing stops both.
import { regenerateMostAmount, rapidHealingAmount, REGENERATE_PER_ROUNDS, RAPID_HEALING_CALM_MS } from '../../src/systems/passiveSpecials.js';
import { regeneratesHealth } from '../../src/systems/loot/tradeoffs.js';
import { ROUND_S } from './poolCount.js';

/** What `sheet`'s Regenerate Health heals a body of `max` health over `s` seconds, at its most. */
export function careerRegen(/** @type {any} */ sheet, /** @type {number} */ max, /** @type {number} */ s) {
  if (!sheet?.career?.regeneration || !(s > 0)) return 0;
  return (s / (REGENERATE_PER_ROUNDS * ROUND_S)) * regenerateMostAmount(max);
}

/**
 * What `sheet`'s Rapid Healing heals a body of `max` health from `fromMs` to `nowMs`: its rounds from
 * RAPID_HEALING_CALM_MS past the last harm on it, `harmedAt`.
 * @param {any} sheet @param {number} max @param {number} fromMs @param {number} nowMs @param {number} harmedAt
 */
export function careerRapid(sheet, max, fromMs, nowMs, harmedAt) {
  if (!sheet?.career?.rapidHealing) return 0;
  const calm = Math.max(fromMs, harmedAt + RAPID_HEALING_CALM_MS);
  return nowMs > calm ? ((nowMs - calm) / 1000 / ROUND_S) * rapidHealingAmount(max) : 0;
}

/** Both of `sheet`'s heals over `fromMs` to `nowMs`, for a body of `max` health last harmed at `harmedAt`. */
export function careerHeal(/** @type {any} */ sheet, /** @type {number} */ max, /** @type {number} */ fromMs, /** @type {number} */ nowMs, /** @type {number} */ harmedAt) {
  const healed = careerRegen(sheet, max, (nowMs - fromMs) / 1000) + careerRapid(sheet, max, fromMs, nowMs, harmedAt);
  return healed > 0 && regeneratesHealth(sheet) ? healed : 0;
}
