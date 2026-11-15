// @ts-check
// The region a kill in a room was earned in, as its page names the region its Renown report rides
// (src/net/renownTracker.js `region`): a war guild's pledged seat there counts that Renown
// (server-account/src/seatInfluence.js creditRenown). A place's row carries its region, a room keyed by its region
// says it, and an outdoor cell reads MAPS.BSA at its middle, as the judge reads it (judgePlaces.js placeOf).
import { WORLD_CELL, worldPixelOk } from '../../src/net/wire.js';
import { seatRegionOk } from '../../src/net/townSeatLaw.js';

const CELL_KEY = /^world:(-?\d{1,3}),(-?\d{1,3})$/;
const NAMED_KEY = /^(?:town|interior|dungeon):(\d{1,2})\.[a-z0-9-]{1,64}/;
/** @type {WeakMap<object, number|null>} each level's region, read once */
const known = new WeakMap();

/** A level's region (0 to the last a seat stands in), or null where none is known. @param {any} level */
export function regionOfLevel(level) {
  if (!level || typeof level !== 'object') return null;
  if (known.has(level)) return /** @type {number|null} */ (known.get(level));
  const r = readRegion(level);
  known.set(level, seatRegionOk(r) ? r : null);
  return /** @type {number|null} */ (known.get(level));
}

/** @param {any} level */
function readRegion(level) {
  const key = String(level.roomKey ?? '');
  const cell = CELL_KEY.exec(key);
  if (cell) {
    const x = Number(cell[1]) * WORLD_CELL + WORLD_CELL / 2;
    const y = Number(cell[2]) * WORLD_CELL + WORLD_CELL / 2;
    return worldPixelOk(x) && worldPixelOk(y) && level.maps?.getRegionIndexAt ? level.maps.getRegionIndexAt(x, y) : null;
  }
  const named = NAMED_KEY.exec(key);
  if (named) return Number(named[1]);
  return level.location && !level.location.field ? level.location.regionIndex : null;
}
