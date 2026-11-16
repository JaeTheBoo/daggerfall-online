// @ts-check
// A blow on a siege's own fighter (a town guard, a rebel, the Rebel Captain), rolled on the striker's record as its page
// rolls it: the blow between players (src/combat/duelCombat.js), the record's sheet as the attacker, the neutral
// stand-in as the body. The siege's referee then clips it as it clipped the page's number (net/siege/siegeRef.js).
import { duelAttackerOf, duelWeaponOf, duelStandIn, resolveDuelStrike } from '../../src/combat/duelCombat.js';

/** The longest draw a shaft's roll reads, as the page sends it (scenes/world.js siegeStrikeOut). */
export const SIEGE_DRAW_MS_MOST = 60_000;

/**
 * One blow of `by` ('melee' or 'arrow') with `weapon` (the record's own: its lead weapon, or its bow) on a siege's
 * fighter, `drawMs` a shaft's draw: the number the page's roll would have sent (0 a miss). A fresh stand-in each time,
 * as the page's: a count writes on it. @param {any} sheet @param {'melee' | 'arrow'} by @param {any} weapon
 * @param {number} drawMs @param {() => number} rolls
 */
export function siegeStrike(sheet, by, weapon, drawMs, rolls) {
  const a = duelAttackerOf(sheet, weapon);
  const w = duelWeaponOf(weapon);
  const at = by === 'arrow' && drawMs > 0 ? { at: Math.min(SIEGE_DRAW_MS_MOST, Math.trunc(drawMs)) } : {};
  return resolveDuelStrike({ by, a, ...(w ? { w } : {}), ...at }, duelStandIn(), { rolls }).dmg;
}
