// @ts-check
// A blow on a siege's own fighter (a town guard, a rebel, the Rebel Captain), rolled on the striker's record as its page
// rolls it: the blow between players (src/combat/duelCombat.js), the record's sheet as the attacker, the neutral
// stand-in as the body; a cast's harm counted on that stand-in. The siege's referee then clips it as it clipped the
// page's number (net/siege/siegeRef.js).
import { duelAttackerOf, duelWeaponOf, duelStandIn, resolveDuelStrike } from '../../src/combat/duelCombat.js';
import { siegeSpellNumbers, siegeCastClamp } from '../../src/combat/siegeCombat.js';
import { GS_SWING_WAYS } from '../../src/net/gsWire.js';
import { holdsPair } from './seatHands.js';

/** The longest draw a shaft's roll reads, as the page sends it (scenes/world.js siegeStrikeOut). */
export const SIEGE_DRAW_MS_MOST = 60_000;

/**
 * One blow of `by` ('melee' or 'arrow') with `weapon` (the record's own: its lead weapon, or its bow) on a siege's
 * fighter, `drawMs` a shaft's draw: the number the page's roll would have sent (0 a miss). A fresh stand-in each time,
 * as the page's: a count writes on it. @param {any} sheet @param {'melee' | 'arrow'} by @param {any} weapon
 * @param {number} drawMs @param {() => number} rolls @param {{ sw?: number|null, off?: boolean }} [o] a swing's way
 *   (gsWire.js GS_SWING_WAYS) and its off hand
 */
export function siegeStrike(sheet, by, weapon, drawMs, rolls, { sw = null, off = false } = {}) {
  const a = duelAttackerOf(sheet, weapon);
  const w = duelWeaponOf(weapon);
  const at = by === 'arrow' && drawMs > 0 ? { at: Math.min(SIEGE_DRAW_MS_MOST, Math.trunc(drawMs)) } : {};
  // a swing's way and a pair's off hand, as its page's roll reads them (scenes/world.js siegeStrikeOut)
  const way = by === 'melee' && Number.isInteger(sw) ? GS_SWING_WAYS[/** @type {number} */ (sw)] : undefined;
  const hand = off && by === 'melee' && holdsPair(sheet) ? { off: true } : {};
  return resolveDuelStrike({ by, a, ...(w ? { w } : {}), ...(way ? { sw: way } : {}), ...hand, ...at }, duelStandIn(), { rolls }).dmg;
}

/**
 * Spell `sp` of the record's book cast on a siege's fighter: its harm counted on a fresh neutral stand-in at the
 * record's level, then clipped to the wire's bound, as its page counts it (scenes/world.js siegeSpellOut).
 * @param {any} sheet @param {any} sp @param {() => number} rolls
 */
export function siegeCast(sheet, sp, rolls) {
  const level = Math.max(1, Math.trunc(sheet?.level || 1));
  return siegeCastClamp(siegeSpellNumbers(sp, level, duelStandIn(), sheet, { rolls }).harm, false);
}
