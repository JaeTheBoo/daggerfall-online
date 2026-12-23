// @ts-check
// The health a player's own blows give back as a share of their damage: a weapon's leech, a Vampiric Effect when it
// strikes and the Berserker's leech. Damage grows far past health with level, so one great blow could refill a player
// whole. All of it together is held to a share of the player's maximum health in any one second. A heal that is a
// share of the player's own health (a kill's, a set's) is not life steal and is not held here.
import { createHealthRate } from './healthRate.js';
import { healMine } from './playerHeal.js';

/** The most of a player's maximum health that all life steal together gives back in any one second. */
export const LIFE_STEAL_SHARE_A_SECOND = 0.05;

/** What life steal gave the page's own player lately. */
const given = createHealthRate({ share: LIFE_STEAL_SHARE_A_SECOND });

/**
 * Heals `player` by what a blow of theirs steals, held to the limit. Only health the player lacks counts against it,
 * so blows struck at full health spend nothing.
 * @param {any} player
 * @param {number} amount what the blow's own share of its damage comes to
 * @param {number} [nowMs]
 * @returns {number} the health it gave back
 */
export function stealLife(player, amount, nowMs = performance.now()) {
  if (!player || !(amount > 0) || !(player.health > 0)) return 0;
  const lacking = Number.isFinite(player.maxHealth) ? Math.max(0, player.maxHealth - player.health) : amount;
  return healMine(player, given.take(player, Math.min(amount, lacking), nowMs));
}
