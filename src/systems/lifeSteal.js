// @ts-check
// The health a player's own strikes give back as a share of their damage: a weapon's leech, a Vampiric Effect when it
// strikes and the Berserker's leech. Damage grows far past health with level, so one great blow could refill a player
// whole. Every strike heals at once, and all it gives back together is held to a share of the player's maximum health.
// A heal that is a share of the player's own health (a kill's, a set's) is not life steal and is not held here.
import { healMine } from './playerHeal.js';

/** The most of a player's maximum health that all the life steal of one strike gives back. */
export const LIFE_STEAL_SHARE_A_STRIKE = 0.05;

/**
 * The most health one strike's life steal gives a player of `maxHealth`: at least a point, so a low level still feels it.
 * @param {number | null | undefined} maxHealth
 * @returns {number}
 */
export const lifeStealMost = (maxHealth) => Math.max(1, Math.floor((maxHealth ?? 0) * LIFE_STEAL_SHARE_A_STRIKE));

/** What each strike's life steal came to so far. @type {WeakMap<object, number>} */
const stolenBy = new WeakMap();

/**
 * Heals `player` at once by what a strike of theirs steals, held to the most one strike gives back.
 * @param {any} player
 * @param {number} amount what the strike's own share of its damage comes to
 * @param {object | null} [strike] an object that stands for the strike, the same for every life steal of it, so they
 *   share the limit; with none, this heal is held on its own
 * @returns {number} the health it gave back
 */
export function stealLife(player, amount, strike = null) {
  if (!player || !(amount > 0) || !(player.health > 0)) return 0;
  const stolen = (strike && stolenBy.get(strike)) ?? 0;
  const allowed = Math.min(amount, lifeStealMost(player.maxHealth) - stolen);
  if (strike) stolenBy.set(strike, stolen + allowed);
  return healMine(player, allowed);
}
