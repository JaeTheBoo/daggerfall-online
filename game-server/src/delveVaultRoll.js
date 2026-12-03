// @ts-check
// A delve's vault rolled on a judge's thread for a share's receipt (src/net/delve/delveReceipt.js): the page's own
// chain (delveVault.js rollVault over the dungeon's pile, roomBaseRoll.js rollPileLoot) on the receipt's seed, at
// the level the home holds. The dungeon's type is the files' word for the room the receipt names. Luck is the
// room's 50, as a dungeon's shared roll reads it. Answers the list as the spoils' wire carries it.
import { rollVault, vaultSource } from '../../src/systems/delve/delveVault.js';
import { lootPlace, rollPileLoot } from '../../src/scenes/roomBaseRoll.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { actPlaceOf } from '../../src/systems/actPlace.js';

const VAULT_LUCK = 50;

/** `fn` run with every stray draw on `rolls`, so the vault is its seed's alone. @template T @param {() => number} rolls @param {() => T} fn @returns {T} */
function withDice(rolls, fn) {
  const was = Math.random;
  Math.random = rolls;
  try {
    return fn();
  } finally {
    Math.random = was;
  }
}

/** The dungeon type the files name for room `w`, or undefined where they name none. @param {string} w */
export function vaultDungeonType(w) {
  const place = actPlaceOf({ at: w });
  return place && place.kind === 'dungeon' && Number.isSafeInteger(place.dungeonType) ? place.dungeonType : undefined;
}

/**
 * The share's vault on seed `seed` at level `level`: its piece, the dungeon's pile and its gold, each as a spoil.
 * @param {number} seed @param {number} level @param {{ dungeonType?: number, elite?: boolean, gender?: string }} at
 */
export function delveVaultList(seed, level, { dungeonType, elite = false, gender = 'male' }) {
  const rolls = seededRng(((seed >>> 0) ^ 0x64766c74) >>> 0);
  const place = lootPlace({ location: { mapTableData: { dungeonType } } });
  const items = withDice(rolls, () => rollVault(() => rollPileLoot(place, { rolls, level, gender, luck: VAULT_LUCK }), level, vaultSource(dungeonType, elite, level), rolls));
  return items.map((it) => (isGoldPieces(it) ? { kind: 'gold', gold: it.stackCount ?? 0 } : { kind: 'item', item: it }));
}
