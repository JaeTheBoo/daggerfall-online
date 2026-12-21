// @ts-check
// The judge's place reader (src/systems/actPlace.js): what stands at the seat the home hands an act, read from the
// game's files once per thread. A seat is a town, a building, a dungeon or a world cell. A place is found by its map
// id: the Bay's from MAPS.BSA, and one the port made past the Bay by the pixel its id names (a country place, a lair,
// a world lane's, an isle, a capital, an Arena place). A building's type comes from its classic block, or from the
// layout its page stood it in: a town pack's, a made town's (judgeLaidPlaces.js). The world's reads a journey prices with
// (systems/travel/journeyAct.js) are the page's own: the climate dilated on the Bay's coasts, the continent's past it
// and the Eltheric Ocean's, the regions likewise, and the realm's Tide on the sea.
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { MapsFile, longitudeLatitudeToMapPixel } from '../../src/formats/mapsFile.js';
import { BlocksFile } from '../../src/formats/blocksFile.js';
import { FactionFile } from '../../src/formats/factionFile.js';
import { dilateCoastalClimate } from '../../src/world/terrain/terrainHelper.js';
import { groundMaps } from '../../src/world/tamriel/tamrielGround.js';
import { etherClimateIndex, etherPoliticIndex } from '../../src/world/ethericSea.js';
import { ETHER_REGION, etherPlacePixelOfId } from '../../src/world/etherPlaces.js';
import { countryPixelOfId } from '../../src/world/tamrielCountry.js';
import { lairPixelOfId } from '../../src/world/tamrielDungeons.js';
import { worldLanePixel } from '../../src/world/worldWide/worldLanes.js';
import { worldPixelKey } from '../../src/world/worldWide/worldGrid.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import { WORLD_CELL, worldPixelOk } from '../../src/net/wire.js';
import { setActPlaces } from '../../src/systems/actPlace.js';
import { SERVICE_BUILDINGS } from '../../src/systems/serviceActs.js';
import { setJourneyGround } from '../../src/systems/travel/journeyAct.js';
import { setSeaTide } from '../../src/systems/travel/travel.js';
import { tideAt, TIDE_EFFECTS } from '../../src/net/tideLaw.js';
import { seatWeekOf, seasonOf, seasonZeroOf } from '../../src/net/townSeatLaw.js';
import { setStockFiles } from './stockPlaces.js';
import { setSellerFiles } from './sellerPlaces.js';
import { setJudgeGround, setJudgeDungeons } from './groundJudge.js';
import { setJudgeLand } from './landJudge.js';
import { yardCapitalsSetup } from './yardCapitals.js';
import { seaWatersSetup } from './seaWatersSetup.js';
import { setGuildFactions } from '../../src/systems/guildActs.js';
import { earnedGround } from './earnedRolls.js';
import { madePlacePixel } from './madeBuildings.js';
import { laidPlaces } from './judgeLaidPlaces.js';
import { BAY_PIXEL_IDS } from '../../src/world/placeIds.js';
import { layoutRoomKeyParts } from '../../src/world/interior/layoutRoomKey.js';

const PLACE_KEY = /^(town|interior|dungeon):(?:m(\d{1,10})|(\d{1,2})\.[a-z0-9-]{1,64})/;
const CELL_KEY = /^world:(-?\d{1,3}),(-?\d{1,3})$/;
const INTERIOR_KEY = /^interior:m\d{1,10}\.(\d{1,12})(?:\.|$)/;
const REGIONS = 71;
/** The Order of the Raven's hall block, which DFU lays out as a guild hall. */
const RAVEN_HALL = 'KRAVE01.HS2';

/**
 * The files the reader reads, from `arena2`: MAPS.BSA, CLIMATE.PAK and POLITIC.PAK (the maps), BLOCKS.BSA (the
 * buildings) and FACTION.TXT (the knightly orders' regions). @param {string} arena2
 */
export function judgePlaceFiles(arena2) {
  const bytes = (/** @type {string} */ name) => new Uint8Array(readFileSync(join(arena2, name)));
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const blocks = new BlocksFile();
  blocks.load(bytes('BLOCKS.BSA'));
  const factions = new FactionFile();
  factions.load(bytes('FACTION.TXT'));
  // the bytes stand the towns made past the Bay as their page stands them (judgeLaidPlaces.js)
  return { maps, blocks, factions, bytes };
}

