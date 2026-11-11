// @ts-check
// A LANE LEADS SOMEWHERE. A town's outline cuts its blocks' ground, and a block's lane that ran on to the block's edge
// was left ending in the grass at the outline. Before the land is marched, each lane that reaches the town's edge with
// no water beyond is walked in from its end, a layer of tiles at a time, and taken up while it stays one lane. It stops
// a layer short of a fork, at a yard wider than TOWN_LANE.wide, or beside a house, a model, a flat or a field
// (townGates.js townWayBlocks), so a lane to a door or between two fields stays. Its tiles go back to the land, whose
// march (townEdge.js) rounds the lane's new end.
import { groundKindsOf, GROUND_KIND } from './groundEdge.js';
import { convertTile } from './terrainSurface.js';
import { WORLD_MAP_TILE_DIM, GROUND_RECORD_LIMIT, WATER, DIRT } from './terrainTiles.js';
import { ROAD_RECORDS } from '../road/roadEdge.js';

/** In tiles: the widest a layer of a lane may be (a lane, its flanks and a diagonal's step), the most layers taken, how
 *  near a lane taken up the lanes it touched must still meet, how long a lane into a yard must be to be one, and how
 *  near a house, a model, a flat or a field keeps a lane (a path round a house stays). */
export const TOWN_LANE = Object.freeze({ wide: 5, most: 48, near: 3, long: 4, by: 2 });

const SIDE = WORLD_MAP_TILE_DIM,
  CORNERS = SIDE + 1;
const STEPS = Object.freeze([
  [1, 0],
  [-1, 0],
  [0, 1],
  [0, -1],
]);

/** Whether a stamped raw tile is a path's: whole dirt, the paving, or a transition with dirt at a corner. @param {number} raw */
export function laneTile(raw) {
  if (!raw || raw === 0xff || (raw & 0x3f) >= GROUND_RECORD_LIMIT) return false;
  if ((raw & 0x3f) === DIRT || ROAD_RECORDS.includes(raw & 0x3f)) return true;
  const kinds = groundKindsOf(convertTile(raw));
  return !!kinds && (kinds.a === GROUND_KIND.dirt || kinds.b === GROUND_KIND.dirt);
}

/** How many pieces a set of tiles makes, eight ways joined. @param {number[]} tiles */
function pieces(tiles) {
  const left = new Set(tiles);
  let n = 0;
  for (const start of tiles) {
    if (!left.delete(start)) continue;
    n++;
    const stack = [start];
    while (stack.length) {
      const i = /** @type {number} */ (stack.pop()),
        x = i % SIDE,
        y = (i - x) / SIDE;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const j = x + dx + (y + dy) * SIDE;
          if (left.delete(j)) stack.push(j);
        }
    }
  }
  return n;
}

/**
 * The lanes to nowhere taken up, in place: `tilemap` the stamped raw tiles (0 the land's), `tileData` the land's corners
 * (CORNERS a side), `mask` the town's ground (null: every stamped tile), `blocks` its houses, models, flats and fields
 * (townWayBlocks, non-zero). Answers how many tiles went back to the land.
 * @param {Uint8Array} tilemap @param {Uint8Array} tileData @param {?Uint8Array} mask @param {Uint8Array} blocks
 */
