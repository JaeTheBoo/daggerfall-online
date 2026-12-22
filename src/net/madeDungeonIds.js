// @ts-check
// The map ids of the dungeons the port makes that the game server builds as their pages build them
// (game-server/src/madeDungeons.js). The relay leaves their layout foes to the server, as it leaves a MAPS.BSA
// dungeon's (server/src/gsDungeons.js). Each test is arithmetic on the id alone, with no world code, so the relay's
// bundle reads it. The lanes are the world modules' own, held equal by test/server/gameserver_madedungeons.test.js.
import { CAPITAL_LANE } from '../world/capitalLane.js';
import { isHallMapId } from './wire.js';

/** A spawned dungeon on a Bay pixel: the world's one salt in the id's high 12 bits (world/spawnedDungeons.js WORLD_SALT). */
export const SPAWN_BAY_LANE = 1;
/** The Bay's pixel ids, getMapPixelID's ceiling: a spawn on the Bay keeps its pixel's id in the low 20 bits. */
const BAY_PIXEL_IDS = 500000;
const LANE = 0x100000;

/** Whether `id` is a spawned dungeon's on a Bay pixel. A MAPS.BSA dungeon may share the lane; the server finds it first. */
export const isSpawnBayId = (/** @type {number} */ id) =>
  Number.isSafeInteger(id) && id > 0 && id <= 0xffffffff && Math.floor(id / LANE) === SPAWN_BAY_LANE && id % LANE < BAY_PIXEL_IDS;

/** The Bay pixel a spawn's id names, `[px, py]`, or null for any other id. @param {number} id */
export function spawnBayPixel(id) {
  if (!isSpawnBayId(id)) return null;
  const low = id % LANE;
  return [low % 1000, Math.floor(low / 1000)];
}

/** A spawned dungeon past the Bay: the world's spawn lane, 512 steps of the id's high 12 bits, over the pixel's key
 *  with the bit no Bay pixel's id carries (world/worldWide/worldLanes.js SPAWN_WORLD_LANE, worldLaneMapId). */
export const SPAWN_WORLD_STEPS = Object.freeze([0x380, 0x580]);
const WORLD_FLAG = 0x80000;

/** Whether `id` is a spawned dungeon's past the Bay. No MAPS.BSA id and no other lane the port makes carries it. */
export const isSpawnWorldId = (/** @type {number} */ id) => {
  if (!Number.isSafeInteger(id) || id <= 0 || id > 0xffffffff || (id % LANE) < WORLD_FLAG) return false;
  const step = Math.floor(id / LANE);
  return step >= SPAWN_WORLD_STEPS[0] && step < SPAWN_WORLD_STEPS[1];
};

/** A lair past the Bay: the lairs' one lane, the bit no Bay pixel's id carries and its cell's index, every one of the
 *  low 19 bits' values a cell (world/tamrielDungeons.js lairPlaceId, world/tamrielCountry.js LAIR_LANE). */
export const LAIR_STEP = 0x340;

/** The lair cell whose map id `id` is, or null for any other id. @param {number} id */
export function lairCellOfId(id) {
  if (!Number.isSafeInteger(id) || id <= 0 || id > 0xffffffff || Math.floor(id / LANE) !== LAIR_STEP) return null;
  const low = id % LANE;
  return low >= WORLD_FLAG ? low - WORLD_FLAG : null;
}

/** A capital's castle is its centre's dungeon: the capitals' lane, 0x80000 and the capital's ordinal (world/tamrielCapitals.js capitalPlaceId). */
const CAPITAL_FLAG = 0x80000;
/** The capitals that hold a castle (world/capitalCastles.js CAPITAL_CASTLE_HALLS). */
export const CASTLE_CAPITALS = 7;

/** The capital whose castle map id `id` is, its ordinal, or null for any other id. @param {number} id */
export function capitalOfCastleId(id) {
  if (!Number.isSafeInteger(id) || id <= 0 || id > 0xffffffff || Math.floor(id / LANE) !== CAPITAL_LANE) return null;
  const k = (id % LANE) - CAPITAL_FLAG;
  return k >= 0 && k < CASTLE_CAPITALS ? k : null;
}

/** The arena's undercroft, the fighters' hall under the colosseum: an id MAPS.BSA could hold, with no row
 *  (world/arena/arenaCity.js UNDERCROFT_MAP_ID). */
export const UNDERCROFT_ID = 211207;

/** An Ocean Hole's abyss in the Bay: the mod's own lane over its pit's Bay pixel id (world/oceanHoles.js getAbyssMapId). */
export const ABYSS_BAY_LANE = 0x600;
/** An abyss past the Bay: the world's abyss lane, 512 steps of the id's high 12 bits, over the pit's key with the bit no
 *  Bay pixel's id carries (world/worldWide/worldLanes.js ABYSS_WORLD_LANE, worldLaneMapId). */
export const ABYSS_WORLD_STEPS = Object.freeze([0x600, 0x800]);

/** Whether `id` is an Ocean Hole's abyss's, in the Bay or past it (world/oceanHoles.js isAbyssMapId). @param {number} id */
export const isAbyssId = (id) => {
  if (!Number.isSafeInteger(id) || id <= 0 || id > 0xffffffff) return false;
  const step = Math.floor(id / LANE);
  const low = id % LANE;
  return (step === ABYSS_BAY_LANE && low < BAY_PIXEL_IDS) || (low >= WORLD_FLAG && step >= ABYSS_WORLD_STEPS[0] && step < ABYSS_WORLD_STEPS[1]);
};

/** Whether the game server builds the dungeon of map id `id` though MAPS.BSA has no row for it: a Cyrodiil hall's
 *  among them (net/wire.js isHallMapId). @param {number} id */
export const madeDungeonId = (id) => isSpawnBayId(id) || isSpawnWorldId(id) || lairCellOfId(id) != null || capitalOfCastleId(id) != null || id === UNDERCROFT_ID || isAbyssId(id) || isHallMapId(id);

/** Whether the dungeon of map id `id` is drawn again each day online: a lair past the Bay, or a spawned dungeon there
 *  (world/dungeon/dungeonDayRoll.js). Its room names the day it was drawn for (net/instanceRoom.js). @param {number} id */
export const isRerollingId = (id) => lairCellOfId(id) !== null || isSpawnWorldId(id);

/** Whether such a dungeon is laid whole whatever size the world draws for its id: a castle and the undercroft never
 *  shrink (world/smallerDungeons.js dungeonSizeFor). @param {number} id */
export const madeDungeonWhole = (id) => capitalOfCastleId(id) != null || id === UNDERCROFT_ID;

/** Whether such a dungeon is laid at the size the world draws for another dungeon's id, which only the maps can tell:
 *  an abyss borrows a MAPS.BSA dungeon at that dungeon's size (world/oceanHoles.js onlineAbyssTemplate). @param {number} id */
export const madeDungeonBorrowed = (id) => isAbyssId(id);
