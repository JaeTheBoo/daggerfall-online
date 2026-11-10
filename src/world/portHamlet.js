// @ts-check
// A HARBOUR HAMLET: a port town whose own map pixel gives its shipyard no shore (an 8 x 8 city fills its pixel, and its
// coast lies past it) stands its shipyard and lighthouse on the neighbouring pixel that holds its nearest coast, a harbour
// quarter round them, and a road from its nearest seaward gate across the seam to the quarter's plaza.
//
// This module holds the hamlet's laws that read the map alone, so the town's pixel and the hamlet's pixel each work them
// out the same: which neighbour (`hamletSide`, the sea on Daggerfall's own ground of the four pixels that share an edge
// with the town's), where the road leaves the town (`seawardAnchor`) and where it crosses the seam (`hamletSeam`), and the
// frame the hamlet is laid in (the town's location frame, carried onto the neighbour by `hamletOrigin`). Exact readings
// (sums, products, Math.sqrt): one hamlet on every client. Pure.
import { PORT_SHORE } from './portShore.js';
import { TERRAIN_SIZE, HEIGHTMAP_DIMENSION } from './terrain/terrainSampler.js';
import { isWaterHeight, sampleHeight } from './terrain/terrainTiles.js';

/** In metres: how far past the town's blocks the hamlet's shore is looked for (the shore search's own reach, unclipped by
 *  the pixel), how far from a pixel's corner the road may cross the seam, and the road's longest search on the hamlet's
 *  pixel, in tiles of cost. */
export const PORT_HAMLET = Object.freeze({
  reach: PORT_SHORE.reach,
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

/** The distance from a point to a rect [x0, z0, x1, z1] (0 inside). */
const rectDistance = (/** @type {number} */ x, /** @type {number} */ z, /** @type {number[]} */ rect) => {
  const dx = Math.max(rect[0] - x, 0, x - rect[2]),
    dz = Math.max(rect[1] - z, 0, z - rect[3]);
  return Math.sqrt(dx * dx + dz * dz);
};

/** Where the neighbour on `side` lies in the town pixel's metres (x east, z north): its south-west corner. */
export const sideOffset = (/** @type {readonly number[]} */ side) => [side[0] * TERRAIN_SIZE, -side[1] * TERRAIN_SIZE];

/**
 * THE HAMLET'S PIXEL: of the four neighbours sharing an edge with the town's pixel (px, py), the one whose own ground
 * holds the sea nearest the town's blocks - `samplesOf(x, y)` a pixel's samples on Daggerfall's own ground (the
 * kernel's classic pass, terrainSampler.js generateSamples), a sample of the sea one at or under the sea's level, as the
 * tiles read it. `town` its blocks [x0, z0, x1, z1] in its pixel's metres. Answers `{ side, far }` (`far` the sea's
 * distance from the blocks, metres), or null where no neighbour holds the sea.
 * @param {{ px: number, py: number, town: number[], samplesOf: (x: number, y: number) => ArrayLike<number> }} o
 */
export function hamletSide({ px, py, town, samplesOf }) {
  const dim = HEIGHTMAP_DIMENSION,
    step = TERRAIN_SIZE / (dim - 1);
  let best = null;
  for (const side of HAMLET_SIDES) {
    const samples = samplesOf(px + side[0], py + side[1]),
      [eastOf, northOf] = sideOffset(side);
    let far = Infinity;
    for (let x = 0; x < dim; x++)
      for (let y = 0; y < dim; y++) {
        if (!isWaterHeight(sampleHeight(samples[x * dim + y]))) continue;
        const d = rectDistance(eastOf + x * step, northOf + y * step, town);
        if (d < far) far = d;
      }
    if (far < Infinity && (!best || far < best.far)) best = { side, far };
  }
  return best;
}

/**
 * WHERE THE ROAD LEAVES THE TOWN, in its pixel's metres: the gate nearest the hamlet's edge (`gates` the town's, each
 * `{ x, y }` in its pixel's tiles, x east and y north - townGates.js townGateRoads'), else, a town with no wall, its street
 * nearest that edge (`streets`, its tiles - `row * 128 + col`), else its blocks' middle. Ties to the first.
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
