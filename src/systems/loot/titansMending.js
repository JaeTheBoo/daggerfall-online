// @ts-check
// Titan's Mending, the power Titanheart carries: an enemy hit that takes the power's share of the wearer's health heals
// a share back over the next magic rounds, then the power waits out its recovery. Offline the page runs it
// (lootPowers.js). Online, a game server that counts the wearer's health runs it on its own count and sends each
// round's heal (game-server/src/seatMending.js). The page never heals for it there, so no client can wake it, speed it
// up or repeat it.

/** The power's kind on its record (lootRarity.js LEGENDARY_POWERS). */
export const MENDING_KIND = 'mending';

/**
 * Whether a hit that took `took` health from a body of `maxHealth` wakes Titan's Mending.
 * @param {{ hit: number }} power the power's record
 * @param {number} took the health the hit took, after every guard
 * @param {number} maxHealth the body's most health
 * @returns {boolean}
 */
export function mendingWakes(power, took, maxHealth) {
  return maxHealth > 0 && took >= (maxHealth * power.hit) / 100;
}

/**
 * The health each of the power's rounds gives a body of `maxHealth`: its share of the whole heal in whole points, up,
 * as a server's `gain` frame carries it.
 * @param {{ heal: number, rounds: number }} power the power's record
 * @param {number} maxHealth the body's most health
 * @returns {number}
 */
export function mendingRoundHeal(power, maxHealth) {
  return maxHealth > 0 ? Math.ceil((maxHealth * power.heal) / power.rounds / 100) : 0;
}
