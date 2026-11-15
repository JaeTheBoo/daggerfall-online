// @ts-check
// OH-E (Ocean Holes): OnTableLootSpawned / OnEnemyLootSpawned - a pile or a corpse rolled while the abyss is being built,
// is the player's bound abyss, or is the Recall back to it: the abyss's upgrade (systems/loot/abyssLoot.js), which the
// game server's rolls take too. Out of scenes/world.js bootWorld whole (HOST-SPLIT, EVENT-RULES 2026-10-25 - the
// host's room for SD-REZ's wiring); the host calls it once per world and keeps the off it answers.
import { tableLootSpawned } from '../systems/loot/loot.js';   // OH-E: LootTables.OnLootSpawned
import { enemyLootSpawned } from '../characters/enemy/enemyEntity.js';   // OH-E: EnemyEntity.OnLootSpawned
import { upgradeAbyssLoot } from '../systems/loot/abyssLoot.js';

/**
 * The abyss's two loot listeners, installed - and the one call that removes both.
 * AUDIT OH-F B3: the dungeon's loot alone - DFU's build is one synchronous call and the exterior is off inside, so
 * ShouldUpgradeLoot never meets another host's roll; the port's build awaits, and the street runs meanwhile.
 * PARTY-LOOT: the raiser's dice and roller when it hands them (a room's shared base rolls on the room's - the party's
 * level and gender, the room's stream), else the player's, as before.
 * @param {{ shouldUpgradeLoot: () => boolean }} ohAbyss @param {() => any} player the player entity, read at each roll
 * @returns {() => void}
 */
export function ohLootUpgrades(ohAbyss, player) {
  const ohUpgrade = (key, items, worn = [], where = null, rolls = Math.random, roller = player()) => {
    if (where !== 'dungeon' || !ohAbyss.shouldUpgradeLoot()) return;
    upgradeAbyssLoot(key, items, worn, rolls, roller);
  };
  const offTable = tableLootSpawned.add((e) => ohUpgrade(e.key, e.items, [], e.where, e.rolls ?? Math.random, e.roller ?? player()));
  const offEnemy = enemyLootSpawned.add((e) => ohUpgrade(e.lootTableKey, e.items, e.worn, e.where, e.rolls ?? Math.random, e.roller ?? player()));
  return () => { offTable(); offEnemy(); };
}
