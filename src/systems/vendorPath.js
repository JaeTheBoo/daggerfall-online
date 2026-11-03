// @ts-check
// HOME-VENDOR: floor route to the trader waypoint's house. Same ground walk as
// PARTY-PING outdoors (systems/party/partyPing.js groundRoute). Drawn only while
// the feet are within VENDOR_PATH_M of the house; farther, the maps and compass
// still name the town.

import { townBuildingLocal } from './quest/questGuidance.js';

/** How near the house the path may start (metres). Past it, no ribbon. */
export const VENDOR_PATH_M = 1000;
/** Stop the ribbon this close to the door (metres) — the ping mark may stay. */
export const VENDOR_PATH_ARRIVE_M = 10;
/** Gold of the trader coin (ui/vendor/vendorMapMark.js VENDOR_DOT_RGB). */
export const VENDOR_PATH_COLOR = Object.freeze([240 / 255, 199 / 255, 90 / 255]);

/**
 * Scene XZ of a house from its town-local [x,z], the location origin and the
 * streaming pixel's translation (scenes/world.js townQuestCompassMark's sum).
 * @param {ReadonlyArray<number>} local
 * @param {ReadonlyArray<number>} locOrigin
 * @param {ReadonlyArray<number>} pixelTrans
 * @returns {[number, number]|null}
 */
export function vendorHouseSceneXZ(local, locOrigin, pixelTrans) {
  if (!local || !locOrigin || !pixelTrans) return null;
  const x = local[0] + pixelTrans[0] + locOrigin[0];
  const z = local[1] + pixelTrans[2] + locOrigin[2];
  return Number.isFinite(x) && Number.isFinite(z) ? [x, z] : null;
}

/**
 * Building's place in the location frame, or null.
 * @param {{ buildingKey: number }|null|undefined} wp
 * @param {ReadonlyArray<{ buildingKey: number, position?: number[], blockX?: number, blockY?: number }>} summaries
 * @param {number} side
 * @returns {[number, number]|null}
 */
export function vendorHouseLocal(wp, summaries, side) {
  if (!wp || !(wp.buildingKey > 0) || !summaries) return null;
  const s = summaries.find((x) => x.buildingKey === wp.buildingKey);
  return s ? townBuildingLocal(s, side) : null;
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
  const d = Math.hypot(feet[0] - houseXZ[0], feet[2] - houseXZ[1]);
  return d > arriveM && d <= maxM;
}

/**
 * Compass aim for the trader waypoint: the house when its town is built, else
 * the town's middle while still approaching from another pixel (null once in
 * the town with no house yet - the town map names it).
 * @param {[number, number]|null|undefined} houseXZ
 * @param {{ px: number, py: number }|null|undefined} town
 * @param {{ x: number, y: number }|null|undefined} here
 * @param {(px: number, py: number) => [number, number]|null} townCentre
 * @returns {[number, number]|null}
 */
export function vendorCompassXZ(houseXZ, town, here, townCentre) {
  if (houseXZ && houseXZ.length >= 2) return [houseXZ[0], houseXZ[1]];
  if (!town || typeof townCentre !== 'function') return null;
  if (here && here.x === town.px && here.y === town.py) return null;
  return townCentre(town.px, town.py);
}
