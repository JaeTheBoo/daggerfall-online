// @ts-check
// A foe's fatigue: the doors a spell drains and restores it through, shared by every foe pool and the game server.
// A drain that leaves a living foe with none staggers it (ai/tactics.js exhaustionStagger). This departs from DFU:
// DaggerfallEntity.SetFatigue raises OnExhausted for any entity, but only PlayerEntity answers it, so an enemy's empty
// fatigue did nothing there.

import { maxFatigue } from '../../systems/effects.js';
import { enemyEntityWeight } from '../../combat/formulas.js';
import { exhaustionStagger } from '../../ai/tactics.js';

/**
 * Takes `amount` fatigue from a foe, never below none. When the foe is left with none and still lives, the drain
 * staggers it, so a fatigue spell on an empty foe staggers it at its landing and at each round, within the stagger's
 * own guards.
 * @param {{ entity?: any, ai?: any, dead?: boolean } | null | undefined} foe a pool's foe: its entity and its motor
 * @param {number} amount raw fatigue points, with the effect door's x64 already applied
 * @returns {boolean} whether the drain staggered the foe
 */
export function drainFoeFatigue(foe, amount) {
  const entity = foe?.entity;
  if (!entity || !(amount > 0)) return false;
  entity.fatigue = Math.max(0, (entity.fatigue ?? 0) - amount);
  if (entity.fatigue > 0 || foe.dead || !((entity.health ?? 0) > 0)) return false;
  return exhaustionStagger(foe.ai, entity, enemyEntityWeight(entity));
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
