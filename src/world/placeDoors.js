// @ts-check
// A PLACE'S MAIN DOOR, for the roads that come to it (road/waysIn.js layWaysIn). A farm's, a temple's or a tavern's ground
// often has no street, and a road that came to it stopped at its grass. Its roads now lead to its main building's door.
// The doors are DFU's static doors (GameObjectHelper.GetStaticDoors: a door plane's centre (v0 + v2) / 2 and its normal),
// placed as DaggerfallStaticDoors.GetDoorPosition and GetDoorNormal place them (the building matrix on the centre), here
// with exact arithmetic (settlement/exactMath.js), so every client lays the same tiles. Not a DFU member: DFU lays no
// road to a door. The main thread's and Node's: the kernel takes the doors on the location's rect.
import { LOCATION_TYPES } from '../formats/mapsFile.js';
import { RMB_DIMENSION } from '../formats/blocksFile.js';
import { subMeshDoorType, DOOR_TYPE, GLOBAL_SCALE } from './meshReader.js';
import { WINDMILL_MODEL_ID } from './rmbLayout.js';
import { BUILDING_TYPES } from './buildingNames.js';
import { getLocationTerrainTileOrigin } from './terrain/terrainTiles.js';
import { isWallCarrier } from './townShape.js';
import { dsin, dcos, dhypot, TAU } from './settlement/exactMath.js';

/** The places whose roads may lead to a door, and the building that is the place's own, if any: a temple's, a tavern's
 *  and a manor's; a farm's or a shack's is its largest house. A town's streets are its own ways. */
export const MAIN_DOOR_PLACES = Object.freeze(
  new Map(
    /** @type {Array<[number, ?number]>} */ ([
      [LOCATION_TYPES.HomeFarms, null],
      [LOCATION_TYPES.ReligionTemple, BUILDING_TYPES.Temple],
      [LOCATION_TYPES.Tavern, BUILDING_TYPES.Tavern],
      [LOCATION_TYPES.HomeWealthy, BUILDING_TYPES.Palace],
      [LOCATION_TYPES.HomePoor, null],
    ]),
  ),
);

const TILE_M = 6.4,
  BLOCK_M = 102.4,
  SIDE = 128,
  TURN_UNITS = 2048;

/** A rotation of `units` (Daggerfall's 2048 a turn, as RMBLayout reads yRotation), exact on every engine. */
function turnOf(units) {
  const angle = (units * TAU) / TURN_UNITS;
  return { cos: dcos(angle), sin: dsin(angle) };
}

/** A building door's centre and outward normal in its model's metres, x and z (DFU's GetStaticDoors and the mesh
 *  reader's door law: each plane of a door's submesh one door, its first three points v0, v1, v2, its centre their first
 *  and third's middle and its normal cross(v0 - v2, v0 - v1)). */
function modelDoors(mesh) {
  const out = [];
  for (const sub of mesh?.subMeshes ?? []) {
    if (subMeshDoorType(sub.textureArchive, sub.textureRecord) !== DOOR_TYPE.BUILDING) continue;
    for (const plane of sub.planes ?? []) {
      const [first, second, third] = plane.points;
      if (!third) continue;
      // the mesh reader's frame: y down in the file, so negated; x and z as stored
      const corner = [first.x * GLOBAL_SCALE, -first.y * GLOBAL_SCALE, first.z * GLOBAL_SCALE],
        side = [second.x * GLOBAL_SCALE, -second.y * GLOBAL_SCALE, second.z * GLOBAL_SCALE],
        opposite = [third.x * GLOBAL_SCALE, -third.y * GLOBAL_SCALE, third.z * GLOBAL_SCALE];
      const across = [corner[0] - opposite[0], corner[1] - opposite[1], corner[2] - opposite[2]],
        up = [corner[0] - side[0], corner[1] - side[1], corner[2] - side[2]];
      const normalX = across[1] * up[2] - across[2] * up[1],
        normalZ = across[0] * up[1] - across[1] * up[0],
        length = dhypot(normalX, normalZ);
      if (!(length > 0)) continue;
      out.push({
        x: (corner[0] + opposite[0]) / 2,
        z: (corner[2] + opposite[2]) / 2,
        normalX: normalX / length,
        normalZ: normalZ / length,
      });
    }
  }
  return out;
}

