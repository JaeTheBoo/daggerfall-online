// The settlements the Events tab can place an event at. The Bay's towns are read from the game's own MAPS.BSA in this
// browser, each with the region and location index a town's event needs. MapsFile reads the same records but brings the
// block and world-data readers with it, so this reads only the names and the table, and test/staff/staffevents.test.js
// holds it to the game's own place list (net/staffPlaces.js) on the player's files. Past the Bay a town's index is the
// game's alone, so the authored cities stand there only as bare spots.
import { BsaFile, DIRECTORY_TYPES } from '../../src/formats/bsaFile.js';
import { REGION_NAMES, PROVINCE_REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';
import { CITIES, provinceByKey } from '../../src/world/tamriel/tamrielGeography.js';
import { browserFiles } from './bayLand.js';
import { bayRect, pictureToWorld } from './worldFrame.js';
import { isLocalHost } from './session.js';

/** The game's file of places. */
export const MAPS_FILE = 'MAPS.BSA';
/** MAPS.BSA's town kinds (MapsFile LOCATION_TYPES TownCity, TownHamlet, TownVillage), by their number. */
export const TOWN_KINDS = Object.freeze({ 0: 'city', 1: 'hamlet', 2: 'village' });
/** A place name's slot in MAPNAMES, and a row's length in MAPTABLE, bytes. */
const NAME_SLOT = 32;
const TABLE_ROW = 17;

/** A name from its 32-byte slot: to its end or its first zero. @param {Uint8Array} bytes @param {number} at */
function slotName(bytes, at) {
  let name = '';
  for (let index = at; index < Math.min(bytes.length, at + NAME_SLOT) && bytes[index] !== 0; index++) name += String.fromCharCode(bytes[index]);
  return name;
}

/**
 * Every town in MAPS.BSA, region by region in the file's order: `{ name, region, regionName, loc, mapId, px, py, kind }`,
 * `loc` its location index in its region, `mapId` its map id, `px`/`py` its map pixel. An empty array for bytes that are
 * no MAPS.BSA.
 * @param {Uint8Array|null|undefined} mapsBytes
 */
export function bayTownsOf(mapsBytes) {
  if (!mapsBytes?.length) return [];
  let archive;
  try {
    archive = new BsaFile(mapsBytes);
  } catch {
    return [];
  }
  if (archive.directoryType !== DIRECTORY_TYPES.NameRecord) return [];
  const towns = [];
  const regionCount = Math.trunc(archive.count / 4);
  for (let region = 0; region < regionCount; region++) {
    // four records a region, as MapsFile loads them: a region missing any one of them has no places
    const records = [0, 1, 2, 3].map((offset) => archive.getRecordView(region * 4 + offset));
    if (records.some((record) => !record?.length)) continue;
    const [, , table, names] = records;
    const tableView = new DataView(table.buffer, table.byteOffset, table.byteLength);
    const count = new DataView(names.buffer, names.byteOffset, names.byteLength).getUint32(0, true);
    for (let location = 0; location < count; location++) {
      const rowAt = location * TABLE_ROW;
      if (rowAt + TABLE_ROW > table.byteLength) break;
      const bitfield = tableView.getUint32(rowAt + 4, true);
      const kind = TOWN_KINDS[/** @type {0|1|2} */ ((bitfield << 2) >>> 27)];
      const name = slotName(names, 4 + location * NAME_SLOT);
      if (!kind || !name) continue;
      const longitude = (bitfield & 0x1ffffff) >>> 8;
      const latitude = (tableView.getInt32(rowAt + 8, true) & 0xffffff) >>> 8;
      const py = 499 - Math.trunc(latitude / 128); // BAY-OWN: MAPS.BSA's own latitude, on the Bay's own map
      // the map id keys the town's notice board, as the game's own place rows key it (bayPlaces.js)
      const mapId = tableView.getInt32(rowAt, true) >>> 0;
      towns.push({ name, region, regionName: REGION_NAMES[region] ?? '', loc: location, mapId, px: Math.trunc(longitude / 128), py, kind });
    }
  }
  return towns;
}

/** A province's region past the Bay by its name on the map: the Imperial Province is the region Cyrodiil. */
function provinceRegion(provinceName) {
  const index = PROVINCE_REGION_NAMES.indexOf(provinceName === 'Imperial Province' ? 'Cyrodiil' : provinceName);
  return index < 0 ? 0 : BAY_REGION_COUNT + index;
}

/**
 * The authored cities past the Bay, each at its world pixel: `{ name, region, regionName, loc: -1, px, py, kind: 'city',
 * past: true }`. Their pixels are the map's sketch of where they stand, so an event there is a bare spot's.
 */
export function pastBayCities() {
  const bay = bayRect();
  return CITIES.filter((city) => city.at[0] < bay.x0 || city.at[0] > bay.x1 || city.at[1] < bay.y0 || city.at[1] > bay.y1)
    .map((city) => {
      const [px, py] = pictureToWorld(city.at[0], city.at[1]);
      const provinceName = provinceByKey(city.province)?.name ?? '';
      const region = provinceRegion(provinceName);
      return { name: city.name, region, regionName: REGION_NAMES[region] ?? provinceName, loc: -1, px, py, kind: 'city', past: true };
    });
}

/**
 * The Bay's towns from this browser's copy of the game or the files chosen for this site, and from the page's own
 * server on a developer's machine; an empty list where none has MAPS.BSA.
 */
export async function loadBayTowns({ idb = globalThis.indexedDB, fetch = globalThis.fetch, location = globalThis.location } = {}) {
  const files = await browserFiles(idb, [MAPS_FILE]);
  let bytes = files.get(MAPS_FILE) ?? null;
  if (!bytes && isLocalHost(location?.hostname)) {
    try {
      const response = await fetch(`/arena2/${MAPS_FILE}`);
      if (response.ok) bytes = new Uint8Array(await response.arrayBuffer());
    } catch {
      bytes = null;
    }
  }
  return bayTownsOf(bytes);
}
