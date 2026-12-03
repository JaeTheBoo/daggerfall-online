// The places a bot fleet stands in, found as the game finds them: the Bay's own rows in the world's places registry,
// its towns largest first, a dungeon's room keyed as the online world builds it, and a building's room in Daggerfall's
// own layout of its town. The open country is cells beside the towns and a share past the Bay, in the provinces.
import { loadGameFiles, bayLocationOf } from '../../game-server/src/levels.js';
import { createWorldPlaces } from '../../src/world/worldWide/worldPlaces.js';
import { bayPlaceRows, BAY_SOURCE } from '../../src/world/worldWide/bayPlaces.js';
import { theatreAt } from '../../src/world/worldWide/worldGrid.js';
import { inBay, BAY_W, BAY_H } from '../../src/world/tamriel/tamrielFrame.js';
import { regionOfTheatre } from '../../src/formats/mapsTables.js';
import { isEconTown } from '../../src/net/townEconLaw.js';
import { isNamedBuildingType, isResidence } from '../../src/world/buildingNames.js';
import { layoutRoomKey } from '../../src/world/interior/interiorShared.js';
import { layoutRmbBlock } from '../../src/world/rmbLayout.js';
import { dungeonLocationFor, dungeonRoomSize } from '../../src/world/smallerDungeons.js';
import { roomKeyFor } from '../../src/net/online.js';
import { worldRoom, worldPixelOk, WORLD_CELL } from '../../src/net/wire.js';

/** How far past the Bay's corner, in map pixels, the open country past it is looked for. */
export const PAST_BAY_REACH = 600;
/** The share of the open country's cells that lie past the Bay. */
export const PAST_BAY_SHARE = 0.25;

/** The registry of the Bay's places, and each place's MAPS.BSA location by map id. */
export function bayRegistry(maps) {
  const locs = [];
  // BAY-OWN: the Bay's provider reads MAPS.BSA's own rows, as the world host does; every read after is the registry's
  for (let r = 0; r < maps.regionCount; r++) {
    const base = maps.getRegion(r) ? maps.baseLocationCount(r) : 0;
    for (let l = 0; l < base; l++) {
      const loc = maps.getLocation(r, l);
      if (loc?.mapTableData) locs.push(loc);
    }
  }
  const places = createWorldPlaces();
  places.register(BAY_SOURCE, bayPlaceRows(locs));
  return { places, locationOf: (mapId) => bayLocationOf(maps, mapId) };
}

/** Every `step`-th of `list`, up to `take`, so a pick spans the list rather than its head. */
function spread(list, take) {
  if (list.length <= take) return list.slice();
  const step = list.length / take;
  return Array.from({ length: take }, (_, i) => list[Math.floor(i * step)]);
}

/** A dungeon's room as the online world keys it, or null for a place the server would not build. */
export function dungeonRoomOf(location) {
  if (!location?.hasDungeon) return null;
  const built = dungeonLocationFor(location, { online: true });
  return roomKeyFor({ mode: 'dungeon', mapId: location.mapTableData.mapId, size: dungeonRoomSize(built) });
}

/**
 * The rooms of a town's shops, guilds, taverns and houses, in Daggerfall's own layout of it: a building record the
 * block stands a model for, as the server's build looks for one (game-server/src/interiors.js).
 */
export function buildingRoomsOf(files, location) {
  const grid = location?.exterior?.exteriorData;
  if (!grid) return [];
  const mapId = location.mapTableData.mapId >>> 0;
  const out = [];
  for (let y = 0; y < grid.height; y++) {
    for (let x = 0; x < grid.width; x++) {
      const block = files.blocks.getBlockByName(files.blocks.checkName(files.maps.getRmbBlockName(location, x, y)));
      const list = block?.rmbBlock?.fldHeader?.buildingDataList ?? [];
      if (!list.length) continue;
      const placed = new Set(layoutRmbBlock(block).models.map((p) => p.recordIndex));
      for (const [record, b] of list.entries()) {
        if (!placed.has(record) || !(isNamedBuildingType(b.buildingType) || isResidence(b.buildingType))) continue;
        const key = layoutRoomKey((x << 16) | (y << 8) | record, null);
        if (key > 0) out.push(`interior:m${mapId}.${key}`);
      }
    }
  }
  return out;
}