/**
 * The main doors of a place whose roads lead to its door (MAIN_DOOR_PLACES): each `{ x, y, normalX, normalY }`, its
 * middle in its pixel's tiles (x east, y north, as the tilemap's x + y * 128) and its outward normal. The main building
 * is the place's own (its temple, its tavern, its manor house), else its largest building with a door; every door of
 * it in the pixel. Null for any other place, or none found. `meshOf(id)` answers a model's ARCH3D mesh, or null.
 * @param {any} dfLocation @param {any} mapsFile @param {any} blocksFile @param {(id: number) => any} meshOf
 * @returns {Array<{ x: number, y: number, normalX: number, normalY: number }> | null}
 */
export function placeMainDoors(dfLocation, mapsFile, blocksFile, meshOf) {
  const type = dfLocation?.mapTableData?.locationType;
  const exterior = dfLocation?.exterior?.exteriorData;
  if (!exterior || dfLocation.capital || !MAIN_DOOR_PLACES.has(type)) return null;
  const own = MAIN_DOOR_PLACES.get(type),
    origin = getLocationTerrainTileOrigin(dfLocation);
  const meshes = new Map(),
    meshFor = (/** @type {number} */ id) => {
      if (!meshes.has(id)) meshes.set(id, meshOf(id) ?? null);
      return meshes.get(id);
    };
  let best = null;
  for (let row = 0; row < exterior.height; row++) {
    for (let column = 0; column < exterior.width; column++) {
      const name = blocksFile.checkName(mapsFile.getRmbBlockName(dfLocation, column, row));
      const index = isWallCarrier(name) ? -1 : blocksFile.getBlockIndex(name);
      const rmb = index < 0 ? null : blocksFile.getBlock(index)?.rmbBlock;
      (rmb?.subRecords ?? []).forEach((record, recordIndex) => {
        const kind = rmb.fldHeader?.buildingDataList?.[recordIndex]?.buildingType;
        const building = turnOf(record.yRotation ?? 0),
          buildingX = record.xPos * GLOBAL_SCALE,
          buildingZ = (RMB_DIMENSION - record.zPos) * GLOBAL_SCALE;
        const doors = [];
        let area = 0;
        for (const model of record.exterior?.block3dObjectRecords ?? []) {
          // Kamer's mill takes 41600's place on the enhanced skin; a door must be every skin's
          if (model.modelIdNum === WINDMILL_MODEL_ID || model.xRotation || model.zRotation) continue;
          const mesh = meshFor(model.modelIdNum),
            found = modelDoors(mesh);
          if (!found.length) continue;
          area = Math.max(area, (mesh.size?.x ?? 0) * (mesh.size?.z ?? 0));
          const turn = turnOf(model.yRotation ?? 0),
            modelX = model.xPos * GLOBAL_SCALE,
            modelZ = model.zPos * GLOBAL_SCALE;
          for (const door of found) {
            // the model's turn and place, then its building's (RMBLayout: subrecord matrix times model matrix)
            const inBuildingX = modelX + turn.cos * door.x - turn.sin * door.z,
              inBuildingZ = modelZ + turn.sin * door.x + turn.cos * door.z;
            const normalX = turn.cos * door.normalX - turn.sin * door.normalZ,
              normalZ = turn.sin * door.normalX + turn.cos * door.normalZ;
            const townX = column * BLOCK_M + buildingX + building.cos * inBuildingX - building.sin * inBuildingZ,
              townZ = row * BLOCK_M + buildingZ + building.sin * inBuildingX + building.cos * inBuildingZ;
            const x = origin.x + townX / TILE_M,
              y = origin.y + townZ / TILE_M;
            if (x >= 0 && y >= 0 && x < SIDE && y < SIDE)
              doors.push({
                x,
                y,
                normalX: building.cos * normalX - building.sin * normalZ,
                normalY: building.sin * normalX + building.cos * normalZ,
              });
          }
        }
        if (!doors.length) return;
        const mine = own != null && kind === own;
        // the place's own building first, then the largest: a later one of the same size never takes the first's place
        if (!best || (mine && !best.mine) || (mine === best.mine && area > best.area)) best = { mine, area, doors };
      });
    }
  }
  return best ? best.doors : null;
}