/**
 * The maps' readers as the page composes them (scenes/world.js): the Bay's coasts dilated, the continent's ground and
 * the Eltheric Ocean round it. @param {any} maps
 */
export function composeMaps(maps) {
  dilateCoastalClimate(maps, 2);
  groundMaps(maps);
  maps.getClimateIndex = etherClimateIndex(maps.getClimateIndex.bind(maps));
  maps.getPoliticIndex = etherPoliticIndex(maps.getPoliticIndex.bind(maps), ETHER_REGION);
  return maps;
}

/** The bits of a MAPS.BSA map id that name its place's pixel, as DFU masks them (discovery.js discoveryKeyOf). */
const BAY_PIXEL_ID_BITS = 0xfffff;

/** A whole region index, else null. @param {unknown} r */
const regionOk = (r) => (Number.isSafeInteger(r) && /** @type {number} */ (r) >= 0 && /** @type {number} */ (r) < REGIONS ? /** @type {number} */ (r) : null);

/**
 * The reader over `files` (its maps composed already): `placeOf(room)` an ActPlace or null, the ground a journey
 * reads, and a map pixel's region (`regionAt` the wild's 0 off the regions, `pixelRegion` null).
 * @param {{ maps: any, blocks?: any, factions?: any, bytes?: (name: string) => Uint8Array }} files
 */
