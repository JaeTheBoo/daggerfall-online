// @ts-check
// A ROAD RUNS ON INTO ITS TOWN. The painters stop a road at the first tile a place stamped, most often a block's grass a
// few tiles short of its streets, so a road ended in a field at its edge. Here each road or track that reaches a place
// with stamped ground (a town, a manor, a temple, a tavern) is laid on, by the cheapest way round its houses, to its own
// nearest street or yard, so every road in meets them and a road through the pixel runs through the town by them. Run on
// the raw tilemap (x + y * 128, before the squares run), after the painters and the gates' roads. Pure and worker-safe.
import { gateWay, GATE_BLOCK, GATE_ROAD } from './gateRoads.js';
import { ROAD_RECORDS } from './roadEdge.js';
import { TILE } from './roadPainter.js';
import { WATER_MASK_TABLE } from '../water/waterCorners.js';
import { convertTile } from '../terrain/terrainSurface.js';

const SIDE = 128, CORNERS = 129;
/** A step's cost on the open ground round a town's outline, a step on its ground one: thrice, so a way hops a few tiles
 *  of it to an opening near its end and never walks round the town; and how far a way reaches, past a village's trees. */
export const WAY_IN = Object.freeze({ margin: 3, reach: 60 });
const NEAR = Object.freeze([[1, 0], [-1, 0], [0, 1], [0, -1], [1, 1], [1, -1], [-1, 1], [-1, -1]]);

/** Whether a laid tile is water or a river's: never a way's (an unlaid one, a track's mark, is the land's).
 *  @param {Uint8Array} tilemap @param {number} i */
const wet = (tilemap, i) => tilemap[i] !== 0 && (tilemap[i] === 0xff || !!WATER_MASK_TABLE[convertTile(tilemap[i])]);

/**
 * Lay each road's and track's way into its pixel's town, in place, `blocked` the town's (townGates.js townWayBlocks: a
 * house or a wall never crossed). A painted run in the town's `rect` touching none of its streets (its stamped paving or
 * dirt) is laid on from its nearest end, over its tiles and its open margin, never water (`tileData`'s corners): a road
 * in paving two tiles wide, a track in dirt. Answers how many ways it laid. @param {Uint8Array} tilemap
 * @param {Uint8Array} paths @param {Uint8Array} blocked @param {{ xMin: number, xMax: number, yMin: number, yMax: number, mask?: ?Uint8Array, ring?: ?Uint8Array }} rect
 * @param {Uint8Array} tileData 129 x 129 corner kinds
 */
export function layWaysIn(tilemap, paths, blocked, rect, tileData) {
  const inRect = (/** @type {number} */ i) => { const x = i % SIDE, y = (i - x) / SIDE; return x >= rect.xMin && x <= rect.xMax && y >= rect.yMin && y <= rect.yMax; };
  // the town's ground: its rect, its outline's ground (`mask`, which may run past the rect) and the band round it (`ring`)
  const within = (/** @type {number} */ i) => inRect(i) || !!rect.mask?.[i] || !!rect.ring?.[i];
  const paving = (/** @type {number} */ i) => ROAD_RECORDS.includes(tilemap[i] & 0x3f) && tilemap[i] !== 0xff;
  const town = (/** @type {number} */ i) => tilemap[i] !== 0 && !paths[i] && !wet(tilemap, i) && within(i);
  const street = (/** @type {number} */ i) => town(i) && (paving(i) || (tilemap[i] & 0x3f) === TILE.dirt);
  const arm = (/** @type {number} */ i) => !!paths[i] && !wet(tilemap, i);
  const bare = (/** @type {number} */ i) => { const x = i % SIDE, corner = x + ((i - x) / SIDE) * CORNERS; return tilemap[i] === 0 && !paths[i] && within(i) && !!tileData[corner] && !!tileData[corner + 1] && !!tileData[corner + CORNERS] && !!tileData[corner + CORNERS + 1]; };
  const near = (/** @type {number} */ i, /** @type {(j: number) => boolean} */ test) => {
    const x = i % SIDE, y = (i - x) / SIDE;
    return NEAR.some(([dx, dy]) => x + dx >= 0 && y + dy >= 0 && x + dx < SIDE && y + dy < SIDE && test(x + dx + (y + dy) * SIDE));
  };
  const open = (/** @type {number} */ i) => (blocked[i] === GATE_BLOCK.hard ? Infinity : bare(i) ? (rect.mask?.[i] ? 1 : WAY_IN.margin) : !town(i) ? Infinity : blocked[i] === GATE_BLOCK.soft ? GATE_ROAD.flat : paving(i) ? GATE_ROAD.paved : 1);
  const seen = new Uint8Array(SIDE * SIDE);
  let laid = 0;
  for (let start = 0; start < SIDE * SIDE; start++) {
    if (seen[start] || !arm(start)) continue;
    // one painted run: its tiles, whether it is a road, and the ends of it that touch the town
    const run = [start], ends = [];
    seen[start] = 1;
    let roads = 0, joined = false;
    for (let k = 0; k < run.length; k++) {
      const i = run[k], x = i % SIDE, y = (i - x) / SIDE;
      if (paving(i)) roads++;
      if (near(i, street)) joined = true;
      else if (within(i) && near(i, (/** @type {number} */ j) => town(j) || bare(j))) ends.push(i);   // on the town's ground, by its tiles or its open margin
      for (const [dx, dy] of NEAR) {
        const j = x + dx + (y + dy) * SIDE;
        if (x + dx >= 0 && y + dy >= 0 && x + dx < SIDE && y + dy < SIDE && !seen[j] && arm(j)) { seen[j] = 1; run.push(j); }
      }
    }
    if (joined || !ends.length) continue;
    const best = gateWay(ends, open, street, WAY_IN.reach);   // the cheapest from any end: one search, not one an end
    if (!best) continue;
    const road = roads * 2 >= run.length, lay = (/** @type {number} */ i) => { tilemap[i] = road ? TILE.road : TILE.dirt; paths[i] = 1; };
    const steps = best.slice(1, -1);
    for (const i of steps) lay(i);
    // a road two tiles wide, as the painter lays its arms: each step's right-hand neighbour, and on a diagonal step the
    // corner it cuts on that side, so the band is whole and not two chains touching at corners; never under a flat or model
    const widen = (/** @type {number} */ x, /** @type {number} */ y) => { const j = x + y * SIDE; if (x >= 0 && y >= 0 && x < SIDE && y < SIDE && open(j) < Infinity && blocked[j] !== GATE_BLOCK.soft && !paving(j) && !street(j)) lay(j); };
    if (road) for (let k = 0; k + 1 < best.length - 1; k++) {
      const fromX = best[k] % SIDE, fromY = (best[k] - fromX) / SIDE, toX = best[k + 1] % SIDE, toY = (best[k + 1] - toX) / SIDE, dx = toX - fromX, dy = toY - fromY;
      if (dx && dy) widen(dx * dy > 0 ? fromX + dx : fromX, dx * dy > 0 ? fromY : fromY + dy);
      widen(toX + dy, toY - dx);
    }
    laid++;
  }
  return laid;
}
