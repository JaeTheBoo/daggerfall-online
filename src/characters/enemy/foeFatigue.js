// @ts-check
// A foe's fatigue: the doors a spell drains and restores it through, shared by every foe pool and the game server.
// A drain that leaves a living foe with none staggers it (ai/tactics.js exhaustionStagger). This departs from DFU:
// DaggerfallEntity.SetFatigue raises OnExhausted for any entity, but only PlayerEntity answers it, so an enemy's empty
// fatigue did nothing there.

import { maxFatigue } from '../../systems/effects.js';
import { enemyEntityWeight } from '../../combat/formulas.js';
import { exhaustionStagger } from '../../ai/tactics.js';

/**
 * Takes `amount` fatigue from a foe, never below none.
 * @param {{ entity?: any, dead?: boolean } | null | undefined} foe a pool's foe, or a game server's
 * @param {number} amount raw fatigue points, with the effect door's x64 already applied
 * @returns {boolean} whether the drain left a living foe with none: each such drain can stagger it
 */
export function drainLeavesEmpty(foe, amount) {
  const entity = foe?.entity;
  if (!entity || !(amount > 0)) return false;
  entity.fatigue = Math.max(0, (entity.fatigue ?? 0) - amount);
  return entity.fatigue <= 0 && !foe.dead && (entity.health ?? 0) > 0;
}

/**
 * Takes `amount` fatigue from a foe whose brain is here. A drain that leaves it with none staggers it, so a fatigue
 * spell on an empty foe staggers it at its landing and at each round, within the stagger's own guards.
 * @param {{ entity?: any, ai?: any, dead?: boolean } | null | undefined} foe a pool's foe: its entity and its motor
 * @param {number} amount raw fatigue points, with the effect door's x64 already applied
 * @returns {boolean} whether the drain staggered the foe
 */
export function drainFoeFatigue(foe, amount) {
  return drainLeavesEmpty(foe, amount) && exhaustionStagger(foe?.ai, foe?.entity, enemyEntityWeight(foe?.entity));
}

/**
 * A held foe's stagger, on the page that steps its brain: each new count of the drains the game server says left it
 * with no fatigue (its record's `xd`) can stagger it. Counts are kept by the server foe's number, as a new copy restarts.
 * @param {{ entity?: any, ai?: any, dead?: boolean, emptyDrainsSeen?: { of: unknown, count: number } }} foe a pool's foe
 * @param {unknown} count the record's count of empty drains
 * @param {unknown} heldAs the server foe's number (its record's `i`)
 * @returns {boolean} whether this count staggered the foe
 */
export function staggerAtEmptyDrains(foe, count, heldAs) {
  if (!Number.isInteger(count) || foe.dead) return false;
  const seen = foe.emptyDrainsSeen?.of === heldAs ? foe.emptyDrainsSeen.count : 0;
  if (/** @type {number} */ (count) <= seen) return false;
  foe.emptyDrainsSeen = { of: heldAs, count: /** @type {number} */ (count) };
  return exhaustionStagger(foe.ai, foe.entity, enemyEntityWeight(foe.entity));
}

/**
 * Gives a foe `amount` fatigue, never past its most (effects.js maxFatigue).
 * @param {{ entity?: any } | null | undefined} foe a pool's foe
 * @param {number} amount raw fatigue points, with the effect door's x64 already applied
 */
export function restoreFoeFatigue(foe, amount) {
  const entity = foe?.entity;
  if (!entity || !(amount > 0)) return;
  entity.fatigue = Math.min(maxFatigue(entity), (entity.fatigue ?? 0) + amount);
}
