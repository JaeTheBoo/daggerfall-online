// @ts-check

/** A whole chance, in percent. */
const WHOLE_CHANCE = 100;

/**
 * A blow's clamped hit chance after the hero's accuracy: a foe built against a player past level 10 (`heroMissCut`,
 * the percent written by enemyEntity.js applyProgressionScaling) misses that player that share less often, never past
 * `mostHitChance`. It cuts a share of the miss, so each point of Dodging still takes hits away. Any other blow keeps its
 * chance. A leaf with no imports, so the formulas take no cycle.
 * @param {any} attacker @param {any} target @param {number} hitChance @param {number} mostHitChance
 * @returns {number}
 */
export function hitChanceWithHeroAccuracy(attacker, target, hitChance, mostHitChance) {
  if (!attacker || attacker.isPlayer || !target?.isPlayer) return hitChance;
  const missCut = attacker.heroMissCut;
  if (!(Number.isFinite(missCut) && missCut > 0)) return hitChance;
  const missLeft = ((WHOLE_CHANCE - hitChance) * (WHOLE_CHANCE - Math.min(WHOLE_CHANCE, missCut))) / WHOLE_CHANCE;
  return Math.min(mostHitChance, WHOLE_CHANCE - missLeft);
}
