// @ts-check
// A spell with more than one damage effect: its strongest damage effect lands in full, and each other one lands at a
// share and costs that share. Two or three damage effects in one spell outdid every weapon at high levels, so the
// extra ones land at half. DFU lets each land in full. One rule for the damage, the price and the book's marks.

import { rollMagnitude, rollDuration, isDamageHealth, isContinuousDamage } from './effectRolls.js';

/** The share of its damage, its gold cost and its magicka cost that an extra damage effect keeps. */
export const EXTRA_DAMAGE_EFFECT_SHARE = 0.5;

/** A die that always lands in the middle, so every page and the game server rank a spell's effects alike. */
const MIDDLE_ROLL = () => 0.5;

/** @typedef {import('./effectRolls.js').RolledEffect & { type: number, subType: number }} SpellEffect */

/** An effect record that deals health damage. @param {SpellEffect | null | undefined} effect */
const dealsHealthDamage = (effect) => !!effect && (isDamageHealth(effect) || isContinuousDamage(effect));

/** A damage effect's strength at a level: its middle magnitude, times its rounds for a continuous one.
 *  @param {SpellEffect} effect @param {number} casterLevel */
function damageStrength(effect, casterLevel) {
  const magnitude = rollMagnitude(effect, casterLevel, MIDDLE_ROLL);
  return isContinuousDamage(effect) ? magnitude * Math.max(1, rollDuration(effect, casterLevel)) : magnitude;
}

/**
 * The share each effect of a list lands and costs: 1, or EXTRA_DAMAGE_EFFECT_SHARE for a damage effect that is not
 * the strongest. A tie goes to the earlier effect. A second Continuous Damage Health only renews the first one, so it
 * is never the strongest.
 * @param {ReadonlyArray<SpellEffect | null | undefined> | null | undefined} effects a spell's effect records
 * @param {number} casterLevel
 * @returns {number[]} one share an effect, in the list's order
 */
export function damageEffectShares(effects, casterLevel) {
  const list = effects ?? [];
  const shares = list.map(() => 1);
  const damageSlots = list.flatMap((effect, slot) => (dealsHealthDamage(effect) ? [slot] : []));
  if (damageSlots.length < 2) return shares;
  const firstContinuousSlot = damageSlots.find((slot) => isContinuousDamage(/** @type {SpellEffect} */ (list[slot])));
  const candidateSlots = damageSlots.filter(
    (slot) => slot === firstContinuousSlot || isDamageHealth(/** @type {SpellEffect} */ (list[slot])),
  );
  let strongestSlot = candidateSlots[0];
  let strongestValue = damageStrength(/** @type {SpellEffect} */ (list[strongestSlot]), casterLevel);
  for (const slot of candidateSlots.slice(1)) {
    const value = damageStrength(/** @type {SpellEffect} */ (list[slot]), casterLevel);
    if (value > strongestValue) {
      strongestSlot = slot;
      strongestValue = value;
    }
  }
  for (const slot of damageSlots) if (slot !== strongestSlot) shares[slot] = EXTRA_DAMAGE_EFFECT_SHARE;
  return shares;
}

/** Whether a spell has more than one damage effect, so one of them lands at a share at every level.
 *  @param {{ effects?: ReadonlyArray<SpellEffect | null | undefined> } | null | undefined} spell */
export const hasExtraDamageEffect = (spell) => (spell?.effects ?? []).filter(dealsHealthDamage).length > 1;

/** An amount landed at a share, rounded to a whole point; a full share leaves it as it is.
 *  @param {number} amount @param {number} share */
export const landedShare = (amount, share) => (share === 1 ? amount : Math.round(amount * share));
