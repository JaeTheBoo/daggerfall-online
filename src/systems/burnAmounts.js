// What the sun and holy ground burn: one home for the class picks and the vampire's curse (passiveSpecials.js) and
// the User Takes Damage enchantment (enchantments.js). The relay's bundle carries the enchantments, so this stays a
// leaf beside the one hood law it reads.
import { cloakState } from './survival/temperature.js';

// PassiveSpecialsEffect.cs:35-40: DFU's amounts are the least a burn is.
export const SUN_DAMAGE_AMOUNT = 12;
export const HOLY_DAMAGE_AMOUNT = 12;
/** The burns' shares of the maximum health, a departure from DFU's flat points: a flat 12 meant nothing to a
 *  character of a few hundred health. A burn is never under DFU's 12. */
export const SUN_DAMAGE_SHARE = 0.02;
export const HOLY_DAMAGE_SHARE = 0.02;
/** What of the sun's burn a raised hood lets through. */
export const SUN_HOOD_SHARE = 0.5;

/** `share` of `maxHealth`, whole points down, never under `least`. */
export const shareOfMax = (maxHealth, share, least) => Math.max(least, Math.floor((Number(maxHealth) || 0) * share));
/** What a burn on holy ground takes, of a body of `maxHealth`. */
export const holyBurnAmount = (maxHealth) => shareOfMax(maxHealth, HOLY_DAMAGE_SHARE, HOLY_DAMAGE_AMOUNT);
/** What a burn in the sun takes of `entity`: half under a raised hood. */
export function sunBurnAmount(entity) {
  const n = shareOfMax(entity?.maxHealth, SUN_DAMAGE_SHARE, SUN_DAMAGE_AMOUNT);
  return cloakState(entity?.equip?.slots ?? null).hood ? Math.floor(n * SUN_HOOD_SHARE) : n;
}
