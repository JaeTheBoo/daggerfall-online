// @ts-check
// The dungeons the port makes on map ids of its own (src/net/madeDungeonIds.js), each built as its page builds it:
// the same shared rule on the same seed, so the server lays out the page's blocks and stands its foes at its indices.
// A Bay spawn is the template the world's roll picks for its pixel, cloned under the pixel's id and dressed as where
// it stands (scenes/spawnGroundHost.js _spawnCloneAt). The server reads no ground, so it refuses one only where a
// location stands or the roll stands none. Past the Bay the pixel is dressed off the continent (serverTamriel.js), and
// one is refused where the page stands none: the sea, past the Veil and Cyrodiil's tiers (their halls stand there). A
// lair past the Bay is its page's place host's (pastTheBayLairs.js). A castle is its Bay palace's halls under the capital's id and the
// undercroft its stair's record under Daggerfall city, both laid whole. An abyss is its pit's world template, renamed.
import { longitudeLatitudeToMapPixel, REGION_NAMES, getWorldClimateSettings, LOCATION_TYPES, CLIMATES } from '../../src/formats/mapsFile.js';
import { regionOfTheatre } from '../../src/formats/mapsTables.js';
import { THEATRE_KEYS } from '../../src/world/worldWide/worldGrid.js';
import { spawnTemplates, pickTemplate, synthesizeDungeonLocation, spawnsDungeon, isEliteSpawn, WORLD_SALT } from '../../src/world/spawnedDungeons.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { CAPITALS, capitalPlaceId, capitalCentre, capitalCentrePixel } from '../../src/world/tamrielCapitals.js';
import { capitalCastleDungeon, registerCastleBlocks, CASTLE_DUNGEON_TYPE } from '../../src/world/capitalCastles.js';
import { spawnBayPixel, capitalOfCastleId, isSpawnWorldId, lairCellOfId, UNDERCROFT_ID, isAbyssId } from '../../src/net/madeDungeonIds.js';
import { abyssPitOfId, onlineAbyssTemplate, cloneDungeon, buildDungeonName } from '../../src/world/oceanHoles.js';
import { undercroftLocation, ARENA_REGION, ARENA_LOCATION } from '../../src/world/arena/arenaCity.js';
import { lairAt } from './pastTheBayLairs.js';
import { worldLanePixel } from '../../src/world/worldWide/worldLanes.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { groundMaps } from '../../src/world/tamriel/tamrielGround.js';
import { etherClimateIndex, etherPoliticIndex, inEther } from '../../src/world/ethericSea.js';
import { ETHER_REGION } from '../../src/world/etherPlaces.js';
import { cyrodiilMask } from '../../src/systems/wild/cyrodiilZone.js';
import { wildInside } from '../../src/systems/wild/wildMask.js';
import { tamrielInstalled } from './serverTamriel.js';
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

/** @type {WeakMap<object, any>} per maps: its readers composed past the Bay */
const composedOf = new WeakMap();

/**
 * The maps' readers as the page composes them (scenes/world.js) over the continent and the Eltheric Ocean, on a view
 * that leaves the files' own maps as they are. The Bay's coasts are not dilated: a pixel past the Bay never reads them.
 * @param {any} maps
 */
export function pastTheBayMaps(maps) {
  let view = composedOf.get(maps);
  if (!view) {
    view = Object.create(maps);
    groundMaps(view);
    view.getClimateIndex = etherClimateIndex(view.getClimateIndex.bind(view));
    view.getPoliticIndex = etherPoliticIndex(view.getPoliticIndex.bind(view), ETHER_REGION);
    composedOf.set(maps, view);
  }
  return view;
}

/**
 * The spawned dungeon on world pixel (px, py) past the Bay, cloned as its page clones it, or null: no continent
 * installed, a Bay pixel, a pixel the world's roll stands none on, or one its page never stands a spawn on.
 * @param {any} maps @param {number} px @param {number} py
 */
