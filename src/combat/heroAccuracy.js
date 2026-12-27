// @ts-check
import { isFoeBlowAtPlayer } from './dodgeRoll.js';

/** A whole chance, in percent. */
const WHOLE_CHANCE = 100;

/**
 * A blow's clamped hit chance after the hero's accuracy: a foe built against a player past level 10 (`heroMissCut`,
 * the percent written by enemyEntity.js applyProgressionScaling) misses that player that share less often, never past
 * `mostHitChance`. The player's Dodging rolls after it and takes no cut (dodgeRoll.js). Any other blow keeps its
 * chance. It imports only that leaf, so the formulas take no cycle.
 * @param {any} attacker @param {any} target @param {number} hitChance @param {number} mostHitChance
 * @returns {number}
 */
export function hitChanceWithHeroAccuracy(attacker, target, hitChance, mostHitChance) {
  if (!isFoeBlowAtPlayer(attacker, target)) return hitChance;
  const missCut = attacker.heroMissCut;
  if (!(Number.isFinite(missCut) && missCut > 0)) return hitChance;
  const missLeft = ((WHOLE_CHANCE - hitChance) * (WHOLE_CHANCE - Math.min(WHOLE_CHANCE, missCut))) / WHOLE_CHANCE;
  return Math.min(mostHitChance, WHOLE_CHANCE - missLeft);
}