/** Cells of open country beside `towns`, two cells off each so none is a town's own, and none holding a town. */
function countryNear(towns, take, townCells) {
  const offsets = [
    [2, 0],
    [0, 2],
    [-2, 0],
    [0, -2],
    [2, 2],
    [-2, 2],
    [2, -2],
    [-2, -2],
  ];
  const out = [];
  const seen = new Set(townCells);
  for (let i = 0; out.length < take && i < towns.length * offsets.length; i++) {
    const t = towns[i % towns.length];
    const [dx, dy] = offsets[Math.floor(i / towns.length) % offsets.length];
    const px = t.px + dx * WORLD_CELL;
    const py = t.py + dy * WORLD_CELL;
    const room = worldRoom(px, py);
    if (!worldPixelOk(px) || !worldPixelOk(py) || seen.has(room)) continue;
    seen.add(room);
    out.push({ px, py, mapId: null, region: t.region });
  }
  return out;
}

/** Cells past the Bay that a province holds, found on a lattice round the Bay out to PAST_BAY_REACH. */
export function countryPastBay(take, { reach = PAST_BAY_REACH } = {}) {
  const out = [];
  const seen = new Set();
  for (let py = -reach; py < BAY_H + reach && out.length < take; py += 37) {
    for (let px = -reach; px < BAY_W + reach && out.length < take; px += 41) {
      if (inBay(px, py)) continue;
      const theatre = theatreAt(px, py);
      const room = worldRoom(px, py);
      if (!(theatre > 0) || seen.has(room)) continue;
      seen.add(room);
      out.push({ px, py, mapId: null, region: regionOfTheatre(theatre) });
    }
  }
  return out;
}

/**
 * The places for a fleet: `towns` largest first, `dungeons` spread over the Bay's, `interiors` from the towns after
 * the first few (whose cells the crowds fill), and `country` cells. `files` is levels.js loadGameFiles's.
 */
export function fleetPlaces(files, { towns = 200, dungeons = 400, interiors = 800, country = 800 } = {}) {
  const { places, locationOf } = bayRegistry(files.maps);
  const all = places.all();
  const townList = all
    .filter((p) => isEconTown(p.type))
    .sort((a, b) => b.blocks - a.blocks || a.mapId - b.mapId)
    .slice(0, towns)
    .map((p) => ({ px: p.px, py: p.py, mapId: p.mapId, region: p.region, name: p.name }));
  const dungeonList = [];
  for (const p of spread(
    all.filter((q) => q.hasDungeon),
    dungeons,
  )) {
    const room = dungeonRoomOf(locationOf(p.mapId));
    if (room) dungeonList.push({ room, px: p.px, py: p.py, mapId: p.mapId, region: p.region, name: p.name });
  }
  const interiorList = [];
  for (const t of townList.slice(4)) {
    if (interiorList.length >= interiors) break;
    for (const room of spread(buildingRoomsOf(files, locationOf(t.mapId)), 6))
      interiorList.push({ room, px: t.px, py: t.py, mapId: t.mapId, region: t.region, name: t.name });
  }
  const past = Math.round(country * PAST_BAY_SHARE);
  const townCells = townList.map((t) => worldRoom(t.px, t.py));
  const countryList = [...countryNear(townList, country - past, townCells), ...countryPastBay(past)];
  return { towns: townList, dungeons: dungeonList, interiors: interiorList.slice(0, interiors), country: countryList };
}

/** The game's files and the fleet's places from them, for a run of `bots`. */
export function fleetPlacesFor(arena2, bots) {
  const files = loadGameFiles(arena2);
  const n = Math.max(8, bots);
  return fleetPlaces(files, {
    towns: Math.max(12, Math.ceil(n / 10)),
    dungeons: Math.ceil(n / 4),
    interiors: Math.ceil(n / 3),
    country: Math.ceil(n / 2),
  });
}
