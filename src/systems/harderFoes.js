// @ts-check
// The health an elite or a champion has on top for its player's level (heroThreat.js `marked`), worn over its mark and
// its scaling. The page's builds and the game server's call this one rule, so a foe is the same on every machine. It
// answers the player, as the hero's threat does, so a marked foe teaches what it taught before (foeStrength.js). A
// revenant, a raid's leader, a staff event's boss and a foe of a tiered ground have scales of their own, and take none
// of it. Not a DFU member.
import { isStaffBoss } from './eliteFoes.js';
import { notePlayerScale } from './foeStrength.js';

/** Whether a foe wears an elite's or a champion's mark, and no scale of its own over it. @param {any} entity */
const isMarked = (entity) =>
  !!(entity?.eliteFoe || entity?.champion) &&
  !entity.revenant &&
  !entity.raidLeader &&
  !entity.wildFoe &&
  !isStaffBoss(entity);

/**
 * Multiplies a foe's health by `raise`, which answers its player.
 * @param {any} entity @param {number} raise
 */
export function raiseFoeHealth(entity, raise) {
  entity.maxHealth = Math.max(1, Math.round(entity.maxHealth * raise));
  entity.health = entity.maxHealth;
  entity.healthMult = (entity.healthMult ?? 1) * raise;
  notePlayerScale(entity, { health: raise });
}

/**
 * Stands a marked foe at its player's level, once. `entity.heroRaise` is what enemyEntity.js applyProgressionScaling
 * noted: `worn`, the part of its health this rule's levels stood already, and `marked`, what its mark still has to
 * come. @param {any} entity
 */
export function wearMarkedHealth(entity) {
  const raise = entity?.heroRaise;
  if (!raise || !(raise.marked > 1) || !isMarked(entity)) return;
  raiseFoeHealth(entity, raise.marked);
  entity.heroRaise = { worn: raise.worn * raise.marked, marked: 1 };
}
