// @ts-check
// How far a map pixel stands from the nearest city, in map pixels. In the Bay a city is a MAPS.BSA row of the type
// TownCity. Past the Bay it is a city of the port's own places (arenaPlaces.js), the capitals among them. The page and
// the game server hold both, from the same files, so a place measures the same on every machine.
import { LOCATION_TYPES, longitudeLatitudeToMapPixel } from '../formats/mapsFile.js';
import { arenaPixels } from './arenaPlaces.js';
import { inBay } from './tamriel/tamrielFrame.js';

/** @typedef {readonly [number, number]} Pixel */

/** The game's own maps, which name the Bay's cities, or null before they are read. @type {any} */
let gameMaps = null;
/** The Bay's cities, read from the maps at the first ask. @type {readonly Pixel[] | null} */
let bayCities = null;

/**
 * Hands over the game's maps once they are loaded. The cities are read only when a distance is first asked for.
 * @param {any} maps a loaded MapsFile, or null to forget it
 */
export function setCityMaps(maps) {
  gameMaps = maps;
  bayCities = null;
}

/** The Bay's cities as MAPS.BSA lists them, without a row a pack added. @returns {readonly Pixel[]} */
function citiesOfTheBay() {
  if (bayCities) return bayCities;
  const cities = /** @type {Pixel[]} */ ([]);
  // BAY-OWN: MAPS.BSA's rows are the Bay's own data
  for (let region = 0; region < (gameMaps?.regionCount ?? 0); region++) {
    const rows = gameMaps.getRegion(region)?.mapTable ?? [];
    for (const row of rows.slice(0, gameMaps.baseLocationCount(region))) {
      if (row.locationType !== LOCATION_TYPES.TownCity) continue;
      const pixel = longitudeLatitudeToMapPixel(row.longitude, row.latitude);
      cities.push([pixel.x, pixel.y]);
    }
  }
  if (gameMaps) bayCities = cities;
  return cities;
}

/** The cities past the Bay, as the places stand on the continent now; none before it is loaded. @returns {Pixel[]} */
const citiesPastTheBay = () =>
  (arenaPixels()?.stood ?? [])
    .filter((/** @type {any} */ place) => place.kind === 'city-state')
    .map((/** @type {any} */ city) => /** @type {Pixel} */ ([city.bx, city.by]));

/**
 * The distance from map pixel (x, y) to the nearest city, in pixels; null while its ground's cities are not loaded. A
 * Bay pixel is measured to the Bay's cities alone, so its answer never waits for the continent.
 * @param {number} x @param {number} y
 * @returns {number | null}
 */
export function cityDistanceAt(x, y) {
  const own = inBay(x, y) ? citiesOfTheBay() : citiesPastTheBay();
  if (!own.length) return null;
  const cities = inBay(x, y) ? own : [...own, ...citiesOfTheBay()];
  const nearest = cities.reduce((least, [cityX, cityY]) => Math.min(least, Math.hypot(cityX - x, cityY - y)), Infinity);
  return nearest;
}
