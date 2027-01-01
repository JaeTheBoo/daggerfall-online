// The lairs past the Bay as a page stands them, for the tests that hold the game server's to them.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { countryTemplates, countryCounts } from '../../src/world/tamrielCountry.js';
import { lairTemplates, lairPools } from '../../src/world/tamrielDungeons.js';
import { MapsFile } from '../../src/formats/mapsFile.js';
import { WoodsFile } from '../../src/formats/woodsFile.js';
import { buildMapDict } from '../../src/systems/map/mapDirectory.js';
import { dilateCoastalClimate, smoothLocationNeighbourhood } from '../../src/world/terrain/terrainHelper.js';
import { groundWoods, groundMaps } from '../../src/world/tamriel/tamrielGround.js';
import { etherWoods, etherClimateIndex, etherPoliticIndex } from '../../src/world/ethericSea.js';
import { ETHER_REGION } from '../../src/world/etherPlaces.js';
import { filedClimate } from '../../src/world/land/landLayer.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { createTamrielPlaces } from '../../src/scenes/tamrielPlacesHost.js';

/**
 * The page's place host as its world host makes it at boot (scenes/world.js), step for step: the maps and WOODS.WLD
 * read, the map dictionary, the coasts dilated, each location's neighbourhood smoothed, the continent's ground and
 * the Eltheric Ocean's round both, the game's own rows as MAPS.BSA holds them, and the lairs' templates, count and
 * pools off them under the countryside's.
 * @param {any} files the server's game files (game-server/src/levels.js loadGameFiles) @param {string} arena2 their folder
 */
export function pageLairHost(files, arena2) {
  const bytes = (name) => new Uint8Array(readFileSync(join(arena2, name)));
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  let woods = new WoodsFile();
  woods.load(bytes('WOODS.WLD'));
  const mapDict = buildMapDict(maps);
  dilateCoastalClimate(maps, 2);
  smoothLocationNeighbourhood(mapDict, woods);
  woods = groundWoods(woods);
  groundMaps(maps);
  woods = etherWoods(woods);
  maps.getClimateIndex = etherClimateIndex(maps.getClimateIndex.bind(maps));
  maps.getPoliticIndex = etherPoliticIndex(maps.getPoliticIndex.bind(maps), ETHER_REGION);
  const hub = [];
  for (let r = 0; r < maps.regionCount; r++) {
    const region = maps.getRegion(r);
    if (!region) continue;
    for (let l = 0; l < region.locationCount; l++) {
      const loc = maps.getLocation(r, l);
      if (loc?.exterior?.exteriorData && l < maps.baseLocationCount(r)) hub.push(loc);
    }
  }
  const rows = hub.map((row) => (maps.locationReplaced(row.regionIndex, row.locationIndex) ? maps.readClassicLocation(row.regionIndex, row.locationIndex) : row)).filter(Boolean);
  const climate = (x, y) => filedClimate(x, y, maps.getClimateIndex(x, y));
  const _countryTemplates = countryTemplates(rows, isMainStoryDungeon);
  const _lairTemplates = lairTemplates(rows, isMainStoryDungeon);
  let gen = 0;
  const places = createTamrielPlaces({
    _arenaTemplates: null, _capitalBase: null, _capitalNames: null, _countryTemplates, _countryCounts: countryCounts(_countryTemplates, climate),
    _lairTemplates, _lairCounts: countryCounts(_lairTemplates, climate), _lairPools: lairPools(_lairTemplates),
    arenaJoinLand: null, arenaRoadsLanded: null, blocks: files.blocks, locationIndex: new Map(), maps, tamrielLand: null, terrainGen: null, woodsBytes: null,
    get _locIndexGen() { return gen; }, set _locIndexGen(v) { gen = v; }, get woods() { return woods; },
  });
  return { maps, woods, places };
}