export function worldSpawnAt(maps, px, py) {
  if (!tamrielInstalled() || inBay(px, py) || inEther(px, py) || !spawnsDungeon(WORLD_SALT, px, py)) return null;
  const view = pastTheBayMaps(maps);
  const tiers = cyrodiilMask();
  if (view.getClimateIndex(px, py) === CLIMATES.Ocean || (tiers && wildInside(tiers, px, py))) return null;
  const template = pickTemplate(spawnIndexOf(maps).templates, WORLD_SALT, px, py);
  if (!template) return null;
  const regionIndex = view.getRegionIndexAt(px, py);
  const where = { regionIndex, regionName: REGION_NAMES[regionIndex], politic: view.getPoliticIndex(px, py), climate: getWorldClimateSettings(view.getClimateIndex(px, py)) };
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

/**
 * The arena's undercroft as its stair's page builds it (scenes/world.js arenaDoorTarget): its own record under
 * Daggerfall city's. The Imperial City's arena shares its room; its blocks, its type and its ids are the undercroft's
 * own, so its layout and its foes are the same under either city. Null with no city row. @param {any} maps
 */
export function undercroftAt(maps) {
  // BAY-OWN: Daggerfall city is a MAPS.BSA row
  const city = maps.getLocation(ARENA_REGION, ARENA_LOCATION);
  return city ? undercroftLocation(city) : null;
}

/**
 * The abyss whose map id is `mapId`, as its page borrows it (scenes/oceanHolesAbyss.js tryEnterPit): the world's
 * template for its pit cloned under the abyss's name. It keeps its template's map table, which its page lays it out
 * and sizes it by; `abyss` names the id it is renamed to and its pit. Null for no pit or no template.
 * @param {any} maps @param {number} mapId
 */
export function abyssAt(maps, mapId) {
  const pit = abyssPitOfId(mapId);
  const rows = { regionCount: maps.regionCount, baseLocationCount: (r) => maps.baseLocationCount(r), location: (r, i) => maps.getLocation(r, i) };
  const found = pit ? onlineAbyssTemplate(pit[0], pit[1], rows) : null;
  if (!found) return null;
  return { ...cloneDungeon(found.template, buildDungeonName(pit[0], pit[1])), abyss: Object.freeze({ id: mapId, pit }) };
}

/** Whether a dungeon room, an instance's too, is of a dungeon the port made past the Bay. @param {string} key */
export function pastTheBayRoom(key) {
  const match = /^dungeon:m(\d{1,10})/.exec(String(key ?? ''));
  return !!match && (isSpawnWorldId(Number(match[1])) || lairCellOfId(Number(match[1])) != null);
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
 * builds no dungeon for. A lair is laid from `dayRoll` where a day's room names one. The port's blocks it may lay are
 * put on the door first.
 * @param {{ maps: any, blocks?: any, bytes?: (name: string) => Uint8Array }} files
 * @param {number} mapId
 * @param {?object} [dayRoll] the day's roll a page laid the dungeon from (src/world/dungeon/dungeonDayRoll.js)
 */
export function madeDungeonOf(files, mapId, dayRoll = null) {
  const bay = spawnBayPixel(mapId);
  const world = isSpawnWorldId(mapId) ? worldLanePixel(mapId) : null;
  const lair = lairCellOfId(mapId);
  const k = capitalOfCastleId(mapId);
  const location = bay ? baySpawnAt(files.maps, bay[0], bay[1]) : world ? worldSpawnAt(files.maps, world[0], world[1])
    : lair != null ? lairAt(files, lair, dayRoll) : k != null ? capitalCastleAt(files.maps, k) : mapId === UNDERCROFT_ID ? undercroftAt(files.maps)
      : isAbyssId(mapId) ? abyssAt(files.maps, mapId) : null;
  if (location && files.blocks) madeBlocks(files);
  return location;
}
