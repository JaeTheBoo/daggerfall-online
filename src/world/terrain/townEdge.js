// @ts-check
// A TOWN'S GROUND MEETS THE LAND BY THE LAND'S OWN MARCH. A town's tiles are stamped whole within its outline, and the
// land round them is marched from its corners; a stamped dirt tile beside a marched grass one met it on a hard square
// edge, so a town's ground stood out as a staircase where the land's own dirt patches are round. Before the land is
// marched, each corner a stamped tile owns takes the kind that tile wears there (a whole tile its kind at all four, a
// transition its own corners'), so the land's tiles beside it march into the town's ground through the transitions,
// and the ground's edge blend (groundEdge.js) rounds them. Water is never written: a shore stays the sea's.
import { groundKindsOf, GROUND_KIND } from './groundEdge.js';
import { convertTile } from './terrainSurface.js';
import { WORLD_MAP_TILE_DIM, GROUND_RECORD_LIMIT } from './terrainTiles.js';

const SIDE = WORLD_MAP_TILE_DIM,
  CORNERS = SIDE + 1;
/** A whole tile's kind by its record: dirt, grass, stone. */
const WHOLE = new Map([
  [1, GROUND_KIND.dirt],
  [2, GROUND_KIND.grass],
  [3, GROUND_KIND.stone],
]);

/**
 * The land's corners under a town's stamped tiles given the kinds those tiles wear, in place. `tileData` the land's
 * corners (CORNERS a side), `tilemap` the stamped raw tiles (0 where the land is to be marched), `mask` the town's
 * ground (null: every stamped tile). Answers how many corners it moved.
 * @param {Uint8Array} tileData @param {Uint8Array} tilemap @param {?Uint8Array} mask
 */
export function townEdgeCorners(tileData, tilemap, mask) {
  let moved = 0;
  const set = (/** @type {number} */ at, /** @type {number} */ kind) => {
    if (tileData[at] === GROUND_KIND.water || tileData[at] === kind) return;
    tileData[at] = kind;
    moved++;
  };
  for (let y = 0; y < SIDE; y++)
    for (let x = 0; x < SIDE; x++) {
      const i = y * SIDE + x,
        raw = tilemap[i];
      if (raw === 0 || raw === 0xff || (mask && !mask[i]) || (raw & 0x3f) >= GROUND_RECORD_LIMIT) continue;
      // only a tile beside the land shapes it: a corner no marched tile reads moves nothing
      if (![[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]].some(([dx, dy]) => x + dx >= 0 && y + dy >= 0 && x + dx < SIDE && y + dy < SIDE && tilemap[(y + dy) * SIDE + x + dx] === 0)) continue;
      const corner = y * CORNERS + x,
        whole = WHOLE.get(raw & 0x3f);
      if (whole !== undefined) {
        for (const at of [corner, corner + 1, corner + CORNERS, corner + CORNERS + 1]) set(at, whole);
        continue;
      }
      const kinds = groundKindsOf(convertTile(raw));
      if (!kinds || kinds.a === GROUND_KIND.water || kinds.b === GROUND_KIND.water) continue;
      [corner, corner + 1, corner + CORNERS, corner + CORNERS + 1].forEach((at, k) => set(at, kinds.mask & (1 << k) ? kinds.b : kinds.a));
    }
  return moved;
}
