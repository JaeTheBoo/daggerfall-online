// @ts-check
// The dungeons the port makes on map ids of its own (src/net/madeDungeonIds.js), each built as its page builds it:
// the same shared rule on the same seed, so the server lays out the page's blocks and stands the page's foes at the
// page's indices. A spawned dungeon on a Bay pixel is the template the world's roll picks for that pixel, cloned
// under the pixel's id and dressed as where it stands (scenes/spawnGroundHost.js _spawnCloneAt). The server does not
// read the ground, so it never refuses a spawn its page stands; it refuses one where a location stands or the roll
// stands none. A capital's castle is its Bay palace's halls under the capital's id, laid whole.
import { longitudeLatitudeToMapPixel, REGION_NAMES, getWorldClimateSettings, LOCATION_TYPES } from '../../src/formats/mapsFile.js';
import { regionOfTheatre } from '../../src/formats/mapsTables.js';
import { THEATRE_KEYS } from '../../src/world/worldWide/worldGrid.js';
import { spawnTemplates, pickTemplate, synthesizeDungeonLocation, spawnsDungeon, isEliteSpawn, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { CAPITALS, capitalPlaceId, capitalCentre, capitalCentrePixel } from '../../src/world/tamrielCapitals.js';
import { capitalCastleDungeon, registerCastleBlocks, CASTLE_DUNGEON_TYPE } from '../../src/world/capitalCastles.js';
import { spawnBayPixel, capitalOfCastleId } from '../../src/net/madeDungeonIds.js';
import { installWorldDataReplacement, bindWorldDataBlocks, boundWorldDataBlocks, registerPortBlockOf } from '../../src/formats/worldData/worldDataReplacement.js';
import { installCuratedBlocks } from '../../src/world/dungeon/curatedInstall.js';

/** @type {WeakMap<object, { index: Map<string, any>, templates: any[] }>} per maps, read once a thread */
const spawnsOf = new WeakMap();

/**
 * The world host's location index as its boot fills it (scenes/world.js `locationIndex`): every MAPS.BSA location with
 * an exterior, keyed by its pixel, in region and row order; and the spawns' templates off it, in that order.
 * @param {any} maps
 */
export function spawnIndexOf(maps) {
  let had = spawnsOf.get(maps);
  if (!had) {
    const index = new Map();
    // BAY-OWN: MAPS.BSA's rows are the Bay's own data, and a pixel's key is its row's pixel
    for (let r = 0; r < maps.regionCount; r++) {
      const region = maps.getRegion(r);
      if (!region) continue;
      for (let l = 0; l < region.locationCount; l++) {
        const loc = maps.getLocation(r, l);
        if (!loc?.exterior?.exteriorData) continue;
        const p = longitudeLatitudeToMapPixel(loc.mapTableData.longitude, loc.mapTableData.latitude);
        index.set(`${p.x},${p.y}`, loc);
      }
    }
    had = { index, templates: spawnTemplates(index.values(), isMainStoryDungeon) };
    spawnsOf.set(maps, had);
  }
  return had;
}

/**
 * The spawned dungeon on Bay pixel (px, py), cloned as its page clones it, or null where a location stands or the
 * world's roll stands none. @param {any} maps @param {number} px @param {number} py
 */
export function baySpawnAt(maps, px, py) {
  const { index, templates } = spawnIndexOf(maps);
  if (index.has(`${px},${py}`) || !spawnsDungeon(WORLD_SALT, px, py)) return null;
  const template = pickTemplate(templates, WORLD_SALT, px, py);
  if (!template) return null;
  const regionIndex = maps.getRegionIndexAt(px, py);
  const where = { regionIndex, regionName: REGION_NAMES[regionIndex], politic: maps.getPoliticIndex(px, py), climate: getWorldClimateSettings(maps.getClimateIndex(px, py)) };
  return synthesizeDungeonLocation(template, { salt: WORLD_SALT, px, py, where, elite: isEliteSpawn(WORLD_SALT, px, py) });
}

/**
 * Capital k's castle, its centre's dungeon, as its page's clone carries it (world/tamrielCapitals.js
 * synthesizeCapitalLocation, scenes/tamrielPlacesHost.js capitalCloneOf): its halls, its id, a castle's type, its
 * province's region and `capital`, which keeps it whole. The climate only picks the page's textures, which the server
 * does not draw; it is read off the server's map at the capital's pixel. Null for no capital. @param {any} maps @param {number} k
 */
export function capitalCastleAt(maps, k) {
  const cap = CAPITALS[k];
  const mapId = capitalPlaceId(k, 0);
  const dungeon = cap ? capitalCastleDungeon(k, mapId) : null;
  if (!dungeon) return null;
  const regionIndex = regionOfTheatre(THEATRE_KEYS.indexOf(cap.province));
  const at = capitalCentrePixel(k);
  return {
    name: cap.name, regionIndex, regionName: REGION_NAMES[regionIndex], politic: 128 + regionIndex,
    climate: getWorldClimateSettings(maps.getClimateIndex(at?.px ?? 0, at?.py ?? 0)),
    hasDungeon: true, dungeon,
    mapTableData: { mapId, locationType: LOCATION_TYPES.TownCity, dungeonType: CASTLE_DUNGEON_TYPE },
    capital: Object.freeze({ key: cap.key, k, s: capitalCentre(cap) }),
  };
}

/** Whether the port's own blocks are on the files' door: once a thread. */
let blocksMade = false;

/**
 * The port's own blocks a made dungeon lays, on the world-data door as the page's boot puts them
 * (scenes/modWorldData.js loadModWorldData): a game-made dungeon's curated block (world/dungeon/curatedSplice.js) and
 * the castles' halls. A port block is served whatever the door's switch says, so no MAPS.BSA dungeon's blocks change.
 * @param {{ blocks: any }} files
 */
export function madeBlocks(files) {
  if (!boundWorldDataBlocks()) {
    installWorldDataReplacement();
    bindWorldDataBlocks(files.blocks);
  }
  if (blocksMade) return;
  installCuratedBlocks();
  registerCastleBlocks(registerPortBlockOf);
  blocksMade = true;
}

/**
 * The location of a dungeon the port made on map id `mapId`, as its page builds it, or null for an id the server
 * builds no dungeon for. The port's blocks it may lay are put on the door first. @param {{ maps: any, blocks?: any }} files
 * @param {number} mapId
 */
export function madeDungeonOf(files, mapId) {
  const bay = spawnBayPixel(mapId);
  const k = capitalOfCastleId(mapId);
  const location = bay ? baySpawnAt(files.maps, bay[0], bay[1]) : k != null ? capitalCastleAt(files.maps, k) : null;
  if (location && files.blocks) madeBlocks(files);
  return location;
}
