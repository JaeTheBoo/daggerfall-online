// @ts-check
// The type of a building in a town the port made past the Bay, as its page's place host stands the town
// (scenes/tamrielPlacesHost.js): an Arena place's clone, a country place's or a capital's slice, off the game's own rows
// as MAPS.BSA holds them, on the page's composed maps and heights and the continent its thread installed
// (serverTamriel.js). The building's block is the town's at its key's grid cell, read with the town packs its key's
// layout tag names and no other, and its type that block's record's, as a Bay building's is (placeUses.js). The
// Imperial City's own cells hold the fabric's buildings, read from its plan (imperialFabricBuildings.js).
import { createTamrielPlaces } from '../../src/scenes/tamrielPlacesHost.js';
import { countryTemplates, countryCounts, countryPixelOfId, isCountryPlaceId } from '../../src/world/tamrielCountry.js';
import { arenaTemplates, arenaPlaceId, isArenaPlaceId } from '../../src/world/arenaLocations.js';
import { arenaPixels } from '../../src/world/arenaPlaces.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { hubRowsOf, pageGround } from './pastTheBayLairs.js';
import { tamrielInstalled } from './serverTamriel.js';
import { capitalBase, cityBlockNames, capitalOnPixel, capitalSpanPixels, capitalSliceOrdinal, CAPITALS, isCapitalPlaceId } from '../../src/world/tamrielCapitals.js';
import { imperialBlockOf } from '../../src/world/imperialBlocks.js';
import { fabricCellBuildings } from '../../src/world/imperialFabricBuildings.js';
import { LAYOUT_ROOM_MODS } from '../../src/world/interior/interiorShared.js';
import { setLayoutPinOracle } from '../../src/formats/worldData/worldDataReplacement.js';
import { openTownPacks } from './interiors.js';

const INTERIOR_KEY = /^interior:m(\d{1,10})\.(\d{1,12})(?:\.|$)/;
/** The layout tag above a building key's 24 bits (interiors.js TAG_UNIT). */
const TAG_UNIT = 0x1000000;

/** @type {WeakMap<object, Map<number, any>>} per files, by layout tag: the place host, made once */
const placesOf = new WeakMap();

/** The game's rows as MAPS.BSA holds them, as the page's templates are read (world.js classicRow): a pack's row is read
 *  past the world-data door. @param {any} maps */
const classicRows = (maps) =>
  hubRowsOf(maps).map((row) => (maps.locationReplaced?.(row.regionIndex, row.locationIndex) ? maps.readClassicLocation(row.regionIndex, row.locationIndex) : row)).filter(Boolean);

/**
 * The place host the made towns are read from, for the layout tag `tag`, or null while the continent is not installed.
 * Each tag has its own: a capital's grid reads its blocks as the packs serving it lay them (tamrielCapitals.js dryKinds).
 * @param {any} files @param {number} [tag]
 */
function townPlaces(files, tag = 0) {
  if (!tamrielInstalled() || !files?.bytes || !files.blocks) return null;
  let tags = placesOf.get(files);
  if (!tags) placesOf.set(files, (tags = new Map()));
  let had = tags.get(tag);
  if (!had) {
    const { maps, woods } = pageGround(files);
    const rows = classicRows(maps);
    const _countryTemplates = countryTemplates(rows, isMainStoryDungeon);
    const _capitalBase = capitalBase(rows, isMainStoryDungeon);
    let gen = 0;
    const places = createTamrielPlaces({
      _arenaTemplates: arenaTemplates(rows, isMainStoryDungeon), _capitalBase, _capitalNames: _capitalBase ? cityBlockNames(rows) : null, _countryTemplates,
      _countryCounts: countryCounts(_countryTemplates, (/** @type {number} */ x, /** @type {number} */ y) => maps.getClimateIndex(x, y)),
      _lairTemplates: null, _lairCounts: null, _lairPools: null, arenaJoinLand: null, arenaRoadsLanded: null, arenaStands: true,
      blocks: files.blocks, locationIndex: new Map(), maps, tamrielLand: null, terrainGen: null, townSeats: null, woodsBytes: null,
      worldPlaces: null, zoneHalls: null, woods,
      get _locIndexGen() { return gen; }, set _locIndexGen(v) { gen = v; },
    });
    tags.set(tag, (had = { places, maps }));
  }
  return had;
}

/**
 * The made towns' tables built ahead of any room: the place host of the plain layout, which reads every row of the
 * game's map, and the Arena's stood places. A thread does this as it starts (levels.js warm), so the first building
 * of a town past the Bay is not worked out inside a tick. Nothing while the continent is not installed.
 * @param {any} files
 */
export function warmMadeTowns(files) {
  underPacks([], () => void townPlaces(files, 0));
  if (tamrielInstalled()) void arenaPixels();
}

/** The pixel of the capital slice map id `id` names (tamrielCapitals.js capitalPlaceId), or null. @param {number} id */
function capitalPixelOf(id) {
  const low = id & 0x7ffff, k = low % 16, so = Math.floor(low / 16);
  const cap = CAPITALS[k];
  if (!cap) return null;
  return capitalSpanPixels(k).find(({ x, y }) => { const c = capitalOnPixel(x, y); return c?.k === k && capitalSliceOrdinal(cap, c.s) === so; }) ?? null;
}

/** The made town map id `id` names, as its page stands it, or null. @param {any} at @param {number} id */
function townOf(at, id) {
  if (isCapitalPlaceId(id)) {
    const p = capitalPixelOf(id);
    return p ? at.places.capitalLocationAt(p.x, p.y) : null;
  }
  if (isCountryPlaceId(id)) {
    const p = countryPixelOfId(id);
    return p ? at.places.countryLocationAt(p.x, p.y) : null;
  }
  if (isArenaPlaceId(id)) {
    const p = (arenaPixels()?.stood ?? []).find((/** @type {any} */ s) => arenaPlaceId(s) === id);
    return p ? at.places.arenaLocationAt(p.bx, p.by) : null;
  }
  return null;
}

