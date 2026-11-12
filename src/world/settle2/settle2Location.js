// @ts-check
// A WORLD 2.0 TOWN AS THE GAME READS A PLACE - a
// location cloned from a template's fields (as the capitals' and the countryside's are), its grid the town's 64 blocks
// (settle2Blocks.js), its buildings' records its directory, its map id the town's (lane 0x342), its index its own lane;
// and its row for the world's places (world/worldWide/worldPlaces.js). Its ground is the region's: `settle2.ground` tells
// the terrain to stand it on its own plane and blend nothing (terrain/terrainGen.js).
import { mapPixelToLongitudeLatitude, LOCATION_TYPES, REGION_NAMES } from '../../formats/mapsFile.js';
import { regionOfTheatre } from '../../formats/mapsTables.js';
import { theatreAt } from '../worldWide/worldGrid.js';
import { isNamedBuildingType } from '../buildingNames.js';
import { locationKeyOf } from '../locationKey.js';
import { settle2BlockName, settle2LocationIndex, settle2Base, settle2Towns, settle2LocationType, WORLD_HEIGHT } from './settle2Towns.js';
import { settle2TownRecords, settle2TownGround } from './settle2Blocks.js';

export { settle2LocationType };

/**
 * A TOWN'S LOCATION on its pixel: `base` the template it takes the fields a town carries from (world/tamrielCapitals.js
 * capitalBase's), `where` its region and climate (the pixel's province's, else theatreAt's region and the template's).
 * `settle2.ground` is the terrain's flatten: `own` - no blend, the plane at `avg` (a sample, settle2Base / WORLD_HEIGHT) -
 * and its `ways` the terrain wears into the land; `settle2.rect` the tiles its ground holds (terrainTiles.js setLocationTiles).
 * @param {{ town: any, region: any, px: number, py: number }} at @param {any} base
 * @param {{ regionIndex?: number, regionName?: string, politic?: number, climate?: any }} [where]
 */
export function synthesizeSettle2Location(at, base, where = {}) {
  const { town, px, py } = at, mapId = town.mapId >>> 0, longLat = mapPixelToLongitudeLatitude(px, py);
  const blockNames = Array.from({ length: 64 }, (_, i) => settle2BlockName(town.ordinal, i % 8, Math.floor(i / 8)));
  const buildings = settle2TownRecords(at).filter((record) => isNamedBuildingType(record.type))
    .map((record) => ({ nameSeed: record.nameSeed, serviceTimeLimit: 0, unknown: 0, unknown2: 0, unknown3: 0, unknown4: 0, factionId: record.factionId, sector: record.slot[1] * 8 + record.slot[0], locationId: mapId, buildingType: record.type, quality: record.quality }));
  const regionIndex = where.regionIndex ?? regionOfTheatre(theatreAt(px, py));
  const plane = settle2Base(town), own = settle2TownGround(at);
  return {
    ...base,
    name: town.name, regionIndex, regionName: where.regionName ?? REGION_NAMES[regionIndex] ?? '', politic: where.politic ?? 128 + regionIndex,
    climate: where.climate ?? base.climate, locationIndex: settle2LocationIndex(town.ordinal),
    hasDungeon: false, dungeon: { recordElement: null, header: null, blocks: null },
    mapTableData: { ...base.mapTableData, mapId, locationType: settle2LocationType(town), dungeonType: 0, longitude: longLat.x, latitude: longLat.y, key: locationKeyOf(buildings) },
    exterior: {
      ...base.exterior,
      buildings,
      exteriorData: { ...base.exterior?.exteriorData, width: 8, height: 8, blockNames, blockIndex: null, blockNumber: null, blockCharacter: null, locationId: mapId, mapId, portTownAndUnknown: 0, buildingCount: buildings.length },
      ...(base.exterior?.recordElement ? { recordElement: { ...base.exterior.recordElement, header: { ...base.exterior.recordElement.header, locationId: mapId } } } : {}),
    },
    settle2: Object.freeze({ id: town.id, ordinal: town.ordinal, print: at.region?.print ?? '', px, py, base: plane, rect: own.rect, ground: Object.freeze({ own: true, avg: plane / WORLD_HEIGHT, ways: own.ways }) }),
  };
}

/** A town's row in the world's places. @param {{ town: any, px: number, py: number }} at */
export const settle2PlaceRow = ({ town, px, py }) => ({ mapId: town.mapId >>> 0, name: town.name, px, py, type: settle2LocationType(town), w: 8, h: 8, port: false, location: settle2LocationIndex(town.ordinal) });
/** Every installed town's row. */
export const settle2PlaceRows = () => settle2Towns().map(settle2PlaceRow);
