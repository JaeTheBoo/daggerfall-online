// @ts-check
// The type of a building in a town the port made past the Bay, as its page's place host stands the town
// (scenes/tamrielPlacesHost.js): an Arena place's clone or a country place's, off the game's own rows, on the page's
// composed maps and heights and the continent its thread installed (serverTamriel.js). The building's block is the
// town's at its key's grid cell, and its type that block's record's, as a Bay building's is (placeUses.js).
import { createTamrielPlaces } from '../../src/scenes/tamrielPlacesHost.js';
import { countryTemplates, countryCounts, countryPixelOfId, isCountryPlaceId } from '../../src/world/tamrielCountry.js';
import { arenaTemplates, arenaPlaceId, isArenaPlaceId } from '../../src/world/arenaLocations.js';
import { arenaPixels } from '../../src/world/arenaPlaces.js';
import { isMainStoryDungeon } from '../../src/world/dungeon/dungeonTextures.js';
import { hubRowsOf, pageGround } from './pastTheBayLairs.js';
import { tamrielInstalled } from './serverTamriel.js';

const INTERIOR_KEY = /^interior:m(\d{1,10})\.(\d{1,12})(?:\.|$)/;
/** The layout tag above a building key's 24 bits (interiors.js TAG_UNIT). */
const TAG_UNIT = 0x1000000;

/** @type {WeakMap<object, any>} per files: the place host, made once */
const placesOf = new WeakMap();

/** The place host the made towns are read from, or null while the continent is not installed. @param {any} files */
function townPlaces(files) {
  if (!tamrielInstalled() || !files?.bytes || !files.blocks) return null;
  let had = placesOf.get(files);
  if (!had) {
    const { maps, woods } = pageGround(files);
    const rows = hubRowsOf(maps);
    const _countryTemplates = countryTemplates(rows, isMainStoryDungeon);
    let gen = 0;
    const places = createTamrielPlaces({
      _arenaTemplates: arenaTemplates(rows, isMainStoryDungeon), _capitalBase: null, _capitalNames: null, _countryTemplates,
      _countryCounts: countryCounts(_countryTemplates, (/** @type {number} */ x, /** @type {number} */ y) => maps.getClimateIndex(x, y)),
      _lairTemplates: null, _lairCounts: null, _lairPools: null, arenaJoinLand: null, arenaRoadsLanded: null, arenaStands: true,
      blocks: files.blocks, locationIndex: new Map(), maps, tamrielLand: null, terrainGen: null, townSeats: null, woodsBytes: null,
      worldPlaces: null, zoneHalls: null, woods,
      get _locIndexGen() { return gen; }, set _locIndexGen(v) { gen = v; },
    });
    placesOf.set(files, (had = { places, maps }));
  }
  return had;
}

/** The made town map id `id` names, as its page stands it, or null. @param {any} at @param {number} id */
function townOf(at, id) {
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

/** Whether a room is a building of a town the port made past the Bay, which this reader types. @param {unknown} key */
export function madeTownRoom(key) {
  const m = INTERIOR_KEY.exec(String(key ?? ''));
  return !!m && (isCountryPlaceId(Number(m[1])) || isArenaPlaceId(Number(m[1])));
}

/** The town past the Bay map id `id` names, as its page stands it, or null. @param {any} files @param {number} id */
export function madeTown(files, id) {
  const at = townPlaces(files);
  return at ? townOf(at, id >>> 0) : null;
}

/**
 * The building room `roomKey` names in a town the port made past the Bay, its type and its faction, or null: a Bay
 * town's, a capital's, a town pack's layout, or one its page would not stand. @param {any} files @param {string} roomKey
 * @returns {{ type: number, factionId: number | null } | null}
 */
export function madeBuilding(files, roomKey) {
  const m = INTERIOR_KEY.exec(String(roomKey));
  const raw = m ? Number(m[2]) : NaN;
  if (!m || Math.floor(raw / TAG_UNIT) !== 0) return null;
  const at = townPlaces(files);
  const id = Number(m[1]) >>> 0;
  const town = at ? townOf(at, id) : null;
  const grid = town?.exterior?.exteriorData;
  if (!grid) return null;
  const x = (raw >> 16) & 0xff, y = (raw >> 8) & 0xff, record = raw & 0xff;
  if (x >= grid.width || y >= grid.height) return null;
  const block = files.blocks.getBlockByName(files.blocks.checkName(at.maps.getRmbBlockName(town, x, y)));
  const b = block?.rmbBlock?.fldHeader?.buildingDataList?.[record];
  return Number.isInteger(b?.buildingType) ? { type: b.buildingType, factionId: Number.isInteger(b.factionId) ? b.factionId : null } : null;
}

/** The type of the building madeBuilding reads, or null. @param {any} files @param {string} roomKey */
export const madeBuildingType = (files, roomKey) => madeBuilding(files, roomKey)?.type ?? null;
