// @ts-check
// A dungeon foe's marks, worn on its entity. The client's dungeon build and the game server's room build both call
// this one rule, so a marked foe has the same health, traits and speed on every machine that builds it. Pure.
import { promoteEliteFoe, promoteRaidLeader, promoteColossus, promoteStaffBoss } from '../eliteFoes.js';
import { eliteTraits, giveBossTraits, bossTraitsOfMask, bossTraitsMost } from '../bossTraits.js';
import { applyChampion } from '../champions.js';
import { wearMarkedHealth } from '../harderFoes.js';
import { applyProgressionScaling } from '../../characters/enemy/enemyEntity.js';
import { scaleSuperFoe } from '../../world/superDungeon/sdDungeon.js';
import { ELITE_HEALTH_SCALE, ELITE_DAMAGE_SCALE } from '../../world/spawnedDungeons.js';
import { standRevenant, stampRevenant } from '../revenant/revenantSheet.js';
import { MOBILE_TEAMS } from '../../characters/enemy/enemyTargets.js';
import { applyWildFoe } from '../wild/wildZone.js';
import { applyGreaterGiant } from '../wild/wildGiants.js';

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
 * Stands a foe on its asker's side, as a page's own build stands an ally (scenes/exteriorFoes.js spawnFoe): both of
 * its own teams turn, never its kind's row. An ally wears no other mark: no elite, no champion, no wilds' scaling.
 * @param {any} entity
 */
export function wearAllyTeam(entity) {
  if (!entity) return;
  entity.team = 'PlayerAlly';
  entity.mobileTeam = 'PlayerAlly';
}

/** How far under its asker's level a dungeon's foe stood at a level its page named may stand: a revenant's band
 *  stands two under its player (revenantFeud.js bandMembers). */
export const NAMED_FOE_LEVELS_BELOW = 2;
/** The level a dungeon's foe stood at a named level stands at: the named one, held between NAMED_FOE_LEVELS_BELOW
 *  under its asker's and its asker's own, so a page's word makes no foe much weaker or any stronger. */
export const namedFoeLevelOf = (/** @type {number} */ named, /** @type {number} */ askers) =>
  Math.max(1, Math.min(askers, Math.max(askers - NAMED_FOE_LEVELS_BELOW, Math.trunc(named) || askers)));

/** The level an ally stands at: the one its maker named where that is lower than its asker's, never higher. */
export const allyLevelOf = (/** @type {number|null|undefined} */ named, /** @type {number} */ askers) =>
  Number.isInteger(named) && /** @type {number} */ (named) >= 1
    ? Math.min(/** @type {number} */ (named), askers)
    : askers;

/**
 * Puts a street or building foe's marks, and no loot, on the foe the game server built for its page's ask, as that
 * page wears them (scenes/exteriorFoes.js spawnFoe): `e.eliteFoe` an elite with its page's `e.traits` (a mask a plain
 * foe may carry too, at an elite's most), else `e.champion`'s trait; `e.scaling` the wilds', null on a location's
 * ground; `e.leader` 1 a raid's leader, 2 the Colossus, on an elite alone; `e.boss` a staff event's mini boss, never
 * under its kind's health; `e.revenant` a revenant's terms; `e.side` its side by team index; `e.tier` its tier.
 * @param {any} entity @param {{ eliteFoe?: boolean, traits?: number, champion?: number|null, scaling?: any, leader?: number, boss?: { hp: number }|null, revenant?: any, side?: number|null, tier?: { ring: number, ground?: string, giant?: number }|null }} e
 */
export function wearStreetMarks(entity, e) {
  // the page named the mark, so the elite's level floor is not asked again: a kind that never stands as one is refused
  const elite = !!e?.eliteFoe && !!entity && promoteEliteFoe(entity, { checkLevel: false });
  const leader = elite && (e.leader === 1 || e.leader === 2) ? e.leader : 0;
  if (leader === 2) promoteColossus(entity, { loot: false });
  else if (leader) promoteRaidLeader(entity, { loot: false });
  if (elite || e?.traits > 0)
    giveBossTraits(entity, bossTraitsOfMask(e.traits ?? 0, bossTraitsMost(leader > 0, leader === 2)));
  // the wilds' scaling stands between an elite's mark and a champion's, as the street's build has it
  applyProgressionScaling(entity, e?.scaling ?? null);
  if (!elite) applyChampion(entity, e?.champion);
  // the tier's strength over an elite's or a champion's, as its page stands it; a mini boss's health is set over it
  if (entity && e?.tier) wearTier(entity, e.tier);
  if (!e?.revenant || e.revenant.named === true) wearMarkedHealth(entity);
  if (e?.boss && entity)
    promoteStaffBoss(entity, { hp: Math.max(Math.round(entity.maxHealth) || 1, e.boss.hp), loot: false });
  // a body that took the name as it stood wears the name's stamp alone, on its kind's own sheet
  if (e?.revenant && entity) (e.revenant.named === true ? stampRevenant : standRevenant)(entity, e.revenant);
  if (entity && Number.isInteger(e?.side) && MOBILE_TEAMS[e.side] && MOBILE_TEAMS[e.side] !== 'PlayerAlly')
    entity.team = MOBILE_TEAMS[e.side];
}

/**
 * A foe of a tiered ground, built by its owner: its ring's strength on its health and its ground's on its blows, and a
 * Greater Giant's over it where it is one of Cyrodiil's eight.
 * @param {any} entity @param {{ ring: number, ground?: string, giant?: number }} tier
 */
function wearTier(entity, tier) {
  applyWildFoe(entity, { ring: tier.ring, ground: tier.ground });
  if (Number.isInteger(tier.giant)) applyGreaterGiant(entity, tier.giant);
}
