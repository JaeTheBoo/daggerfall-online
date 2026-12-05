// @ts-check
// One lane of the bestiary: every enemy's bodies in one place, at one Luck, level and Renown, rolled through the game's
// own chain - the spawn's loot (scenes/hostCombat.js spawnEnemyLoot) and the death's handlers (scenes/corpseMarker.js
// raiseEnemyDeath) - and tallied by what a body leaves. Each lane runs in its own worker (laneWorker.mjs), so the
// switches it sets here (the player's world, Renown) are its own.
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS, enemyEntityType } from '../../src/characters/enemy/enemyBasics.js';
import { spawnEnemyLoot } from '../../src/scenes/hostCombat.js';
import { raiseEnemyDeath } from '../../src/scenes/corpseMarker.js';
import { rarityRank, RARITY_ORDER } from '../../src/systems/loot/lootRarity.js';
import { isAmmunition } from '../../src/systems/item/itemTemplates.js';
import { familyOfNative } from '../../src/systems/armorMaterials.js';
import { rriNativeMaterialValue } from '../../src/systems/roleplayRealismItems/rriItems.js';
import { setUnleveledLootWorld, unleveledLootPreTransition, unleveledLootExteriorTransition } from '../../src/systems/unleveledLoot.js';
import { setSigilOnline, setSigilRenown } from '../../src/systems/sigil/sigil.js';
import { wildLootOpts } from '../../src/systems/wild/wildZone.js';
import { ELITE_LOOT_DROP_MULT, ELITE_LOOT_QUALITY_MULT } from '../../src/world/spawnedDungeons.js';
import { enemyIds } from './lootGame.mjs';

/** The ten metals, in WeaponMaterialTypes order: a weapon's material, and a plate piece's past 0x200. */
export const METALS = Object.freeze(['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric']);

/**
 * @typedef {object} LaneSpec
 * @property {string} id the lane's name in the output
 * @property {'outdoor'|'dungeon'|'server'|'elite'|'wild'} place where the bodies fall: outdoors (the player's own game
 *   rolls them), a single-player dungeon of `dungeonType`, an online dungeon (the game server rolls them), an Elite
 *   Dungeon, or the wild zone's `ring`
 * @property {number} luck the player's Luck
 * @property {number} level the player's level
 * @property {boolean} [gateOpen] the rarity gate reads level 15, where it is fully open, while every other roll reads
 *   `level` (Mentor Mode's split: mentorMode.js lootGateLevel and effectiveLevel)
 * @property {number} [dungeonType] DFRegion.DungeonTypes index, for `dungeon`
 * @property {number} [ring] the wild zone's ring, 1 (outer) to 4 (heart)
 * @property {number | null} [renown] the player's Renown online; null plays offline
 * @property {number} bodies how many bodies of each enemy
 * @property {'class' | null} [enemies] `class` rolls only the foes whose level is the player's; null rolls every one
 */

/** A body's piece of gear, as the bestiary counts it: a weapon (never ammunition), armour, jewellery or clothing. */
function gearKindOf(item) {
  if (item.group === 'Weapons') return isAmmunition(item) ? null : 'weapon';
  if (item.group === 'Armor') return 'armour';
  if (item.group === 'Jewellery') return 'jewellery';
  if (item.group === 'MensClothing' || item.group === 'WomensClothing') return 'clothing';
  return null;
}

/** A weapon's metal; an armour piece's leather, chain or plate metal (Roleplay & Realism's light and medium sets read by
 *  their own family). */
function materialOf(item) {
  if (item.group === 'Weapons') return METALS[item.material] ?? 'Other';
  const material = item.material | 0;
  if (material >= 0x200) return METALS[material - 0x200] ?? 'Other';
  return material >= 0x100 || familyOfNative(rriNativeMaterialValue(item)) === 1 ? 'Chain' : 'Leather';
}

/** An empty tally: counts of bodies and of what they left. */
function newTally() {
  return { bodies: 0, weapon: 0, armour: 0, jewellery: 0, clothing: 0, anyGear: 0, magicOrBetter: 0, rareOrBetter: 0, legendary: 0, pieces: 0,
    tiers: /** @type {Record<string, number>} */ ({}), weaponMetals: /** @type {Record<string, number>} */ ({}),
    armourMaterials: /** @type {Record<string, number>} */ ({}) };
}

