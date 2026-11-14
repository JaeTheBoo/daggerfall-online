// @ts-check
// The dungeons the port makes on map ids of its own (src/net/madeDungeonIds.js), each built as its page builds it:
// the same shared rule on the same seed, so the server lays out the page's blocks and stands the page's foes at the
// page's indices. A spawned dungeon on a Bay pixel is the template the world's roll picks for that pixel, cloned
// under the pixel's id and dressed as where it stands (scenes/spawnGroundHost.js _spawnCloneAt). The server does not
// read the ground, so it never refuses a spawn its page stands; it refuses one where a location stands or the roll
// stands none.
import { longitudeLatitudeToMapPixel, REGION_NAMES, getWorldClimateSettings } from '../../src/formats/mapsFile.js';
import { spawnTemplates, pickTemplate, synthesizeDungeonLocation, spawnsDungeon, isEliteSpawn, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { spawnBayPixel } from '../../src/net/madeDungeonIds.js';
import { installWorldDataReplacement, bindWorldDataBlocks, boundWorldDataBlocks } from '../../src/formats/worldData/worldDataReplacement.js';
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

/** Whether the port's own blocks are on the files' door: once a thread. */
let blocksMade = false;

/**
 * The port's own blocks a made dungeon lays, on the world-data door as the page's boot puts them
 * (scenes/modWorldData.js loadModWorldData): a game-made dungeon's curated block (world/dungeon/curatedSplice.js).
 * A port block is served whatever the door's switch says, so no MAPS.BSA dungeon's blocks change.
 * @param {{ blocks: any }} files
 */
export function madeBlocks(files) {
  if (!boundWorldDataBlocks()) {
    installWorldDataReplacement();
    bindWorldDataBlocks(files.blocks);
  }
  if (!blocksMade) installCuratedBlocks();
  blocksMade = true;
}

/**
 * The location of a dungeon the port made on map id `mapId`, as its page builds it, or null for an id the server
 * builds no dungeon for. The port's blocks it may lay are put on the door first. @param {{ maps: any, blocks?: any }} files
 * @param {number} mapId
 */
export function madeDungeonOf(files, mapId) {
  const bay = spawnBayPixel(mapId);
  const location = bay ? baySpawnAt(files.maps, bay[0], bay[1]) : null;
  if (location && files.blocks) madeBlocks(files);
  return location;
}
