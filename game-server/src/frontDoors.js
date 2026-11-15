// @ts-check
// A front door a seat says it picked in the street (seatDeeds.js `dr`), proved against the game's files: its mark is
// the page's lock key (scenes/worldModes.js `front:<town book>:<building key>`, cut by gsDeedLaw.js deedMarkOf), so it
// names a town of MAPS.BSA by its region and name, and a building by its block on the town's grid and its record in
// that block. The town must stand in the seat's street room, and its block must hold the record, in the town's own
// row or in the row a town pack lays it out in (interiors.js opens the packs as the page loads them). A door that
// names no such building earns nothing.
import { deedMarkOf } from '../../src/net/gsDeedLaw.js';
import { longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { blockBuildingCount, BUILDING_KEY_0 } from '../../src/systems/talk/talkTopics.js';
import { isMadePlaceId } from '../../src/world/placeIds.js';
import { WORLD_CELL } from '../../src/net/wire.js';
import { PACK_BLOCKS } from './packBlocks.js';
import { openTownPacks } from './interiors.js';
import { mergeNamedBuildings } from '../../src/systems/talk/talkTopics.js';
import { buildingLockValue } from '../../src/systems/buildingLocks.js';
import { isShop } from '../../src/systems/shopStock.js';

const MARK = /^(\d{1,3}):(.+):(\d{1,10})$/;
const CELL_KEY = /^world:(-?\d{1,6}),(-?\d{1,6})$/;
/** A town past the Bay's book carries its made map id after its name (discovery.js townBookId), its `#` cut to `_`. */
const PAST_BAY_NAME = /_(\d{1,10})$/;
/** An RMB block's building list holds at most this many records (blocksFile.js buildingDataList). */
const RMB_RECORDS = 32;
/** How far, in map pixels, a seat at a town's edge may stand from the town's own pixel. */
const EDGE_PIXELS = 1;

/** @type {WeakMap<object, any>} */
const filesOf = new WeakMap();
/** @type {WeakMap<object, Map<number, Map<string, number[]>>>} */
const namesOf = new WeakMap();

/** The game's files a street room's level reads its doors against (levels.js fieldLevel). @param {any} files */
export function noteStreetFiles(files) {
  if (files?.maps && files?.blocks) filesOf.set(files.maps, files);
}

/** A region's locations by their names as a door's mark spells them. @param {any} maps @param {number} region */
function namesIn(maps, region) {
  let regions = namesOf.get(maps);
  if (!regions) namesOf.set(maps, (regions = new Map()));
  let names = regions.get(region);
  if (names) return names;
  names = new Map();
  const names0 = maps.getRegion(region)?.mapNames ?? [];
  names0.forEach((/** @type {string} */ n, /** @type {number} */ i) => {
    const m = deedMarkOf(n);
    if (m) names.set(m, [...(names.get(m) ?? []), i]);
  });
  regions.set(region, names);
  return names;
}

/** How far, in map pixels, a pixel stands from a cell's square, or Infinity for a key that is no cell. */
function pixelsFromCell(/** @type {string} */ roomKey, /** @type {number} */ px, /** @type {number} */ py) {
  const c = CELL_KEY.exec(roomKey);
  if (!c) return Infinity;
  const x0 = Number(c[1]) * WORLD_CELL, y0 = Number(c[2]) * WORLD_CELL;
  const off = (/** @type {number} */ p, /** @type {number} */ lo) => Math.max(lo - p, 0, p - (lo + WORLD_CELL - 1));
  return Math.max(off(px, x0), off(py, y0));
}

/** Does a cell stand, wholly or in part, off the Bay's own map? @param {string} roomKey */
function offTheBay(roomKey) {
  const c = CELL_KEY.exec(roomKey);
  if (!c) return false;
  const x0 = Number(c[1]) * WORLD_CELL, y0 = Number(c[2]) * WORLD_CELL;
  // BAY-OWN: the Bay's own map is the ground MAPS.BSA holds; a cell's far corner past it is off it
  return !inBay(x0, y0) || !inBay(x0 + WORLD_CELL - 1, y0 + WORLD_CELL - 1);
}

/** Does a town's row hold a building at block (x, y), record `record`? */
function holds(/** @type {any} */ files, /** @type {any} */ location, /** @type {number} */ x, /** @type {number} */ y, /** @type {number} */ record) {
  const grid = location?.exterior?.exteriorData;
  if (!grid || x >= grid.width || y >= grid.height) return false;
  const name = files.blocks.checkName(files.maps.getRmbBlockName(location, x, y));
  // a block a town pack replaces stands the pack's buildings on a page that loads it, not the classic file's
  if (typeof name === 'string' && PACK_BLOCKS.has(name.toUpperCase())) return record < RMB_RECORDS;
  const count = blockBuildingCount(files.blocks.getBlockByName(name));
  return count !== null && record < count;
}

/** A town's row as the town packs lay it out, the packs opened first. @param {any} files @param {number} region @param {number} i */
function packRow(files, region, i) {
  openTownPacks(files);
  return files.maps.getLocation(region, i);
}

/**
 * Does a door's mark name a building the game's files hold in the town of the street room `level` stands for? A
 * level with no game files proves nothing.
 * @param {any} level @param {unknown} mark
 */
export function frontDoorHeld(level, mark) {
  const files = level?.maps ? filesOf.get(level.maps) : null;
  const m = files && typeof mark === 'string' ? MARK.exec(mark) : null;
  if (!m) return false;
  const roomKey = String(level.roomKey ?? '');
  const past = PAST_BAY_NAME.exec(m[2]);
  // BAY-OWN: a town past the Bay has no MAPS.BSA row or block on this server: its door is the page's word, once a door,
  // and only in a street off the Bay's own map
  if (past && isMadePlaceId(Number(past[1]))) return offTheBay(roomKey);
  const region = Number(m[1]);
  const raw = Number(m[3]);
  if (region >= files.maps.regionCount || (raw >= BUILDING_KEY_0 && raw !== BUILDING_KEY_0)) return false;
  const key = raw === BUILDING_KEY_0 ? 0 : raw;
  const x = (key >> 16) & 0xff, y = (key >> 8) & 0xff, record = key & 0xff;
  const table = files.maps.getRegion(region)?.mapTable ?? [];
  const towns = (namesIn(files.maps, region).get(m[2]) ?? []).filter((i) => {
    const at = table[i] && longitudeLatitudeToMapPixel(table[i].longitude, table[i].latitude);
    return at && pixelsFromCell(roomKey, at.x, at.y) <= EDGE_PIXELS;
  });
  // the packs' door tells each block it serves on the console, as a building room's build keeps quiet of it
  const said = [console.log, console.warn];
  console.log = console.warn = () => {};
  try {
    return towns.some((i) => holds(files, files.maps.readClassicLocation(region, i), x, y, record) || holds(files, packRow(files, region, i), x, y, record));
  } finally {
    [console.log, console.warn] = said;
  }
}

/** Whether two rows of a town lay the same blocks on the same grid. @param {any} files @param {any} a @param {any} b */
function sameGrid(files, a, b) {
  const ga = a?.exterior?.exteriorData, gb = b?.exterior?.exteriorData;
  if (!ga || !gb || ga.width !== gb.width || ga.height !== gb.height) return false;
  for (let y = 0; y < ga.height; y++) {
    for (let x = 0; x < ga.width; x++) if (files.maps.getRmbBlockName(a, x, y) !== files.maps.getRmbBlockName(b, x, y)) return false;
  }
  return true;
}

/**
 * The lock and the kind of the building a door's mark names (seatBash.js), read off MAPS.BSA as the page's town
 * directory reads it: the town's buildings drawn onto its blocks (talkTopics.js mergeNamedBuildings), the lock half the
 * drawn quality (buildingLocks.js buildingLockValue). Only a town whose every block is the classic file's, laid as its
 * row lays it, draws as the page does; for one a town pack lays, or a town past the Bay, this answers null.
 * @param {any} level @param {unknown} mark @returns {{ lock: number, shop: boolean } | null}
 */
export function frontDoorLock(level, mark) {
  const files = level?.maps ? filesOf.get(level.maps) : null;
  const m = files && typeof mark === 'string' ? MARK.exec(mark) : null;
  if (!m || PAST_BAY_NAME.test(m[2])) return null;
  const region = Number(m[1]);
  const raw = Number(m[3]);
  if (region >= files.maps.regionCount || (raw >= BUILDING_KEY_0 && raw !== BUILDING_KEY_0)) return null;
  const key = raw === BUILDING_KEY_0 ? 0 : raw;
  const x = (key >> 16) & 0xff, y = (key >> 8) & 0xff, record = key & 0xff;
  const table = files.maps.getRegion(region)?.mapTable ?? [];
  const named = namesIn(files.maps, region).get(m[2]) ?? [];
  const towns = named.filter((n) => {
    const px = table[n] && longitudeLatitudeToMapPixel(table[n].longitude, table[n].latitude);
    return px && pixelsFromCell(String(level.roomKey ?? ''), px.x, px.y) <= EDGE_PIXELS;
  });
  if (towns.length !== 1) return null;
  const said = [console.log, console.warn];
  console.log = console.warn = () => {};
  try {
    const location = files.maps.readClassicLocation(region, towns[0]);
    const grid = location?.exterior?.exteriorData;
    if (!grid || x >= grid.width || y >= grid.height || !sameGrid(files, location, packRow(files, region, towns[0]))) return null;
    const blocks = [];
    for (let by = 0; by < grid.height; by++) {
      for (let bx = 0; bx < grid.width; bx++) {
        const name = files.blocks.checkName(files.maps.getRmbBlockName(location, bx, by));
        const dfBlock = typeof name === 'string' && !PACK_BLOCKS.has(name.toUpperCase()) ? files.blocks.getBlockByName(name) : null;
        if (!dfBlock?.rmbBlock) return null;
        blocks.push({ dfBlock, x: bx, y: by });
      }
    }
    const at = blocks.find((b) => b.x === x && b.y === y);
    const list = at ? (mergeNamedBuildings(location.exterior.buildings ?? [], blocks, { locationIndex: location.locationIndex ?? 0 }).get(at) ?? []) : [];
    const b = at && record < (blockBuildingCount(at.dfBlock) ?? 0) ? list[record] : null;
    return b ? { lock: buildingLockValue(b.quality), shop: isShop(b.buildingType) } : null;
  } finally {
    [console.log, console.warn] = said;
  }
}
