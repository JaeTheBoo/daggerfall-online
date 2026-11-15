// @ts-check
// An Ocean Hole's abyss's loot on the server: a container's base rolled in an abyss's room takes the abyss's upgrade
// (src/systems/loot/abyssLoot.js) at the very draw its page's listeners take it, on the loot events the shared roll
// raises (scenes/roomBaseRoll.js), so the base is the one its page shows. A thread runs many rooms and a roll is one
// synchronous call, so the listeners act only inside `inAbyss`.
import { tableLootSpawned } from '../../src/systems/loot/loot.js';
import { enemyLootSpawned } from '../../src/characters/enemy/enemyEntity.js';
import { upgradeAbyssLoot } from '../../src/systems/loot/abyssLoot.js';

let rolling = false;
let installed = false;

/** The two listeners, once a thread, after every listener the room's mods put on: the mod's own order. */
function install() {
  if (installed) return;
  installed = true;
  const upgrade = (key, items, worn, e) => {
    if (rolling && e.where === 'dungeon' && e.roller) upgradeAbyssLoot(key, items, worn, e.rolls ?? Math.random, e.roller);
  };
  tableLootSpawned.add((e) => upgrade(e.key, e.items, [], e));
  enemyLootSpawned.add((e) => upgrade(e.lootTableKey, e.items, e.worn ?? [], e));
}

/**
 * `roll()`'s answer, rolled as an abyss's where `abyss` holds, else as it is. @template T
 * @param {boolean} abyss @param {() => T} roll @returns {T}
 */
export function inAbyss(abyss, roll) {
  if (!abyss) return roll();
  install();
  const was = rolling;
  rolling = true;
  try {
    return roll();
  } finally {
    rolling = was;
  }
}
