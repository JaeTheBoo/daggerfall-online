// @ts-check
// A JUNGLE TRAIL RUNS ON INTO ITS TOWN. A trail is worn up to a town's clearing (natureCleared: its outline and the tiles
// round it, which its trees keep off) and no further, so it ended in the grass. Each trail that ends at a clearing is
// laid on from its tip as a way in is (road/waysIn.js): one dirt tile wide, across the clearing and through the town's
// ground to its nearest street, road or way in - round its houses, never through a model, a flat or a field's crops,
// never round the town's outside, never over water. Its tiles join the pixel's paths, as the trail's do. Run after the
// trails are painted (jungleTrails.js paintJungleTrails), before the squares. Pure and worker-safe.
import { gateWay, GATE_ROAD } from '../road/gateRoads.js';
import { WAY_IN } from '../road/waysIn.js';
import { ROAD_RECORDS } from '../road/roadEdge.js';
import { TILE } from '../road/roadPainter.js';
import { WATER_MASK_TABLE } from '../water/waterCorners.js';
import { convertTile } from '../terrain/terrainSurface.js';
import { natureCleared, NATURE_CLEARANCE } from '../terrain/terrainNature.js';
import { DIRT, WATER } from '../terrain/terrainTiles.js';

/** A trail's way in: how far it reaches (a way in's); how near a cleared tile a trail's tile is its tip (a trail's last
 *  tile can stand a tile short of the clearing, the tile between it and the clearing half the trail's art); and how far
 *  from its tip it may cross bare ground outside the town's outline (the clearing's width and two), so it crosses to the
 *  town and never runs round it. */
export const TRAIL_IN = Object.freeze({ reach: WAY_IN.reach, tip: 2, cross: NATURE_CLEARANCE + 2 });

const SIDE = 128,
  CORNERS = 129;
const NEAR = Object.freeze([
  [1, 0],
  [-1, 0],
  [0, 1],
  [0, -1],
  [1, 1],
  [1, -1],
  [-1, 1],
  [-1, -1],
]);

/** Lay each jungle trail on into its pixel's town, in place: a trail's tiles are the paths `before` (the paths before
 * the trails were painted) did not hold, `blocked` the town's (townGates.js townWayBlocks: a house, a wall, a model, a
 * flat or a field's crops, none crossed). On the town's tiles the way is dirt; on the land's it is worn into the
 * corners, as the trail is. A trail no street, road or way in is within TRAIL_IN.reach of stays. Answers those laid in.
 * @param {Uint8Array} tilemap @param {Uint8Array} paths @param {Uint8Array} before @param {Uint8Array} blocked
 * @param {{ xMin: number, xMax: number, yMin: number, yMax: number, shape?: ?Uint8Array, mask?: ?Uint8Array }} rect
 * @param {Uint8Array} tileData 129 x 129 */
