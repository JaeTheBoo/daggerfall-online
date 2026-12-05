// @ts-check
// The game's loot and foes, booted in a Node worker the way a player's game runs them: every mod on (the shipped
// default), with the switches an online room forces on top, Loot Rarity on, the loot hooks the game's boot installs,
// Enemy Expansion with Meaner Monsters, and the player's own MAGIC.DEF and careers read from ARENA2. A worker boots it
// once; each lane then names its own player, place and Renown (simulateLane.mjs).
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { setPref } from '../../src/systems/uiPrefs.js';
import { MOD_SETTINGS, setModSetting } from '../../src/systems/modSettings.js';
import { ONLINE_FORCED_SETTINGS } from '../../src/systems/online/onlineLane.js';
import { LOOT_RARITY_KEY } from '../../src/systems/loot/lootRarity.js';
import { setMagicItemTemplates } from '../../src/systems/loot/loot.js';
import { readMagicDef } from '../../src/formats/magicDef.js';
import { installRoleplayRealismItems } from '../../src/systems/roleplayRealismItems/rriInstall.js';
import { installHealingSupply } from '../../src/systems/healingSupply.js';
import { installRestItemLoot } from '../../src/systems/rest/restItems.js';
import { installUnleveledLoot } from '../../src/systems/unleveledLoot.js';
import { installSurvivalLoot } from '../../src/systems/survival/loot.js';
import { corpseFoodOn } from '../../src/systems/survival/switch.js';
import { installEnemyExpansion } from '../../src/systems/enemyExpansion/dexInstall.js';
import { installPcaao } from '../../src/combat/pcaao.js';
import { loadEnemyCareer } from '../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { MOBILE_TYPES } from '../../src/characters/mobile/mobileTypes.js';

/** The ARENA2 folder the tools read: ARENA2_PATH, as every tool and test names it. */
export function arena2PathOf(environment = process.env) {
  const path = environment.ARENA2_PATH;
  if (!path || !existsSync(join(path, 'MONSTER.BSA'))) {
    throw new Error('Set ARENA2_PATH to your ARENA2 folder (sh tools/fetch-data.sh fetches it).');
  }
  return path;
}

/** Every enemy the game stands, by id: the base game's, Enemy Expansion's, never the horse a rider sits on. */
export function enemyIds() {
  return Object.keys(ENEMY_BASICS)
    .map(Number)
    .filter((id) => id !== MOBILE_TYPES.Horse_Invalid);
}

/**
 * Boot the game's loot once for this process. Answers the ARENA2 reader and each enemy's career, read ahead so a lane
 * builds its foes with no wait.
 * @param {{ arena2Path: string }} options
 */
export async function bootLootGame({ arena2Path }) {
  const readArena2 = (/** @type {string} */ name) => new Uint8Array(readFileSync(join(arena2Path, name)));
  for (const [vendor, definition] of Object.entries(MOD_SETTINGS)) {
    if (/** @type {any} */ (definition).keys?.Enabled) setModSetting(vendor, 'Enabled', true);
  }
  for (const [vendor, forced] of Object.entries(ONLINE_FORCED_SETTINGS)) {
    for (const [key, value] of Object.entries(forced)) {
      try {
        setModSetting(vendor, key, value);
      } catch {
        // a forced setting that is no declared switch here is the room's word alone
      }
    }
  }
  setPref(LOOT_RARITY_KEY, true);
  await installRoleplayRealismItems({ fetchBytes: async () => new Uint8Array(0) });
  installHealingSupply();
  installRestItemLoot();
  installUnleveledLoot();
  installSurvivalLoot({ enabled: corpseFoodOn });
  installPcaao();
  installEnemyExpansion({ on: true, meaner: true, log: () => {} });
  setMagicItemTemplates(readMagicDef(readArena2('MAGIC.DEF')));
  /** @type {Map<number, any>} */
  const careers = new Map();
  for (const id of enemyIds()) careers.set(id, await loadEnemyCareer(id, async (name) => readArena2(name)));
  return { readArena2, careerOf: (/** @type {number} */ id) => careers.get(id) ?? null };
}
