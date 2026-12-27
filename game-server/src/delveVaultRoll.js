// @ts-check
// A delve's vault rolled on a judge's thread for a share's receipt (src/net/delve/delveReceipt.js): the page's own
// chain (delveVault.js rollVault over the dungeon's pile, roomBaseRoll.js rollPileLoot) on the receipt's seed, at
// the level the home holds. The pile is the dungeon's the receipt's room is laid from, as the room's own piles are
// (levels.js roomDungeonLocation): past the Bay, on the roll the room names. Luck is the room's 50, as a dungeon's
// shared roll reads it. Answers the list as the spoils' wire carries it.
import { MapsFile } from '../../src/formats/mapsFile.js';
import { rollVault, vaultSource } from '../../src/systems/delve/delveVault.js';
import { lootPlace, rollPileLoot } from '../../src/scenes/roomBaseRoll.js';
import { seededRng } from '../../src/systems/wind/wind.js';
import { isGoldPieces } from '../../src/systems/inventory.js';
import { roomDungeonLocation } from './levels.js';
import { dungeonRoomIdOf, roomLaidRoll } from './dungeonRoomRoll.js';
import { pastTheBayMaps, spawnIndexOf } from './madeDungeons.js';
import { warmLairs } from './pastTheBayLairs.js';
import { setCityMaps } from '../../src/world/cityDistance.js';
import { dungeonFarGrade } from '../../src/systems/dungeon/farDungeon.js';
import { farLootAt } from '../../src/systems/loot/farLoot.js';
import { cyrodiilMask } from '../../src/systems/wild/cyrodiilZone.js';

const VAULT_LUCK = 50;

/** A dungeon this thread cannot lay: its pile rolls no table, so its vault is its piece and its gold. */
const UNLAID_DUNGEON = Object.freeze({ mapTableData: Object.freeze({}) });

/** The files a vault's dungeon is laid from on this thread, as a room worker's are; null until vaultDungeonsReady. */
let dungeonFiles = null;

/**
 * Readies this judge's thread to lay a vault's dungeon as its room is laid: maps of its own, uncomposed as a room
 * worker's, over the judge's own blocks and file reader. The lairs and spawns past the Bay are made now, since their
 * first build takes longer than an act may run. The world-data door is never put up here: the judge's place reader
 * types a classic building with it down (judgeLaidPlaces.js). Call it once the continent is installed.
 * @param {{ blocks: any, bytes: (name: string) => Uint8Array }} judgeFiles the judge's files (judgePlaces.js)
 */
export function vaultDungeonsReady({ blocks, bytes }) {
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  setCityMaps(maps);
  const files = { maps, blocks, bytes };
  warmLairs(files);
  pastTheBayMaps(maps);
  spawnIndexOf(maps);
  cyrodiilMask();
  dungeonFiles = files;
}

/**
 * The location vault room `room` is laid from, on `dayRoll` where it names a day: its dungeon as the room's own piles
 * see it. Null where the room names a day and `dayRoll` is not that day's, so the vault cannot be rolled yet. A room
 * this thread cannot lay (no game files, an id that names no dungeon) answers UNLAID_DUNGEON.
 * @param {string} room the receipt's room
 * @param {?{ day: number, roll: object }} [dayRoll] the day's roll the judge's main thread read for it (vaultDayRoll.js)
 */
export function vaultLocationOf(room, dayRoll = null) {
  const laid = roomLaidRoll(room, dayRoll);
  if (laid === undefined) return null;
  const mapId = dungeonRoomIdOf(room);
  const location = dungeonFiles && mapId !== null ? roomDungeonLocation(dungeonFiles, mapId, laid) : null;
  return location?.hasDungeon ? location : UNLAID_DUNGEON;
}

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

/**
 * The share's vault on seed `seed` at level `level`: its piece, the pile of the dungeon at `location` and its gold,
 * each as a spoil. `elite` is the receipt's word for the site, which ladders the piece.
 * @param {number} seed @param {number} level
 * @param {{ location?: any, elite?: boolean, gender?: string }} at
 */
export function delveVaultList(seed, level, { location = UNLAID_DUNGEON, elite = false, gender = 'male' }) {
  const rolls = seededRng(((seed >>> 0) ^ 0x64766c74) >>> 0);
  const farGrade = dungeonFarGrade(location);
  const place = lootPlace({ location, superTier: location.superTier === true, farGrade });
  const dungeonType = location.mapTableData?.dungeonType;
  const rollPile = () => rollPileLoot(place, { rolls, level, gender, luck: VAULT_LUCK });
  const items = withDice(rolls, () => rollVault(rollPile, level, vaultSource(dungeonType, elite, level, farLootAt(farGrade, level)), rolls));
  return items.map((it) => (isGoldPieces(it) ? { kind: 'gold', gold: it.stackCount ?? 0 } : { kind: 'item', item: it }));
}