export function layTrailsIn(tilemap, paths, before, blocked, rect, tileData) {
  if (!rect.shape) return 0;
  const ground = rect.mask ?? rect.shape;
  const cleared = new Uint8Array(SIDE * SIDE);
  for (let i = 0; i < SIDE * SIDE; i++) cleared[i] = natureCleared(rect, i % SIDE, Math.floor(i / SIDE)) ? 1 : 0;
  const laidIn = new Uint8Array(SIDE * SIDE); // the ways laid here, which are no trail's
  const trail = (/** @type {number} */ i) => !!paths[i] && !before[i] && !laidIn[i];
  const landCorners = (/** @type {number} */ i) => {
    const x = i % SIDE,
      corner = x + ((i - x) / SIDE) * CORNERS;
    return (
      tileData[corner] !== WATER &&
      tileData[corner + 1] !== WATER &&
      tileData[corner + CORNERS] !== WATER &&
      tileData[corner + CORNERS + 1] !== WATER
    );
  };
  // a tile laid by a painter or a town and no water's: the town's ground, or a road
  const dry = (/** @type {number} */ i) =>
    tilemap[i] === 0 ? landCorners(i) : tilemap[i] !== 0xff && !WATER_MASK_TABLE[convertTile(tilemap[i])];
  const paving = (/** @type {number} */ i) => tilemap[i] !== 0xff && ROAD_RECORDS.includes(tilemap[i] & 0x3f);
  // a road or a way in on the town's ground or its clearing
  const road = (/** @type {number} */ i) => !!paths[i] && !trail(i) && dry(i) && (!!cleared[i] || !!ground[i]);
  /** Whether a tile within `reach` tiles of `i` (each way) is one `test` says. */
  const near = (/** @type {number} */ i, /** @type {number} */ reach, /** @type {(j: number) => boolean} */ test) => {
    const x = i % SIDE,
      y = (i - x) / SIDE;
    for (let dy = -reach; dy <= reach; dy++)
      for (let dx = -reach; dx <= reach; dx++)
        if (x + dx >= 0 && y + dy >= 0 && x + dx < SIDE && y + dy < SIDE && test(x + dx + (y + dy) * SIDE)) return true;
    return false;
  };
  const around = (/** @type {number} */ i, /** @type {(j: number) => void} */ each) => {
    const x = i % SIDE,
      y = (i - x) / SIDE;
    for (const [dx, dy] of NEAR)
      if (x + dx >= 0 && y + dy >= 0 && x + dx < SIDE && y + dy < SIDE) each(x + dx + (y + dy) * SIDE);
  };
  // the town's streets: each patch of its paving and dirt of WAY_IN.street tiles or more, as a way in's
  const street = new Uint8Array(SIDE * SIDE),
    seen = new Uint8Array(SIDE * SIDE);
  const streetTile = (/** @type {number} */ i) =>
    !!ground[i] && !paths[i] && tilemap[i] !== 0 && dry(i) && (paving(i) || (tilemap[i] & 0x3f) === TILE.dirt);
  for (let first = 0; first < SIDE * SIDE; first++) {
    if (seen[first] || !streetTile(first)) continue;
    const tiles = [first];
    seen[first] = 1;
    for (let k = 0; k < tiles.length; k++)
      around(tiles[k], (j) => {
        if (!seen[j] && streetTile(j)) {
          seen[j] = 1;
          tiles.push(j);
        }
      });
    if (tiles.length >= WAY_IN.street) for (const i of tiles) street[i] = 1;
  }
  const goal = (/** @type {number} */ i) => !!street[i] || road(i);
  // bare ground outside the outline is crossed near the trail's own tip alone
  const approach = new Uint32Array(SIDE * SIDE);
  let stamp = 0;
  // a way in's law (waysIn.js): the town's ground at 1, its paving at GATE_ROAD.paved, its outline's bare ground at
  // WAY_IN.outline and the bare ground about the trail's tip at WAY_IN.margin; the trail itself walked; any other road,
  // and water, never
  const cost = (/** @type {number} */ i) => {
    if (blocked[i]) return Infinity;
    if (goal(i)) return GATE_ROAD.paved;
    if (trail(i)) return 1;
    if (paths[i] || !dry(i)) return Infinity;
    if (tilemap[i] !== 0) return !ground[i] ? Infinity : paving(i) ? GATE_ROAD.paved : 1;
    if (ground[i]) return WAY_IN.outline;
    return approach[i] === stamp ? WAY_IN.margin : Infinity;
  };
  const worn = new Uint8Array(CORNERS * CORNERS);
  const wear = (/** @type {number} */ i) => {
    if (paths[i]) return; // the trail's own
    paths[i] = 1;
    laidIn[i] = 1;
    if (tilemap[i] !== 0) {
      tilemap[i] = TILE.dirt;
      return;
    }
    const x = i % SIDE,
      corner = x + ((i - x) / SIDE) * CORNERS;
    for (const k of [corner, corner + 1, corner + CORNERS, corner + CORNERS + 1]) {
      tileData[k] = DIRT;
      worn[k] = 1;
    }
  };
  // each trail's piece that ends at the clearing, from its tips (its tiles within TRAIL_IN.tip of a cleared tile), in
  // tile order
  const piece = new Uint8Array(SIDE * SIDE);
  let laid = 0;
  for (let first = 0; first < SIDE * SIDE; first++) {
    if (piece[first] || !trail(first)) continue;
    const tiles = [first];
    piece[first] = 1;
    for (let k = 0; k < tiles.length; k++)
      around(tiles[k], (j) => {
        if (!piece[j] && trail(j)) {
          piece[j] = 1;
          tiles.push(j);
        }
      });
    const tips = tiles.filter((i) => near(i, TRAIL_IN.tip, (j) => !!cleared[j]));
    if (!tips.length) continue;
    stamp++;
    for (const tip of tips) {
      const x = tip % SIDE,
        y = (tip - x) / SIDE;
      for (let dy = -TRAIL_IN.cross; dy <= TRAIL_IN.cross; dy++)
        for (let dx = -TRAIL_IN.cross; dx <= TRAIL_IN.cross; dx++)
          if (x + dx >= 0 && y + dy >= 0 && x + dx < SIDE && y + dy < SIDE) approach[x + dx + (y + dy) * SIDE] = stamp;
    }
    const way = gateWay(tips, cost, goal, TRAIL_IN.reach);
    if (!way) continue;
    for (const i of way.slice(1, -1)) wear(i);
    laid++;
  }
  // a trail's nearest street can be a patch apart from the town's roads: the parts the ways came into are joined, as a
  // way in's are (road/waysIn.js joinParts), so the town's ways in are one road through it
  if (laid) joinParts();
  // a land tile two of whose corners the way wore is half dirt by its art and more: the paths', as a trail's is
  for (let i = 0; i < SIDE * SIDE; i++) {
    if (paths[i] || tilemap[i] !== 0) continue;
    const x = i % SIDE,
      corner = x + ((i - x) / SIDE) * CORNERS;
    if (worn[corner] + worn[corner + 1] + worn[corner + CORNERS] + worn[corner + CORNERS + 1] >= 2) {
      paths[i] = 1;
      laidIn[i] = 1;
    }
  }
  return laid;

  /** The town's parts a road or a laid trail came into (each 8-connected patch of its streets, roads and ways on its
   *  ground or clearing), joined nearest first within WAY_IN.join, one dirt tile wide by a way in's law: from the
   *  first, then from each part none reached, so two that can meet always do. A street is walked, never repainted; the
   *  bare ground past the outline is no join's. */
  function joinParts() {
    const joinable = (/** @type {number} */ i) =>
      !!street[i] || (!!paths[i] && !trail(i) && dry(i) && (!!cleared[i] || !!ground[i]));
    const part = new Int32Array(SIDE * SIDE).fill(-1);
    /** @type {number[][]} */
    const parts = [];
    const loose = new Uint8Array(SIDE * SIDE);
    for (let first = 0; first < SIDE * SIDE; first++) {
      if (part[first] >= 0 || loose[first] || !joinable(first)) continue;
      const tiles = [first];
      loose[first] = 1;
      for (let k = 0; k < tiles.length; k++)
        around(tiles[k], (j) => {
          if (!loose[j] && joinable(j)) {
            loose[j] = 1;
            tiles.push(j);
          }
        });
      if (!tiles.some(road)) continue; // a patch no way came into is left as it lies
      for (const i of tiles) part[i] = parts.length;
      parts.push(tiles);
    }
    const joinCost = (/** @type {number} */ i) => {
      if (joinable(i)) return blocked[i] ? Infinity : GATE_ROAD.paved;
      if (blocked[i] || paths[i] || !dry(i)) return Infinity;
      if (tilemap[i] !== 0) return ground[i] && paving(i) ? GATE_ROAD.paved : ground[i] ? 1 : Infinity;
      return ground[i] ? WAY_IN.outline : Infinity;
    };
    const held = new Set();
    const goal = (/** @type {number} */ i) => part[i] >= 0 && !held.has(part[i]);
    const next = (/** @type {number[]} */ grown) =>
      held.size < parts.length ? gateWay(grown, joinCost, goal, WAY_IN.join) : null;
    for (let seed = 0; seed + 1 < parts.length && held.size < parts.length; seed++) {
      if (held.has(seed)) continue;
      held.add(seed);
      const grown = [...parts[seed]];
      for (let way = next(grown); way; way = next(grown)) {
        const to = part[way[way.length - 1]];
        for (const i of way.slice(1, -1)) if (!street[i]) wear(i);
        held.add(to);
        grown.push(...way, ...parts[to]);
      }
    }
  }
}
