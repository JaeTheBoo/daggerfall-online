// @ts-check

/**
 * The hit chance a foe's blow at a player gains from the hero's threat it was built with (`heroAccuracy`, written by
 * enemyEntity.js applyProgressionScaling); none for any other blow. A leaf with no imports, so the formulas take no cycle.
 * @param {any} attacker @param {any} target
 * @returns {number}
 */
export function heroAccuracyToHit(attacker, target) {
  if (!attacker || attacker.isPlayer || !target?.isPlayer) return 0;
  const accuracy = attacker.heroAccuracy;
  return Number.isFinite(accuracy) && accuracy > 0 ? accuracy : 0;
}
