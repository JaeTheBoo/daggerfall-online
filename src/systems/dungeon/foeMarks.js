// @ts-check
// A dungeon foe's marks, worn on its entity. The client's dungeon build and the game server's room build both call
// this one rule, so a marked foe has the same health, traits and speed on every machine that builds it. Pure.
import { promoteEliteFoe } from '../eliteFoes.js';
import { eliteTraits, giveBossTraits, bossTraitsOfMask, bossTraitsMost } from '../bossTraits.js';
import { applyChampion } from '../champions.js';
import { applyProgressionScaling } from '../../characters/enemy/enemyEntity.js';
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

/**
 * Puts the marks of a foe of the street or a building on the foe the game server just built for its page's ask, as
 * that page's own build wears them (scenes/exteriorFoes.js spawnFoe). `e.eliteFoe` an elite, with the traits its
 * page drew (`e.traits`, their mask); else `e.champion` a champion's trait index. The page named the mark, so the
 * elite's level floor is not asked again: a kind that can never stand as one is still refused. `e.scaling` is the
 * wilderness's (skillSoftcap.js progressionScaling), null on a location's ground.
 * @param {any} entity @param {{ eliteFoe?: boolean, traits?: number, champion?: number|null, scaling?: any }} e
 */
export function wearStreetMarks(entity, e) {
  const elite = !!e?.eliteFoe && !!entity && promoteEliteFoe(entity, { checkLevel: false });
  if (elite) giveBossTraits(entity, bossTraitsOfMask(e.traits ?? 0, bossTraitsMost(false)));
  // the wilds' scaling stands between an elite's mark and a champion's, as the street's build has it
  applyProgressionScaling(entity, e?.scaling ?? null);
  if (!elite) applyChampion(entity, e?.champion);
}
