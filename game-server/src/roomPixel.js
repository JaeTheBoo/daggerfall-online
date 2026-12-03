// @ts-check
// Where a room stands on the world's map, for the staff's measure (src/net/metricsLaw.js): a cell is its own middle,
// a place the port made says its pixel in its map id, and a Bay place's is on the location its level was built from.
// A thread keeps each room's pixel once it is known, so the game's files are read for none of it.
import { longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { countryPixelOfId } from '../../src/world/tamrielCountry.js';
import { lairPixelOfId } from '../../src/world/tamrielDungeons.js';
import { worldLanePixel } from '../../src/world/worldWide/worldLanes.js';
import { etherPlacePixelOfId } from '../../src/world/etherPlaces.js';
import { WORLD_CELL, worldPixelOk } from '../../src/net/wire.js';
import { madePlacePixel } from './madeBuildings.js';

const CELL_KEY = /^world:(-?\d{1,3}),(-?\d{1,3})$/;
const PLACE_KEY = /^(?:dungeon|interior|town):m(\d{1,10})/;
/** The most rooms a thread remembers the pixel of; past it the memory starts again. */
export const ROOM_PIXELS_MAX = 4096;

/** A pixel as the measure carries it, or null for one off the world's map. @param {number} x @param {number} y */
const pixelOk = (x, y) => (worldPixelOk(x) && worldPixelOk(y) ? /** @type {[number, number]} */ ([x, y]) : null);

/** The pixel a made place's map id names, or null for an id that names none. @param {number} id */
function madePixel(id) {
  try {
    const lane = worldLanePixel(id);
    const p = countryPixelOfId(id) ?? lairPixelOfId(id) ?? (lane && { x: lane[0], y: lane[1] }) ?? etherPlacePixelOfId(id) ?? madePlacePixel(id);
    return p ? pixelOk(p.x, p.y) : null;
  } catch {
    // a made place whose land this thread has not stood yet names no pixel
    return null;
  }
}

/**
 * The world-map pixel of room `key`, with the level it was built as when there is one, or null where none is known.
 * @param {string} key @param {any} [level] @returns {[number, number] | null}
 */
export function roomPixelOf(key, level = null) {
  const cell = CELL_KEY.exec(key);
  if (cell) return pixelOk(Number(cell[1]) * WORLD_CELL + WORLD_CELL / 2, Number(cell[2]) * WORLD_CELL + WORLD_CELL / 2);
  const place = PLACE_KEY.exec(key);
  if (!place) return null;
  const made = madePixel(Number(place[1]) >>> 0);
  if (made) return made;
  // BAY-OWN: a Bay place's longitude and latitude are MAPS.BSA's own, read off the location its level was built from
  const row = level?.location?.mapTableData;
  if (!Number.isFinite(row?.longitude) || !Number.isFinite(row?.latitude)) return null;
  const p = longitudeLatitudeToMapPixel(row.longitude, row.latitude);
  return pixelOk(p.x, p.y);
}

/**
 * A thread's memory of its rooms' pixels: `of(key, level)` answers one, kept once it is known or once its level stood.
 * @param {(key: string, level: any) => [number, number] | null} [read]
 */
export function createRoomPixels(read = roomPixelOf) {
  /** @type {Map<string, [number, number] | null>} */
  const known = new Map();
  return {
    of(/** @type {string} */ key, /** @type {any} */ level = null) {
      const had = known.get(key);
      if (had !== undefined) return had;
      const p = read(key, level);
      if (p || level) {
        if (known.size >= ROOM_PIXELS_MAX) known.clear();
        known.set(key, p);
      }
      return p;
    },
  };
}