export function createJudgePlaces({ maps, blocks = null, factions = null, bytes = undefined }) {
  // a pack-laid building and a made town's are typed as the game server's room types them
  const laid = blocks && bytes ? laidPlaces({ maps, blocks, bytes }) : null;
  /** @type {Map<number, { region: number, index: number }>} */
  const byId = new Map();
  /** @type {Map<number, number>} */
  const regionOfPixel = new Map();
  /** Each Bay place by the id the professions key its dungeon with: its pixel's (discovery.js discoveryKeyOf).
   *  @type {Map<number, { region: number, pixel: { x: number, y: number } }>} */
  const bayPlaceByKey = new Map();
  // BAY-OWN: MAPS.BSA's regions and their map tables are the Bay's own data, read once
  for (let region = 0; region < maps.regionCount; region++) {
    const table = maps.getRegion(region)?.mapTable ?? [];
    table.forEach((/** @type {any} */ row, /** @type {number} */ index) => {
      if (!byId.has(row.mapId >>> 0)) byId.set(row.mapId >>> 0, { region, index });
      const p = longitudeLatitudeToMapPixel(row.longitude, row.latitude);
      regionOfPixel.set(worldPixelKey(p.x, p.y), region);
      const key = row.mapId & BAY_PIXEL_ID_BITS;
      if (key < BAY_PIXEL_IDS && !bayPlaceByKey.has(key)) bayPlaceByKey.set(key, { region, pixel: p });
    });
  }
  const regionAt = (/** @type {number} */ x, /** @type {number} */ y) => regionOk(maps.getRegionIndexAt(x, y)) ?? 0;

  /** The place a map id names, or null. @param {number} id */
  function placeById(id) {
    const bay = byId.get(id);
    if (bay) {
      const row = maps.getRegion(bay.region).mapTable[bay.index];
      const p = longitudeLatitudeToMapPixel(row.longitude, row.latitude);
      const name = maps.getRegion(bay.region).mapNames?.[bay.index] ?? null;
      return { region: bay.region, pixel: p, locationType: row.locationType ?? null, dungeonType: row.dungeonType ?? null, name, bay };
    }
    const p = madePixelOf(id);
    if (!p) return null;
    return { region: regionAt(p.x, p.y), pixel: p, locationType: null, name: null, bay: null };
  }

  /** The pixel a place the port made stands on, by its id, or null. @param {number} id */
  function madePixelOf(id) {
    // a world lane's pixel comes as [x, y], the others' as { x, y }
    const lane = worldLanePixel(id);
    const p = countryPixelOfId(id) ?? lairPixelOfId(id) ?? (lane && { x: lane[0], y: lane[1] }) ?? etherPlacePixelOfId(id) ?? madePlacePixel(id);
    return p && worldPixelOk(p.x) && worldPixelOk(p.y) ? { x: p.x, y: p.y } : null;
  }

  /**
   * The ground of the dungeon the professions key `id` (scenes/dungeonIdentity.js), as its page names it, or null for
   * an id that names no place. A Bay place's is its own record's: the climate at its own pixel, read as MAPS.BSA's
   * location reader reads it, and the region it is listed in. A place the port made stands on the maps' climate and
   * region at its pixel.
   * @param {number} id
   * @returns {{ climate: number, region: number } | null}
   */
  function dungeonGround(id) {
    if (id < BAY_PIXEL_IDS) {
      const place = bayPlaceByKey.get(id);
      return place ? { climate: maps.climatePak.getValue(place.pixel.x, place.pixel.y), region: place.region } : null;
    }
    const pixel = madePixelOf(id);
    const region = pixel ? regionOk(maps.getRegionIndexAt(pixel.x, pixel.y)) : null;
    return pixel && region !== null ? { climate: maps.getClimateIndex(pixel.x, pixel.y), region } : null;
  }

  /**
   * The type of the building a Bay building's room stands in, from its classic block, or null. A named building's
   * guild and quality are the town's draw (talkTopics.js mergeNamedBuildings), so they stay unread; the Order of the
   * Raven's block is a guild hall (RMBLayout.cs). @param {string} room @param {any} bay
   */
  function buildingOf(room, bay) {
    const m = INTERIOR_KEY.exec(room);
    const building = m ? layoutRoomKeyParts(Number(m[1])) : null;
    if (!building || !blocks) return null;
    // a town pack's layout is not the classic block's, nor is a made town's: they are read as their page stands them
    if (!bay || building.tag !== 0) return laid?.buildingOf(room, bay) ?? null;
    const location = maps.getLocation(bay.region, bay.index);
    const grid = location?.exterior?.exteriorData;
    const { x, y, record } = building;
    if (!grid || x >= grid.width || y >= grid.height) return null;
    const block = blocks.getBlockByName(blocks.checkName(maps.getRmbBlockName(location, x, y)));
    const head = block?.rmbBlock?.fldHeader;
    const b = head?.buildingDataList?.[record];
    if (!b) return null;
    const type = head.otherNames?.[record] === RAVEN_HALL ? SERVICE_BUILDINGS.guildHall : b.buildingType;
    return { type, quality: null, factionId: null };
  }

  /** @param {string} room @returns {import('../../src/systems/actPlace.js').ActPlace | null} */
  function placeOf(room) {
    const cell = CELL_KEY.exec(room);
    if (cell) {
      const cx = Number(cell[1]), cy = Number(cell[2]);
      const mid = { x: cx * WORLD_CELL + WORLD_CELL / 2, y: cy * WORLD_CELL + WORLD_CELL / 2 };
      if (!worldPixelOk(mid.x) || !worldPixelOk(mid.y)) return null;
      return { room, kind: 'world', regionIndex: regionAt(mid.x, mid.y), mapPixel: null, mapId: null };
    }
    const m = PLACE_KEY.exec(room);
    if (!m) return null;
    const kind = /** @type {'town' | 'interior' | 'dungeon'} */ (m[1]);
    // a place keyed by its region and its name: the region is all its key says
    if (m[3] !== undefined) {
      const r = regionOk(Number(m[3]));
      return r == null ? null : { room, kind, regionIndex: r, mapPixel: null, mapId: null };
    }
    const id = Number(m[2]) >>> 0;
    const at = placeById(id);
    if (!at) return null;
    const building = kind === 'interior' ? buildingOf(room, at.bay) : null;
    // a dungeon's type, for what a search there turns up (stockRolls.js)
    const dungeon = kind === 'dungeon' && at.dungeonType != null ? { dungeonType: at.dungeonType } : {};
    return { room, kind, regionIndex: at.region, mapPixel: at.pixel, mapId: id, locationType: at.locationType, name: at.name, building, ...dungeon };
  }

  /** @type {import('../../src/systems/travel/journeyAct.js').JourneyGround} */
  const ground = {
    climateAt: (x, y) => maps.getClimateIndex(x, y),
    // BAY-OWN: a place's region by its pixel is MAPS.BSA's map table; past the Bay the wild's 0
    placeRegionAt: (x, y) => (inBay(x, y) ? regionOfPixel.get(worldPixelKey(x, y)) ?? 0 : 0),
    orderRegion: (factionId) => regionOk(factions?.factionDict?.get(factionId)?.region),
  };
  /** The region map pixel (x, y) stands in, or null off the regions (the sea). @param {number} x @param {number} y */
  const pixelRegion = (x, y) => regionOk(maps.getRegionIndexAt(x, y));
  return { placeOf, ground, regionAt, pixelRegion, dungeonGround };
}

