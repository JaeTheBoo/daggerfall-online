// @ts-check
// How much health a player's armour saved on one hit. Armour's cut of a blow can be many times the player's health, since
// a foe's scale multiplies what the armour took too. Such a hit takes the player to its limit with the armour or without
// it, so only the health that the player keeps because of the armour counts.

/**
 * Whether `entity` stands at full health. One with no maximum known does not.
 * @param {any} entity @returns {boolean}
 */
export const atFullHealth = (entity) => entity.health >= (entity.maxHealth ?? Infinity);

/**
 * The most health one hit can take from `entity`: all of it, or all but a point where a foe's hit meets it at full health
 * (playerEntity.js hurtPlayer). One whose health is not known has no limit.
 * @param {any} entity
 * @param {boolean} foeHit whether the hit is a foe's, which a world boss's strike is not
 * @returns {number}
 */
function mostHealthOneHitTakes(entity, foeHit) {
  if (!Number.isFinite(entity?.health)) return Infinity;
  return Math.max(0, foeHit && atFullHealth(entity) ? entity.health - 1 : entity.health);
}

/**
 * The health `entity`'s armour saved on a hit, read before the hit lands: what the hit would have taken without the
 * armour, less what it takes with it. The guards that come after, a Shield among them, are not counted.
 * @param {any} entity the struck player
 * @param {number} landed the hit's damage after the armour @param {number} stopped what the armour took off it
 * @param {{ foeHit?: boolean }} [hit] `foeHit` false for a world boss's strike
 * @returns {number}
 */
export function healthArmourSaved(entity, landed, stopped, { foeHit = true } = {}) {
  const most = mostHealthOneHitTakes(entity, foeHit);
  return Math.min(most, landed + stopped) - Math.min(most, landed);
}
