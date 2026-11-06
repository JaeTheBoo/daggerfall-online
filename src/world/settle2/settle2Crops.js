// @ts-check
// A WORLD 2.0 TOWN'S CROPS. Each of its fields (gen2/settle/settlementGen.js, stage G: a strip beside a track, `size`
// [along its track, across it] metres, `dir` its track's way) is sown on a square lattice in its own frame, a plant every
// CROP_SOW.spacing metres, each nudged up to CROP_SOW.noise by a hash of its town, field and place, so a field stands the
// same every visit and on every client. No plant stands on water or on one of the town's roads. The plant is a marker
// here: the climate and the season pick it when the block's flats are read (world/flatFields.js sownPlant).
import { hash32 } from '../blockHash.js';
import { TERRAIN_SIZE } from '../terrain/terrainSampler.js';

const PIXEL_M = TERRAIN_SIZE;
/** In metres: a plant every `spacing` (the RMB Resource Pack's crop batches' gridDensity at its default CropDensity),
 *  each nudged up to `noise`; the bare edge a field keeps; how far a plant keeps off a road's edge. */
export const CROP_SOW = Object.freeze({ spacing: 4, noise: 0.5, edge: 1.5, road: 1.5 });

/** A hash's share in [-1, 1). */
const nudge = (/** @type {number} */ hashed) => (hashed / 4294967296) * 2 - 1;
/** The squared distance from (x, y) to the segment a-b (any one frame). */
function toSegment2(/** @type {number} */ x, /** @type {number} */ y, /** @type {number[]} */ a, /** @type {number[]} */ b) {
  const runX = b[0] - a[0],
    runY = b[1] - a[1],
    len2 = runX * runX + runY * runY,
    share = len2 > 0 ? Math.max(0, Math.min(1, ((x - a[0]) * runX + (y - a[1]) * runY) / len2)) : 0,
    dx = x - a[0] - runX * share,
    dy = y - a[1] - runY * share;
  return dx * dx + dy * dy;
}

/**
 * A town's plants: each `[x, y]` in world pixels, field by field and row by row. `wet(x, y)` whether the region holds
 * water there.
 * @param {{ ordinal: number, features: any[], roads: any[] }} town @param {(x: number, y: number) => any} wet
 * @returns {number[][]}
 */
export function townPlants(town, wet) {
  const out = [],
    roads = town.roads.filter((road) => road.kind !== 'boardwalk');
  town.features.forEach((field, index) => {
    if (field.kind !== 'field') return;
    const [dirX, dirY] = field.dir ?? [1, 0],
      acrossX = -dirY,
      acrossY = dirX;
    const counts = field.size.map((/** @type {number} */ side) => Math.max(0, Math.floor((side - 2 * CROP_SOW.edge) / CROP_SOW.spacing) + 1));
    for (let row = 0; row < counts[1]; row++)
      for (let col = 0; col < counts[0]; col++) {
        const along = (col - (counts[0] - 1) / 2) * CROP_SOW.spacing + nudge(hash32(town.ordinal, index, row, col, 1)) * CROP_SOW.noise,
          across = (row - (counts[1] - 1) / 2) * CROP_SOW.spacing + nudge(hash32(town.ordinal, index, row, col, 2)) * CROP_SOW.noise;
        const x = field.at[0] + (dirX * along + acrossX * across) / PIXEL_M,
          y = field.at[1] + (dirY * along + acrossY * across) / PIXEL_M;
        if (wet(x, y)) continue;
        if (roads.some((road) => onRoad(road, x, y))) continue;
        out.push([x, y]);
      }
  });
  return out;
}

/** Whether (x, y) (world pixels) stands within CROP_SOW.road of a road's edge. */
function onRoad(/** @type {any} */ road, /** @type {number} */ x, /** @type {number} */ y) {
  const reach = (road.width / 2 + CROP_SOW.road) / PIXEL_M,
    reach2 = reach * reach;
  for (let i = 0; i + 1 < road.pts.length; i++) if (toSegment2(x, y, road.pts[i], road.pts[i + 1]) < reach2) return true;
  return false;
}
