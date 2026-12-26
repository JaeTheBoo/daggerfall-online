// @ts-check
// A fallen foe's body that may yet get up (killPay.js), kept on its foe as `down`: the entity a spell lands on, whether
// one burnt it, and whose spell last met it. A leaf, so the flights, the loot and the carry ask without the pay.
import { trollCorpseEntity } from '../../src/systems/enemyExpansion/trollBody.js';

/** Lays `foe`'s body down: it gets up again unless a spell burns it. @param {any} foe */
export function layDown(foe) {
  foe.down = { entity: trollCorpseEntity(foe.entity.career), burnt: false, by: null };
}

/** Whether `foe` is a body a spell can still burn. @param {any} foe */
export const bodyBurns = (foe) => foe?.down != null && !foe.down.burnt;