/**
 * The sea's factor by where a voyage is bound, as the realm's Tide sets it: a Storm Season's 1.5 while a Season is
 * counted and the seats are open, else 1. The page reads the same law (townSeatBook.js tideAt).
 * @param {(x: number, y: number) => number} regionAt @param {{ zero: number | null, open: boolean }} realm @param {() => number} now
 */
export function judgeSeaTide(regionAt, { zero, open }, now = Date.now) {
  return (/** @type {{ x: number, y: number }} */ end) => {
    if (!open || zero == null) return 1;
    const week = seatWeekOf(now());
    return tideAt(week, regionAt(end.x, end.y), !!seasonOf(week, zero)) === 'storms' ? TIDE_EFFECTS.stormsSea : 1;
  };
}

/**
 * A thread's setup: the files read and composed once, the reader set on the rules' doors, what it cost and the files,
 * whose blocks and reader a delve vault's dungeon shares (delveVaultRoll.js). With no
 * files the doors stay unset: every seat is unplaced and every journey refused. A folder with the spell records alone
 * (a test's) has no map. @param {{ arena2?: string | null, env?: any }} [o]
 */
export function judgePlacesSetup({ arena2 = null, env = process.env } = {}) {
  if (!arena2 || !existsSync(join(arena2, 'MAPS.BSA'))) return null;
  const t0 = performance.now();
  const heap0 = process.memoryUsage().heapUsed;
  const files = judgePlaceFiles(arena2);
  // a board's beasts are the land's own wild about its town, read off these maps (earnedRolls.js)
  earnedGround(files, arena2);
  composeMaps(files.maps);
  const places = createJudgePlaces(files);
  // a street act on the road's cell reads its region at the page's pixel, as the page's own court reads it
  setActPlaces(places.placeOf, places.pixelRegion);
  // a harvest's pixel is read off these maps, so the account service checks a client's ground (groundJudge.js)
  setJudgeGround(files.maps, places.pixelRegion);
  // and its region's land and the day's Motherlode sites off the same maps (landJudge.js)
  setJudgeLand(files.maps, places.pixelRegion);
  // and a dungeon's ground by its id, for a dungeon vein's harvest (groundJudge.js)
  setJudgeDungeons(places.dungeonGround);
  // what a place's own shelves, cupboards and searchable things are, for its stock (stockPlaces.js)
  setStockFiles(files);
  // and a potion seller's building and town, for its shelf's grade (sellerPlaces.js)
  setSellerFiles(files);
  setJourneyGround(places.ground);
  // the exchange's ports take their crown from the capitals on these maps (yardCapitals.js)
  yardCapitalsSetup(files.maps);
  // a sea fight's waters are the map's, never the act's (seaWatersSetup.js)
  seaWatersSetup(files);
  // a guild's join reads the reputation on the game's own faction book (guildActs.js)
  setGuildFactions(files.factions?.factionDict ?? null);
  const realm = { zero: seasonZeroOf(env?.SEASON_ZERO_WEEK), open: String(env?.SEATS_OPEN ?? '').trim() === 'on' };
  // the page reads the Tide's land off the composed maps' region as it stands, the Eltheric Ocean's too
  setSeaTide(judgeSeaTide((x, y) => files.maps.getRegionIndexAt(x, y), realm));
  return { ms: Math.round(performance.now() - t0), heapMb: Math.round((process.memoryUsage().heapUsed - heap0) / 1e6), files };
}
