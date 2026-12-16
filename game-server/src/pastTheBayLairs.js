// @ts-check
// The lairs past the Bay as their pages stand them (scenes/tamrielPlacesHost.js lairLocationAt): the page's own place
// host, handed what the world host hands it at boot (scenes/world.js). The game's rows as MAPS.BSA holds them give the
// lairs' templates, their count on each of the Bay's climates and every dungeon type's blocks. The maps are composed as
// the page's: the Bay's coasts dilated, the continent and the Eltheric Ocean round them. The heights are the page's:
// each location's neighbourhood smoothed, the continent's ground and the ocean's round them. A lair's pick reads the
// Bay's land through both, so the server's lair is the page's cell for cell. It needs the continent (serverTamriel.js).
import { MapsFile } from '../../src/formats/mapsFile.js';
import { WoodsFile } from '../../src/formats/woodsFile.js';
import { buildMapDict } from '../../src/systems/map/mapDirectory.js';
import { smoothLocationNeighbourhood } from '../../src/world/terrain/terrainHelper.js';
import { groundWoods } from '../../src/world/tamriel/tamrielGround.js';
import { etherWoods } from '../../src/world/ethericSea.js';
import { countryTemplates, countryCounts } from '../../src/world/tamrielCountry.js';
import { lairTemplates, lairPools, lairSite } from '../../src/world/tamrielDungeons.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { createTamrielPlaces } from '../../src/scenes/tamrielPlacesHost.js';
import { composeMaps } from './judgePlaces.js';
import { tamrielInstalled } from './serverTamriel.js';

/** @type {WeakMap<object, any>} per files: the place host, made once */
const placesOf = new WeakMap();

/**
 * The game's own rows as the world host keeps them (scenes/world.js `_hubRows`): every MAPS.BSA location with an
 * exterior, in region and row order. @param {any} maps
 */
export function hubRowsOf(maps) {
  const rows = [];
  // BAY-OWN: MAPS.BSA's rows are the Bay's own data
  for (let r = 0; r < maps.regionCount; r++) {
    const region = maps.getRegion(r);
    if (!region) continue;
    for (let l = 0; l < region.locationCount; l++) {
      const loc = maps.getLocation(r, l);
      if (loc?.exterior?.exteriorData) rows.push(loc);
    }
  }
  return rows;
}

/**
 * The page's maps and heights from the game's files, composed as its world host composes them at boot.
 * @param {{ bytes: (name: string) => Uint8Array }} files
 */
export function pageGround(files) {
  const maps = new MapsFile();
  maps.load(files.bytes('MAPS.BSA'), files.bytes('CLIMATE.PAK'), files.bytes('POLITIC.PAK'));
  const woods = new WoodsFile();
  woods.load(files.bytes('WOODS.WLD'));
  const mapDict = buildMapDict(maps);
  composeMaps(maps);
  smoothLocationNeighbourhood(mapDict, woods);
  return { maps, woods: etherWoods(groundWoods(woods)) };
}

/**
 * The place host the lairs are read from, made once for the files, or null while the continent is not installed.
 * @param {{ bytes?: (name: string) => Uint8Array, blocks?: any }} files
 */
function lairPlaces(files) {
  if (!tamrielInstalled() || !files.bytes) return null;
  let had = placesOf.get(files);
  if (!had) {
    const { maps, woods } = pageGround(/** @type {{ bytes: (name: string) => Uint8Array }} */ (files));
    const rows = hubRowsOf(maps);
    const climateAt = (/** @type {number} */ x, /** @type {number} */ y) => maps.getClimateIndex(x, y);
    const _countryTemplates = countryTemplates(rows, isMainStoryDungeon);
    const _lairTemplates = lairTemplates(rows, isMainStoryDungeon);
    let gen = 0;
    had = createTamrielPlaces({
      _arenaTemplates: null, _capitalBase: null, _capitalNames: null, _countryTemplates, _countryCounts: countryCounts(_countryTemplates, climateAt),
      _lairTemplates, _lairCounts: countryCounts(_lairTemplates, climateAt), _lairPools: lairPools(_lairTemplates),
      arenaJoinLand: null, arenaRoadsLanded: null, arenaStands: false, blocks: files.blocks, locationIndex: new Map(), maps, tamrielLand: null,
      terrainGen: null, townSeats: null, woodsBytes: null, worldPlaces: null, zoneHalls: null, woods,
      get _locIndexGen() { return gen; }, set _locIndexGen(v) { gen = v; },
    });
    placesOf.set(files, had);
  }
  return had;
}

/** The lairs' place host built ahead of any room, as a thread starts (levels.js warm). @param {any} files */
export const warmLairs = (files) => void lairPlaces(files);

/**
 * The lair of cell `c` past the Bay as its page stands it, or null: no continent, or no lair its page stands there.
 * With `dayRoll` (`{ day, roll }`, src/world/dungeon/dungeonDayRoll.js) it is laid from that day's roll, as the page
 * that names the day's room laid it.
 * @param {{ bytes?: (name: string) => Uint8Array, blocks?: any }} files @param {number} c @param {?object} [dayRoll]
 */
export function lairAt(files, c, dayRoll = null) {
  const places = lairPlaces(files);
  if (!places) return null;
  const { px, py } = lairSite(c);
  return dayRoll ? places.lairLocationOn(px, py, dayRoll) : places.lairLocationAt(px, py);
}
