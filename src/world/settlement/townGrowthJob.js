// @ts-check
// a built pixel's town as the terrain worker's growth job - its
// theatre's style and its region beside it, the main thread's half of townGrowth.js (which the worker reaches alone).
import { townGrowthJob } from './townGrowth.js';
import { theatreAt, THEATRE_KEYS } from '../worldWide/worldGrid.js';
import { regionOfTheatre } from '../../formats/mapsTables.js';
import { CLIMATE_BASE_TYPES } from '../../formats/mapsFile.js';
import { inBay, BAY_W, BAY_H } from '../tamriel/tamrielFrame.js';
import { keptArenaRoadsHost, JOIN_DEPTH } from '../arenaRoads.js';

/** The growth job of a pixel's location, or null. @param {any} location @param {number} px @param {number} py */
export function growthJobAt(location, px, py) {
  if (!location) return null;
  const theatre = theatreAt(px, py);
  const style = bayDesert(location, px, py) ? 'Hammerfell' : THEATRE_KEYS[theatre] ?? 'IliacBay';
  const regionIndex = inBay(px, py) ? location.regionIndex ?? -1 : regionOfTheatre(theatre);
  return townGrowthJob(location, style, regionIndex);
}

/** Whether a Bay town stands in a desert: its outskirts then build as the Alik'r's do, sandstone and flat roofs, never
 *  the Bay's thatch and timber. BAY-OWN: the climate is its MAPS row's, read from the Bay's own climate map.
 *  @param {any} location @param {number} px @param {number} py */
const bayDesert = (location, px, py) => inBay(px, py) && location.climate?.climateType === CLIMATE_BASE_TYPES.Desert;

/**
 * Whether a pixel's roads are known whole, so a town there grows on the roads every client paints. Inside the Bay's
 * edge band, the Bay's network alone (the kernel waits for it). By the edge, a crossing's join too: the roads past the
 * Bay begun. Past it, every region that may lay a road on the pixel or a corner of it landed. No roads host stands
 * where there is no land past the Bay. @param {number} px @param {number} py
 */
export function growthRoadsKnown(px, py, roads = keptArenaRoadsHost()) {
  const edge = JOIN_DEPTH + 1;
  // BAY-OWN: inside the Bay's map short of its edge band, its own network is every road a pixel can have
  if (!roads || (px >= edge && py >= edge && px < BAY_W - edge && py < BAY_H - edge)) return true;
  return roads.build() > 0 && roads.landedIn(px - 1, py - 1, px + 2, py + 2);
}
/** The pixels built while their town's growth waited for its roads ("x,y"). */
const _waits = new Set();
/** A pixel's growth job once its roads are known, else null: a plan laid before would be another plan under the same
 *  keys. A pixel that waited is built again when they land (growthReadyAt). @param {any} location @param {number} px @param {number} py */
export function growthJobKnown(location, px, py) {
  const job = growthJobAt(location, px, py), key = `${px},${py}`;
  if (!job || growthRoadsKnown(px, py)) { _waits.delete(key); return job; }
  _waits.add(key);
  return null;
}
/** Whether pixel (px, py) was built while its town's growth waited, and its roads are known now: once. */
export function growthReadyAt(px, py) {
  const key = `${px},${py}`;
  if (!_waits.has(key) || !growthRoadsKnown(px, py)) return false;
  _waits.delete(key);
  return true;
}

/** the homes' town of a pixel with no location - its settlement's place, or 0. @param {any} settlement */
export const settlementHomeTown = (settlement) => (settlement && !settlement.growth ? settlement.mapId >>> 0 : 0);

/** A settlement pixel's homes' region - its province's past the Bay; 0 where none stands. @param {any} settlement
 *  @param {number} px @param {number} py */
export const settlementHomeRegion = (settlement, px, py) => (settlement ? regionOfTheatre(theatreAt(px, py)) : 0);
