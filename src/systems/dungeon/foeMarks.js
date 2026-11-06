// @ts-check
// A dungeon foe's marks, worn on its entity. The client's dungeon build and the game server's room build both call
// this one rule, so a marked foe has the same health, traits and speed on every machine that builds it. Pure.
import { promoteEliteFoe } from '../eliteFoes.js';
import { eliteTraits } from '../bossTraits.js';
import { applyChampion } from '../champions.js';
import { scaleSuperFoe } from '../../world/superDungeon/sdDungeon.js';
import { ELITE_HEALTH_SCALE, ELITE_DAMAGE_SCALE } from '../../world/spawnedDungeons.js';

/**
 * Puts a layout record's marks on the foe just built from it, before its loot is rolled, since the loot reads them.
 * `e.eliteFoe` an elite, its trait drawn off `e.eliteSeed`; `e.champion` a champion's trait index; `e.elite` a foe of
 * an Elite dungeon; `e.superTier` a foe of a Super dungeon. An elite's scale stands in place of its dungeon's
 * doubling, and a Super dungeon's foe stands as an Elite dungeon's at the least.
 * @param {any} entity @param {any} e
 */
export function wearDungeonMarks(entity, e) {
  if (
    e?.eliteFoe &&
    entity &&
    promoteEliteFoe(entity, { eliteDungeon: !!e.elite, superDungeon: !!e.superTier, checkLevel: false })
  ) {
    if (e.elite) entity.elite = true;
    eliteTraits(entity, e.eliteSeed);
    return;
  }
  if (e?.superTier && entity) {
    scaleSuperFoe(entity);
    applyChampion(entity, e.champion);
    return;
  }
  if (!e?.elite || !entity) {
    applyChampion(entity, e?.champion);
    return;
  }
  entity.maxHealth = Math.max(1, Math.round(entity.maxHealth * ELITE_HEALTH_SCALE));
  entity.health = entity.maxHealth;
  // What was stood on the kind's own health, which its poise reads.
  entity.healthMult = (entity.healthMult ?? 1) * ELITE_HEALTH_SCALE;
  entity.damageScale = ELITE_DAMAGE_SCALE;
  entity.elite = true;
  // An Elite dungeon's champion: its scale on the dungeon's.
  applyChampion(entity, e.champion);
}
