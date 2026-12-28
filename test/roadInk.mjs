// The roads past the Bay read whole, for the tests: the map itself reads them a tile at a time.
import {
  setArenaRoads,
  arenaRoadsLayer,
  arenaRoadTiles,
  arenaRoadTileBytes,
  roadTileAt,
  beyondKey,
  ROAD_TILE,
} from '../src/world/arenaRoads.js';
import { arenaRoadInkAt } from '../src/ui/tamrielInk.js';

/** Every tile's walked chains of a layer (or null). The installed layer is put back after. */
export function wholeRoadInk(layer) {
  const installed = arenaRoadsLayer();
  setArenaRoads(layer);
  const ink = { roads: [], tracks: [] };
  for (const key of arenaRoadTiles().keys()) {
    const { roads, tracks } = arenaRoadInkAt(...roadTileAt(key));
    ink.roads.push(...roads);
    ink.tracks.push(...tracks);
  }
  setArenaRoads(installed);
  return ink;
}

/** The layer keys of the pixels a tile's bytes hold, roads and tracks together. */
export function tilePixelKeys(tx, ty) {
  const bytes = arenaRoadTileBytes(tx, ty);
  const keys = [];
  bytes?.roads.forEach((road, i) => {
    if (road || bytes.tracks[i])
      keys.push(beyondKey(tx * ROAD_TILE + (i % ROAD_TILE), ty * ROAD_TILE + Math.floor(i / ROAD_TILE)));
  });
  return keys;
}