export function takeUpLanes(tilemap, tileData, mask, blocks) {
  const own = (/** @type {number} */ i) => !!tilemap[i] && (!mask || !!mask[i]);
  const lane = (/** @type {number} */ i) => own(i) && laneTile(tilemap[i]);
  const beside = (/** @type {number} */ i) => {
    const x = i % SIDE,
      y = (i - x) / SIDE;
    const reach = TOWN_LANE.by;
    for (let dy = -reach; dy <= reach; dy++)
      for (let dx = -reach; dx <= reach; dx++) {
        const nextX = x + dx,
          nextY = y + dy;
        if (nextX >= 0 && nextY >= 0 && nextX < SIDE && nextY < SIDE && blocks[nextX + nextY * SIDE]) return true;
      }
    return false;
  };
  const wet = (/** @type {number} */ x, /** @type {number} */ y) =>
    [x + y * CORNERS, x + 1 + y * CORNERS, x + (y + 1) * CORNERS, x + 1 + (y + 1) * CORNERS].some((at) => tileData[at] === WATER);
  // a lane's end: one of its tiles beside the land, the land there dry
  const ends = [];
  for (let y = 0; y < SIDE; y++)
    for (let x = 0; x < SIDE; x++) {
      const i = x + y * SIDE;
      if (!lane(i)) continue;
      for (const [dx, dy] of STEPS) {
        const nextX = x + dx,
          nextY = y + dy;
        if (nextX < 0 || nextY < 0 || nextX >= SIDE || nextY >= SIDE || tilemap[nextX + nextY * SIDE] || wet(nextX, nextY)) continue;
        ends.push(i);
        break;
      }
    }
  const taken = new Set();
  const next = (/** @type {number[]} */ layer, /** @type {Set<number>} */ walked) => {
    const out = [];
    for (const i of layer) {
      const x = i % SIDE,
        y = (i - x) / SIDE;
      for (const [dx, dy] of STEPS) {
        const nextX = x + dx,
          nextY = y + dy,
          j = nextX + nextY * SIDE;
        if (nextX < 0 || nextY < 0 || nextX >= SIDE || nextY >= SIDE || walked.has(j) || taken.has(j) || !lane(j)) continue;
        walked.add(j);
        out.push(j);
      }
    }
    return out;
  };
  // whether taking `tiles` would part the lanes left about them: those it touches must still meet, four ways, within
  // TOWN_LANE.near of it - a dead end's do at its fork, a loop's corner's only the long way round
  const splits = (/** @type {number[]} */ tiles) => {
    const gone = new Set(tiles),
      rim = new Set();
    let x0 = SIDE,
      y0 = SIDE,
      x1 = 0,
      y1 = 0;
    for (const i of tiles) {
      const x = i % SIDE,
        y = (i - x) / SIDE;
      x0 = Math.min(x0, x);
      y0 = Math.min(y0, y);
      x1 = Math.max(x1, x);
      y1 = Math.max(y1, y);
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const nextX = x + dx,
            nextY = y + dy,
            j = nextX + nextY * SIDE;
          if (nextX >= 0 && nextY >= 0 && nextX < SIDE && nextY < SIDE && !gone.has(j) && !taken.has(j) && lane(j)) rim.add(j);
        }
    }
    if (rim.size < 2) return false;
    const reach = TOWN_LANE.near,
      [first] = rim,
      reached = new Set([first]),
      stack = [first];
    let found = 1;
    while (stack.length && found < rim.size) {
      const i = /** @type {number} */ (stack.pop()),
        x = i % SIDE,
        y = (i - x) / SIDE;
      for (const [dx, dy] of STEPS) {
        const nextX = x + dx,
          nextY = y + dy,
          j = nextX + nextY * SIDE;
        if (nextX < x0 - reach || nextY < y0 - reach || nextX > x1 + reach || nextY > y1 + reach || nextX < 0 || nextY < 0 || nextX >= SIDE || nextY >= SIDE) continue;
        if (reached.has(j) || gone.has(j) || taken.has(j) || !lane(j)) continue;
        reached.add(j);
        if (rim.has(j)) found++;
        stack.push(j);
      }
    }
    return found < rim.size;
  };
  // each end walked in on its own: a lane's tip walks back along it; from a tile of its side the walk forks or widens at
  // once, and is left
  for (const end of ends) {
    if (taken.has(end) || beside(end)) continue;
    const walked = new Set([end]),
      take = [end];
    let layer = next([end], walked);
    // a lane keeps the width its first two layers set: a yard's corner widens at every step
    const second = next(layer, new Set(walked)),
      width = Math.min(Math.max(layer.length, second.length) + 1, TOWN_LANE.wide);
    let layers = 0,
      widens = false;
    for (let k = 0; k < TOWN_LANE.most && layer.length; k++) {
      if (layer.some(beside) || pieces(layer) > 1) break;
      if (layer.length > width) {
        widens = true;
        break;
      }
      // a layer is taken only while the lane past it is still one lane: a fork's own tiles stay
      const ahead = next(layer, new Set(walked));
      if (ahead.length && pieces(ahead) > 1) break;
      if (ahead.length > width) {
        widens = true;
        break;
      }
      take.push(...layer);
      layers++;
      layer = next(layer, walked);
    }
    // a lane that opens into a yard is one only past TOWN_LANE.long layers: short of it, a yard's own corner
    if (!layers || (widens && layers < TOWN_LANE.long) || splits(take)) continue;
    for (const i of take) taken.add(i);
  }
  for (const i of taken) tilemap[i] = 0;
  return taken.size;
}
