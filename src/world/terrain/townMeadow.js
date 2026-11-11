// @ts-check
// A TOWN STANDS IN ITS MEADOW. The land's dirt and stone are a noise's patches (dirt under 0.5, stone over 0.95), and
// they ran up to a town's outline, where a patch beside its yards read as a broken-off yard or a path to nowhere. Round a
// town's ground the spreads close (terrainTiles.js tileDataAt's `meadow`): whole within TOWN_MEADOW.near tiles, none
// past TOWN_MEADOW.reach, smooth between, so a patch shrinks on its own contour and is never cut on a line. It fades to
// none over TOWN_MEADOW.edge tiles at the pixel's edge, so a neighbour's corners meet it. The beach's dirt is the land's.
import { WORLD_MAP_TILE_DIM } from './terrainTiles.js';

/** In tiles: where the meadow is whole, where it ends, and its fade at the pixel's edge. */
export const TOWN_MEADOW = Object.freeze({ near: 8, reach: 32, edge: 8 });

const smooth = (/** @type {number} */ share) => (share <= 0 ? 0 : share >= 1 ? 1 : share * share * (3 - 2 * share));

/**
 * A town's meadow at each corner of its pixel (129 a side, index x + y * 129), 0..1: `ground` the town's tiles (128 a side,
 * index x + y * 128, non-zero its own). A corner of the town's own tiles is 1; its distance to the nearest is chamfered
 * (a step 1, a diagonal SQRT2).
 * @param {ArrayLike<number>} ground @returns {Float32Array}
 */
export function townMeadowField(ground) {
  const SIDE = WORLD_MAP_TILE_DIM,
    CORNERS = SIDE + 1,
    far = new Float32Array(CORNERS * CORNERS).fill(Infinity);
  for (let y = 0; y < SIDE; y++)
    for (let x = 0; x < SIDE; x++)
      if (ground[x + y * SIDE]) for (const at of [x + y * CORNERS, x + 1 + y * CORNERS, x + (y + 1) * CORNERS, x + 1 + (y + 1) * CORNERS]) far[at] = 0;
  const DIAGONAL = Math.SQRT2;
  for (let y = 0; y < CORNERS; y++)
    for (let x = 0; x < CORNERS; x++) {
      const i = x + y * CORNERS;
      if (x > 0) far[i] = Math.min(far[i], far[i - 1] + 1);
      if (y > 0) far[i] = Math.min(far[i], far[i - CORNERS] + 1);
      if (x > 0 && y > 0) far[i] = Math.min(far[i], far[i - CORNERS - 1] + DIAGONAL);
      if (x < CORNERS - 1 && y > 0) far[i] = Math.min(far[i], far[i - CORNERS + 1] + DIAGONAL);
    }
  for (let y = CORNERS - 1; y >= 0; y--)
    for (let x = CORNERS - 1; x >= 0; x--) {
      const i = x + y * CORNERS;
      if (x < CORNERS - 1) far[i] = Math.min(far[i], far[i + 1] + 1);
      if (y < CORNERS - 1) far[i] = Math.min(far[i], far[i + CORNERS] + 1);
      if (x < CORNERS - 1 && y < CORNERS - 1) far[i] = Math.min(far[i], far[i + CORNERS + 1] + DIAGONAL);
      if (x > 0 && y < CORNERS - 1) far[i] = Math.min(far[i], far[i + CORNERS - 1] + DIAGONAL);
    }
  const { near, reach, edge } = TOWN_MEADOW,
    out = new Float32Array(CORNERS * CORNERS);
  for (let y = 0; y < CORNERS; y++)
    for (let x = 0; x < CORNERS; x++) {
      const i = x + y * CORNERS;
      out[i] = (1 - smooth((far[i] - near) / (reach - near))) * smooth(Math.min(x, y, SIDE - x, SIDE - y) / edge);
    }
  return out;
}