/** The pixel a capital's or an Arena place's map id names, as its page stands it, or null. @param {number} id */
export function madePlacePixel(id) {
  if (isCapitalPlaceId(id)) return capitalPixelOf(id);
  const p = isArenaPlaceId(id) ? (arenaPixels()?.stood ?? []).find((/** @type {any} */ s) => arenaPlaceId(s) === id) : null;
  return p ? { x: p.bx, y: p.by } : null;
}

/** Whether a room is a building of a town the port made past the Bay, which this reader types. @param {unknown} key */
export function madeTownRoom(key) {
  const m = INTERIOR_KEY.exec(String(key ?? ''));
  return !!m && (isCountryPlaceId(Number(m[1])) || isArenaPlaceId(Number(m[1])) || isCapitalPlaceId(Number(m[1])));
}

/** The town past the Bay map id `id` names, as its page stands it under the packs of layout tag `tag`, or null.
 *  @param {any} files @param {number} id */
export function madeTown(files, id, tag = 0) {
  return underPacks(layoutPacksOfTag(tag), () => {
    const at = townPlaces(files, tag);
    return at ? townOf(at, id >>> 0) : null;
  });
}

/**
 * What `read` answers of the town past the Bay room `roomKey` stands in, given the town and its blocks' names as its
 * page stands them, or null where no such town stands. Read under the packs the key's layout tag names; its blocks are
 * read off the door that stands (judgeLaidPlaces.js underTownPacks).
 * @template T @param {any} files @param {string} roomKey @param {(town: any, blockName: (x: number, y: number) => string) => T} read
 * @returns {T | null}
 */
export function madeTownRead(files, roomKey, read) {
  const m = INTERIOR_KEY.exec(String(roomKey));
  const tag = m ? Math.floor(Number(m[2]) / TAG_UNIT) : NaN;
  if (!m || !(tag < 1 << LAYOUT_ROOM_MODS.length)) return null;
  return underPacks(layoutPacksOfTag(tag), () => {
    const at = townPlaces(files, tag);
    const town = at ? townOf(at, Number(m[1]) >>> 0) : null;
    return town ? read(town, (x, y) => String(at.maps.getRmbBlockName(town, x, y) ?? '')) : null;
  });
}

/**
 * The town packs a building key's layout tag names (interiorShared.js layoutRoomKey mints the tag).
 * @param {number} tag the key's bits above its 24 building bits
 * @returns {string[]} the packs' vendor names, in LAYOUT_ROOM_MODS order
 */
export const layoutPacksOfTag = (tag) => LAYOUT_ROOM_MODS.filter((_, index) => tag & (1 << index));

/** Runs `read` with the world-data door serving exactly the town packs `vendors`, as a page whose key carries their
 *  tag laid the town out (interiors.js pinned). @template T @param {string[]} vendors @param {() => T} read */
function underPacks(vendors, read) {
  const pin = { in: new Set(vendors), out: new Set(LAYOUT_ROOM_MODS.filter((v) => !vendors.includes(v))) };
  setLayoutPinOracle(() => pin);
  try {
    return read();
  } finally {
    setLayoutPinOracle(null);
  }
}

/**
 * The building room `roomKey` names in a town the port made past the Bay, its type and its faction, or null: a Bay
 * town's, one its page would not stand, or a tag no pack has. @param {any} files @param {string} roomKey
 * @returns {{ type: number, factionId: number | null } | null}
 */
export function madeBuilding(files, roomKey) {
  const m = INTERIOR_KEY.exec(String(roomKey));
  const raw = m ? Number(m[2]) : NaN;
  const tag = Math.floor(raw / TAG_UNIT);
  if (!m || tag >= 1 << LAYOUT_ROOM_MODS.length) return null;
  const vendors = layoutPacksOfTag(tag);
  if (vendors.length) openTownPacks(files);
  return underPacks(vendors, () => {
    const at = townPlaces(files, tag);
    const town = at ? townOf(at, Number(m[1]) >>> 0) : null;
    const grid = town?.exterior?.exteriorData;
    const key = raw % TAG_UNIT, x = (key >> 16) & 0xff, y = (key >> 8) & 0xff, record = key & 0xff;
    if (!grid || x >= grid.width || y >= grid.height) return null;
    const name = String(at.maps.getRmbBlockName(town, x, y) ?? '');
    const own = imperialBlockOf(name);
    if (own) {
      const f = own.kind === 'own' ? fabricCellBuildings(own.r, own.c)[record] : null;
      return f ? { type: f.type, factionId: Number.isInteger(f.factionId) ? f.factionId : null } : null;
    }
    // a capital's own ground, lakes and gardens are the port's blocks, which the game's files read as a block of no
    // records, past which its list runs on with entries that are no building
    const fh = files.blocks.getBlockByName(files.blocks.checkName(name))?.rmbBlock?.fldHeader;
    const b = record < (fh?.numBlockDataRecords ?? 0) ? fh.buildingDataList?.[record] : null;
    return Number.isInteger(b?.buildingType) ? { type: b.buildingType, factionId: Number.isInteger(b.factionId) ? b.factionId : null } : null;
  });
}

/** The type of the building madeBuilding reads, or null. @param {any} files @param {string} roomKey */
export const madeBuildingType = (files, roomKey) => madeBuilding(files, roomKey)?.type ?? null;
