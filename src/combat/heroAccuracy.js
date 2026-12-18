// @ts-check
// A leaf with no imports: both combat cores read it, and the formulas import nothing that could cycle back to them.

/**
 * The hit chance a foe's blow at a player gains from the hero's threat the foe was built with (heroThreat.js
 * HERO_THREAT's accuracy, written as `heroAccuracy` by enemyEntity.js applyProgressionScaling). A player's blow, and a
 * foe's blow at another foe or an ally, gain none: the threat answers the hero alone.
 * @param {any} attacker
 * @param {any} target
 * @returns {number}
 */
export function heroAccuracyToHit(attacker, target) {
  if (!attacker || attacker.isPlayer || !target?.isPlayer) return 0;
  const accuracy = attacker.heroAccuracy;
  return Number.isFinite(accuracy) && accuracy > 0 ? accuracy : 0;
}
