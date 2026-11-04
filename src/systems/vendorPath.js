// @ts-check
// Floor route to the trader waypoint's door. Same ground walk as the party
// ping outdoors. Drawn only while the feet are within VENDOR_PATH_M of the
// door; farther, the maps and compass still name the town.
import { townBuildingLocal } from './quest/questGuidance.js';
import { buildingDataForDoor } from './talk/talkTopics.js';
import { doorWorldNormal, doorWorldPosition, EXIT_DOOR_OFFSET } from '../player/enterExit.js';

/** How near the door the path may start (metres). Past it, no ribbon. */
export const VENDOR_PATH_M = 1000;
/** Stop the ribbon this close to the door (metres) — the ping mark may stay. */
export const VENDOR_PATH_ARRIVE_M = 10;
/** Gold of the trader coin (ui/vendor/vendorMapMark.js VENDOR_DOT_RGB). */
export const VENDOR_PATH_COLOR = Object.freeze([240 / 255, 199 / 255, 90 / 255]);

/**
 * Scene XZ from a town-local [x,z], location origin and pixel translation.
 * @param {ReadonlyArray<number>} local
 * @param {ReadonlyArray<number>} locOrigin
 * @param {ReadonlyArray<number>} pixelTrans
 * @returns {[number, number]|null}
 */
export function vendorHouseSceneXZ(local, locOrigin, pixelTrans) {
  if (!local || !locOrigin || !pixelTrans) return null;
  const x = local[0] + pixelTrans[0] + locOrigin[0];
  const z = local[1] + pixelTrans[2] + locOrigin[2];
  return Number.isFinite(x) && Number.isFinite(z) ? /** @type {[number, number]} */ ([x, z]) : null;
}

/**
 * Building's place in the location frame, or null (town-map model origin).
 * @param {{ buildingKey: number }|null|undefined} waypoint
 * @param {ReadonlyArray<{ buildingKey: number, position?: number[], blockX?: number, blockY?: number }>} summaries
 * @param {number} side
 * @returns {[number, number]|null}
 */
export function vendorHouseLocal(waypoint, summaries, side) {
  if (!waypoint || !(waypoint.buildingKey > 0) || !summaries) return null;
  const summary = summaries.find((row) => row.buildingKey === waypoint.buildingKey);
  const local = summary ? townBuildingLocal(summary, side) : null;
  return local ? /** @type {[number, number]} */ ([local[0], local[1]]) : null;
}

/** Walkable scene XZ in front of the house door, or null. @param {any} buildingKey @param {any} dfLoc @param {any} locBlocks @param {any} locOrigin @param {any} doors @param {any} shiftDoor */
export function vendorDoorSceneXZ(buildingKey, dfLoc, locBlocks, locOrigin, doors, shiftDoor) {
  if (!(buildingKey > 0) || !dfLoc || !locBlocks || !locOrigin || !doors || typeof shiftDoor !== 'function') return null;
  const buildings = dfLoc.exterior?.buildings ?? [];
  for (const entry of doors) {
    const matrix = entry.door?.matrix;
    if (!matrix) continue;
    const data = buildingDataForDoor(
      buildings,
      locBlocks,
      {
        dfBlock: entry.dfBlock,
        recordIndex: entry.recordIndex,
        position: [matrix[12] - locOrigin[0], matrix[13] - locOrigin[1], matrix[14] - locOrigin[2]],
      },
      { locationIndex: dfLoc.locationIndex ?? 0 },
    );
    if (data?.buildingKey !== buildingKey) continue;
    const door = shiftDoor(entry);
    const pos = doorWorldPosition(door);
    const normal = doorWorldNormal(door);
    const x = pos[0] + normal[0] * EXIT_DOOR_OFFSET;
    const z = pos[2] + normal[2] * EXIT_DOOR_OFFSET;
    if (Number.isFinite(x) && Number.isFinite(z)) return /** @type {[number, number]} */ ([x, z]);
  }
  return null;
}

/**
 * Whether a floor route to `houseXZ` ([x, z]) should be laid from `feet`.
 * @param {ArrayLike<number>|null|undefined} feet
 * @param {ReadonlyArray<number>|null|undefined} houseXZ
 * @param {{ maxM?: number, arriveM?: number }} [opt]
 */
export function vendorPathShouldShow(feet, houseXZ, opt = {}) {
  if (!feet || !houseXZ || houseXZ.length < 2) return false;
  const maxM = opt.maxM ?? VENDOR_PATH_M;
  const arriveM = opt.arriveM ?? VENDOR_PATH_ARRIVE_M;
  const dist = Math.hypot(Number(feet[0]) - houseXZ[0], Number(feet[2]) - houseXZ[1]);
  return dist > arriveM && dist <= maxM;
}

/**
 * Compass aim: the house when built, else the town's middle while approaching.
 * @param {[number, number]|null|undefined} houseXZ
 * @param {{ px: number, py: number }|null|undefined} town
 * @param {{ x: number, y: number }|null|undefined} here
 * @param {(px: number, py: number) => [number, number]|null} townCentre
 * @returns {[number, number]|null}
 */
export function vendorCompassXZ(houseXZ, town, here, townCentre) {
  if (houseXZ && houseXZ.length >= 2) return /** @type {[number, number]} */ ([houseXZ[0], houseXZ[1]]);
  if (!town || typeof townCentre !== 'function') return null;
  if (here && here.x === town.px && here.y === town.py) return null;
  return townCentre(town.px, town.py);
}