/**
 * Roll one lane. `careerOf` is the booted game's (lootGame.mjs); `random` the lane's seeded stream, which is also
 * Math.random for the lane's length (laneWorker.mjs), since a few rolls inside the chain read it directly.
 * @param {LaneSpec} lane @param {{ careerOf: (id: number) => any, random: () => number }} game
 */
export function simulateLane(lane, { careerOf, random }) {
  const player = {
    isPlayer: true, level: lane.gateOpen ? 15 : lane.level, gender: 'male', items: [], stats: { luck: lane.luck },
    activeEffects: [], skills: new Array(35).fill(40), career: { luck: lane.luck },
    ...(lane.gateOpen ? { _mentor: { worldLevel: lane.level } } : {}),
  };
  setSigilOnline(lane.renown != null);
  if (lane.renown != null) setSigilRenown(lane.renown);
  if (lane.place === 'server') {
    // the game server rolls an online dungeon's bodies with no player: Unleveled Loot's arms stand down there
    setUnleveledLootWorld({ playerEntity: () => null });
  } else {
    setUnleveledLootWorld({
      playerEntity: () => player, insideDungeon: () => lane.place === 'dungeon', insideOpenShop: () => false,
      buildingQuality: () => 0, locationDungeonType: () => lane.dungeonType ?? 0,
    });
    if (lane.place === 'dungeon') unleveledLootPreTransition();
    else unleveledLootExteriorTransition();
  }
  const deathOptions = lane.place === 'server'
    ? { rolls: random, luck: lane.luck, room: true, level: lane.level }
    : { rolls: random, luck: lane.luck, ...(lane.gateOpen ? { level: lane.level } : {}) };
  /** @type {Record<number, ReturnType<typeof newTally>>} */
  const byEnemy = {};
  const enemies = lane.enemies === 'class' ? enemyIds().filter((id) => enemyEntityType(id) === 'class') : enemyIds();
  for (const id of enemies) {
    const basics = ENEMY_BASICS[id];
    const career = careerOf(id);
    const tally = newTally();
    for (let body = 0; body < lane.bodies; body++) {
      const enemy = makeEnemyEntity(id, basics, career, lane.level, random);
      enemy.basics = enemy.basics ?? basics;
      let spawnOptions = { rolls: random, luck: lane.luck };
      if (lane.place === 'elite') {
        enemy.elite = true;
        spawnOptions = { ...spawnOptions, lootDropMult: ELITE_LOOT_DROP_MULT, lootQualityMult: ELITE_LOOT_QUALITY_MULT };
      }
      if (lane.place === 'wild') {
        enemy.wildFoe = true;
        enemy.wildRing = lane.ring ?? 4;
        spawnOptions = wildLootOpts(spawnOptions, lane.ring ?? 4);
      }
      spawnEnemyLoot(enemy, id, basics, player, spawnOptions);
      raiseEnemyDeath(enemy, deathOptions);
      tally.bodies++;
      const kinds = new Set();
      let bestRank = -1;
      for (const item of enemy.items ?? []) {
        if (!item) continue;
        const kind = gearKindOf(item);
        if (!kind) continue;
        kinds.add(kind);
        tally.pieces++;
        const rank = rarityRank(item);
        bestRank = Math.max(bestRank, rank);
        const tier = RARITY_ORDER[rank] ?? 'other';
        tally.tiers[tier] = (tally.tiers[tier] ?? 0) + 1;
        if (kind === 'weapon') tally.weaponMetals[materialOf(item)] = (tally.weaponMetals[materialOf(item)] ?? 0) + 1;
        if (kind === 'armour') tally.armourMaterials[materialOf(item)] = (tally.armourMaterials[materialOf(item)] ?? 0) + 1;
      }
      for (const kind of kinds) tally[kind]++;
      if (kinds.size) tally.anyGear++;
      if (bestRank >= 1) tally.magicOrBetter++;
      if (bestRank >= 2) tally.rareOrBetter++;
      if (bestRank >= 3) tally.legendary++;
    }
    byEnemy[id] = tally;
  }
  return byEnemy;
}
