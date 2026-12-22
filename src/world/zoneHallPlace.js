// @ts-check
// A Cyrodiil hall as each of its builders lays it: the page's world host when a player walks to one, and the game
// server when a player stands in its room. Both must clone the same template under the same id and dress it as the
// same place, or the server would stand its foes on markers the page never laid.
import { pickTemplate, spawnTemplates, synthesizeDungeonLocation } from './spawnedDungeons.js';
import { wildHallTemplateOk } from '../systems/wild/wildDungeons.js';
import { tamrielClimateAt } from './tamriel/tamrielGround.js';
import { inBay } from './tamriel/tamrielFrame.js';
import { theatreAt } from './worldWide/worldGrid.js';
import { REGION_NAMES, regionOfTheatre } from '../formats/mapsTables.js';
import { getWorldClimateSettings } from '../formats/mapsFile.js';
import { WDUN_SALT, spawnedHallMapId } from '../net/wire.js';

/** A province's politic index is its region over this, as every place past the Bay names its own. */
const PROVINCE_POLITIC_BASE = 128;

/**
 * The templates a hall may clone: a spawn's templates, never a graveyard's.
 * @param {Iterable<any>} locations the world's location index, in the order its boot fills it
 * @param {(mapId?: number) => boolean} isMainStory whether a map id is a main story dungeon's
 * @returns {any[]}
 */
export const zoneHallTemplates = (locations, isMainStory) => spawnTemplates(locations, isMainStory).filter(wildHallTemplateOk);

/**
 * The climate index of world map pixel (px, py): the Bay's own maps on the Bay, the continent's past it.
 * @param {any} maps the game's maps @param {number} px @param {number} py
 * @returns {number}
 */
export const zoneHallClimateIndex = (maps, px, py) => (inBay(px, py) ? maps.getClimateIndex(px, py) : tamrielClimateAt(px, py));

/**
 * Where a hall on world map pixel (px, py) stands, as its clone is dressed: its region, the region's name, its
 * politic and its climate. Past the Bay the region is its province's.
 * @param {any} maps the game's maps @param {number} px @param {number} py
 * @returns {{ regionIndex: number, regionName: string, politic: number, climate: any }}
 */
export function zoneHallWhere(maps, px, py) {
  const onTheBay = inBay(px, py);
  const regionIndex = onTheBay ? maps.getRegionIndexAt(px, py) : regionOfTheatre(theatreAt(px, py));
  const politic = onTheBay ? maps.getPoliticIndex(px, py) : PROVINCE_POLITIC_BASE + regionIndex;
  return { regionIndex, regionName: REGION_NAMES[regionIndex], politic, climate: getWorldClimateSettings(zoneHallClimateIndex(maps, px, py)) };
}

/**
 * The hall on world map pixel (px, py) in tier `ring`: the template its pixel picks, cloned elite on the halls' own
 * lane of map ids (net/wire.js spawnedHallMapId), dressed as where it stands, its tier on it as `wildHall`.
 * @param {any[]} templates zoneHallTemplates' list @param {any} maps the game's maps
 * @param {number} px @param {number} py @param {number} ring the tier, 1 the outer to 4 the heart
 * @returns {any | null} the location, or null with no template
 */
export function zoneHallLocation(templates, maps, px, py, ring) {
  const template = pickTemplate(templates, WDUN_SALT, px, py);
  if (!template) return null;
  const location = synthesizeDungeonLocation(template, { salt: WDUN_SALT, px, py, elite: true, mapId: spawnedHallMapId(px, py), where: zoneHallWhere(maps, px, py) });
  location.wildHall = { ring, key: `${px},${py}` };
  return location;
}
