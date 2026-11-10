// @ts-check
// A HARBOUR HAMLET: a port town whose own map pixel's shore takes no shipyard (an 8 x 8 city fills its pixel, and its
// coast may lie past it) stands its shipyard, and its lighthouse where its own shore took none, on the neighbouring pixel
// that holds its nearest shore, a harbour quarter round them, and a road from its nearest seaward gate across the seam.
//
// This module holds the hamlet's laws that read the town's layout alone, so the town's pixel and each neighbour work
// them out the same: which neighbours it may stand on (`hamletSides`: those sharing an edge with the town's pixel that
// the shore's reach of its blocks crosses into), where its road leaves the town (`seawardAnchor`) and crosses each seam
// (`hamletSeam`), the frame it is laid in (the town's location frame, carried across by `hamletOrigin`), and which
// neighbour's plan stands (`hamletWinner`: the yard nearest the town's blocks). Exact readings (sums, products,
// Math.sqrt): one hamlet on every client. Pure.
import { PORT_SHORE } from './portShore.js';
import { PORT_FOOT } from './portSites.js';
import { TERRAIN_SIZE } from './terrain/terrainSampler.js';

/** In metres: how far from a pixel's corner the road may cross the seam; and the road's longest search on the hamlet's
 *  pixel, in tiles of cost. The shore is looked for within PORT_SHORE.reach of the town's blocks on either side of the
 *  seam: one reach for every port. */
export const PORT_HAMLET = Object.freeze({
  corner: 12.8,
  laneReach: 192,
});

/** The four neighbours that share an edge with a pixel, [dx, dy] (map y runs south), in the order a tie goes: east,
 *  north, west, south. */
export const HAMLET_SIDES = Object.freeze([
  Object.freeze([1, 0]),
  Object.freeze([0, -1]),
  Object.freeze([-1, 0]),
  Object.freeze([0, 1]),
]);

/** Where the neighbour on `side` lies in the town pixel's metres (x east, z north): its south-west corner. */
export const sideOffset = (/** @type {readonly number[]} */ side) => [side[0] * TERRAIN_SIZE, -side[1] * TERRAIN_SIZE];

/** How far the town's blocks (`town` [x0, z0, x1, z1], its pixel's metres) stand in from the edge it shares with the
 *  neighbour on `side`. */
const inFromEdge = (/** @type {readonly number[]} */ side, /** @type {number[]} */ town) =>
  side[0] > 0 ? TERRAIN_SIZE - town[2] : side[0] < 0 ? town[0] : side[1] < 0 ? TERRAIN_SIZE - town[3] : town[1];

/** THE HAMLET'S NEIGHBOURS: each side (HAMLET_SIDES' order) whose pixel the shore's reach of the town's blocks crosses
 *  into by a yard's depth and its clear ring at least - room for a yard. `town` its blocks in its pixel's metres. */
export function hamletSides(/** @type {number[]} */ town) {
  const least = 2 * Math.min(PORT_FOOT.shipyard.hx, PORT_FOOT.shipyard.hz) + 2 * PORT_SHORE.clear;
  return HAMLET_SIDES.filter((side) => PORT_SHORE.reach - inFromEdge(side, town) >= least);
}

/**
 * WHERE THE ROAD LEAVES THE TOWN toward `side`, in its pixel's metres: the gate nearest that edge (`gates` the town's,
 * each `{ x, y }` in its pixel's tiles, x east and y north - townGates.js townGateRoads'), else, a town with no wall, its
 * street nearest that edge (`streets`, its tiles - `row * 128 + col`), else its blocks' middle. Ties to the first.
 * @param {{ side: readonly number[], town: number[], gates?: ?ReadonlyArray<{ x: number, y: number }>, streets?: ?ReadonlyArray<number> }} o
 */
export function seawardAnchor({ side, town, gates = null, streets = null }) {
  const tile = TERRAIN_SIZE / 128;
  /** How far a point stands in from the hamlet's edge. */
  const fromEdge = (/** @type {number} */ x, /** @type {number} */ z) => (side[0] > 0 ? TERRAIN_SIZE - x : side[0] < 0 ? x : side[1] < 0 ? TERRAIN_SIZE - z : z);
  let best = null,
    bestFar = Infinity;
  const consider = (/** @type {number} */ x, /** @type {number} */ z) => {
    const far = fromEdge(x, z);
    if (far < bestFar) {
      bestFar = far;
      best = [x, z];
    }
  };
  if (gates?.length) for (const gate of gates) consider(gate.x * tile, gate.y * tile);
  else if (streets?.length) for (const i of streets) consider(((i % 128) + 0.5) * tile, (Math.floor(i / 128) + 0.5) * tile);
  return best ?? [(town[0] + town[2]) / 2, (town[1] + town[3]) / 2];
}

/** WHERE THE ROAD CROSSES THE SEAM, in the town pixel's metres: the anchor carried square out to the hamlet's edge, kept
 *  PORT_HAMLET.corner off either corner. @param {readonly number[]} side @param {number[]} anchor */
export function hamletSeam(side, anchor) {
  const along = (/** @type {number} */ v) => Math.max(PORT_HAMLET.corner, Math.min(TERRAIN_SIZE - PORT_HAMLET.corner, v));
  if (side[0]) return [side[0] > 0 ? TERRAIN_SIZE : 0, along(anchor[1])];
  return [along(anchor[0]), side[1] < 0 ? TERRAIN_SIZE : 0];
}

/** The town's location origin (`origin`, [x, y, z] in its pixel's metres) in the hamlet's pixel's metres: the same frame,
 *  carried across the seam. @param {number[]} origin @param {readonly number[]} side */
export function hamletOrigin(origin, side) {
  const [eastOf, northOf] = sideOffset(side);
  return [origin[0] - eastOf, origin[1], origin[2] - northOf];
}

/** The tile on each side of the seam at `seam` (town pixel's metres): `[town, hamlet]`, each `row * 128 + col` of its
 *  own pixel. @param {readonly number[]} side @param {number[]} seam */
export function seamTiles(side, seam) {
  const tile = TERRAIN_SIZE / 128,
    last = 127;
  const col = Math.max(0, Math.min(last, Math.floor(seam[0] / tile))),
    row = Math.max(0, Math.min(last, Math.floor(seam[1] / tile)));
  if (side[0] > 0) return [row * 128 + last, row * 128];
  if (side[0] < 0) return [row * 128, row * 128 + last];
  if (side[1] < 0) return [last * 128 + col, col];
  return [col, last * 128 + col];
}

/** WHICH NEIGHBOUR'S PLAN STANDS: of each side's plan (`far` its yard's distance from the town's blocks, Infinity where
 *  its shore took none), the nearest, ties to the first; -1 where none took a yard; null while a side's plan is
 *  unknown. @param {ReadonlyArray<?{ far: number }>} plans */
export function hamletWinner(plans) {
  if (plans.some((plan) => !plan)) return null;
  let best = -1;
  plans.forEach((plan, k) => {
    if (/** @type {{ far: number }} */ (plan).far < Infinity && (best < 0 || /** @type {{ far: number }} */ (plan).far < /** @type {{ far: number }} */ (plans[best]).far)) best = k;
  });
  return best;
}
