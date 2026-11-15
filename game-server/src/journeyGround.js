// The ground a journey walks, as the game server reads it from the files it holds, and the most a journey's clock runs
// on it (systems/timeScale.js travelRateOf, travelPace.js, townWalk.js): a road or a track of Basic Roads' network (the
// arrays the online lane forces on every page, vendor/roads-hazelnut) at a road's pace, a hamlet's or a village's own
// ground at a town's, anything else at the open ground's. A city's fields, a farm's and a temple's are walked at the
// ground's pace here, for the page's town grid decides where its streets end and the server builds none. Past the Bay,
// and on a thread without the arrays, the server holds no roads, and a journey runs at a road's pace.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { MAP_WIDTH, MAP_HEIGHT } from '../../src/formats/woodsFile.js';
import { LOCATION_TYPES, longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { pathsDataPoint } from '../../src/world/road/pathData.js';
import { playerOnPathAt } from '../../src/systems/travel/travelPaths.js';
import { ROAD_PACE_MAX, OPEN_PACE_MAX } from '../../src/systems/travel/travelPace.js';
import { TOWN_PACE_MAX } from '../../src/systems/travel/townWalk.js';
import { locationWorldRect } from '../../src/world/streamingWorld.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { mapPixelOfWire } from '../../src/net/wire.js';
import { STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';

/** Basic Roads' road and track arrays, as the page loads them (world/roadsProducer.js MOD_ROADS). */
const ARRAYS = Object.freeze({
  roads: new URL('../../vendor/roads-hazelnut/roadData.bytes', import.meta.url),
  tracks: new URL('../../vendor/roads-hazelnut/trackData.bytes', import.meta.url),
});
/** The places whose own ground is a town's streets to a journey. */
const TOWN_KINDS = Object.freeze([LOCATION_TYPES.TownHamlet, LOCATION_TYPES.TownVillage]);
/** How far inside a town's edge its pace begins here, in metres: the page's grid and the map's rect meet within it. */
export const TOWN_EDGE_M = 16;

/** @type {{ roads: Uint8Array, tracks: Uint8Array } | null | undefined} */
let net;
/** The road network, read once a thread; null where the arrays are not there or are not the map's size. */
export function roadNet() {
  if (net !== undefined) return net;
  try {
    const roads = new Uint8Array(readFileSync(fileURLToPath(ARRAYS.roads)));
    const tracks = new Uint8Array(readFileSync(fileURLToPath(ARRAYS.tracks)));
    const size = MAP_WIDTH * MAP_HEIGHT;
    net = roads.length === size && tracks.length === size ? { roads, tracks } : null;
  } catch {
    net = null;
  }
  if (!net) console.log('journeys: no road arrays, so a journey runs at a road\'s pace everywhere');
  return net;
}

/** Each Bay pixel's town rect, or null where none stands, read once a pixel a set of maps. */
const towns = new WeakMap();
function townRect(/** @type {any} */ maps, /** @type {number} */ px, /** @type {number} */ py) {
  let by = towns.get(maps);
  if (!by) {
    by = { rows: new Map(), rects: new Map() };
    // BAY-OWN: MAPS.BSA's own regions and rows, each at the Bay pixel its own longitude and latitude name
    for (let region = 0; region < maps.regionCount; region++) {
      (maps.getRegion(region)?.mapTable ?? []).forEach((/** @type {any} */ row, /** @type {number} */ i) => {
        const at = longitudeLatitudeToMapPixel(row.longitude, row.latitude);
        if (TOWN_KINDS.includes(row.locationType)) by.rows.set(`${at.x},${at.y}`, [region, i]);
      });
    }
    towns.set(maps, by);
  }
  const k = `${px},${py}`;
  if (!by.rects.has(k)) {
    const row = by.rows.get(k);
    const location = row ? maps.getLocation(row[0], row[1]) : null;
    by.rects.set(k, location?.exterior?.exteriorData ? locationWorldRect(location, px, py) : null);
  }
  return by.rects.get(k);
}

/**
 * The most a journey's clock runs at the point `p` ([x, z], the cell's frame, metres), on the ground `maps` (the
 * game's maps, levels.js fieldLevel) says and the road network holds. @param {any} maps @param {ArrayLike<number>} p
 */
export function groundPace(maps, p) {
  const x = p[0] * STEP_UNITS_PER_M;
  const z = p[1] * STEP_UNITS_PER_M;
  const [px, py] = mapPixelOfWire(x, z);
  if (!inBay(px, py)) return ROAD_PACE_MAX;
  const town = maps ? townRect(maps, px, py) : null;
  const edge = TOWN_EDGE_M * STEP_UNITS_PER_M;
  if (town && x > town.minX + edge && x < town.maxX - edge && z > town.minZ + edge && z < town.maxZ - edge) return TOWN_PACE_MAX;
  const roads = roadNet();
  if (!roads) return ROAD_PACE_MAX;
  return playerOnPathAt(pathsDataPoint(roads, px, py), x, z, px, py) !== 0 ? ROAD_PACE_MAX : OPEN_PACE_MAX;
}

/** Whether the point `p` ([x, z], metres) stands on a road or a track of the network the server holds. */
export function onRoadAt(/** @type {ArrayLike<number>} */ p) {
  const x = p[0] * STEP_UNITS_PER_M;
  const z = p[1] * STEP_UNITS_PER_M;
  const [px, py] = mapPixelOfWire(x, z);
  const roads = roadNet();
  if (!inBay(px, py) || !roads) return true;
  return playerOnPathAt(pathsDataPoint(roads, px, py), x, z, px, py) !== 0;
}
