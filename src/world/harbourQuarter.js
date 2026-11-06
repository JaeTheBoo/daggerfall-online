// @ts-check
// A HARBOUR QUARTER where a port's yard (or its light) stands on a shore apart from its town (world/portShore.js): a
// square before its gate and, round the square and facing it, the quarter's buildings - market, tavern, warehouse,
// chandlery, net sheds, smokehouse, fishermen's cottages - each on free shore ground (no building, field, road, camp,
// wall or water) and never more than HARBOUR.rise over the land under it; lamps at the square's corners and along its
// way to the town, a well on the square, boats drawn up on the beach, and a paved path from each door to the square.
// Laid on the shore's grid (portShore.js shoreGrid) in the location frame. Exact readings (sums, Math.sqrt): every
// client lays one quarter. Pure.
import { siteToLocation } from './portSites.js';
import { YARD_TURNS } from './merchantYards/merchantYardSites.js';
import { PORT_SHORE, rectGap } from './portShore.js';

/** In metres: how far from its town's blocks a yard or a light stands apart (and takes a quarter); the square's middle
 *  out from the anchor's gate and its half extents across and deep; the clear ground round a building; the most a
 *  platform stands over the land; how far from the square a building is looked for and the search's step; the ground
 *  kept before a door; the way to the town kept clear either side; the lamps' step along it; the boats drawn up. */
export const HARBOUR = Object.freeze({
  apart: 30,
  square: Object.freeze({ out: 9, across: 7, deep: 5 }),
  ring: 1.4,
  rise: 2.4,
  reach: 46,
  step: 1,
  doorYard: 3,
  way: 2.5,
  lampStep: 14,
  boats: 3,
});
/** A yard's quarter and a lone light's: each building in the order it is laid, how far from the square it would stand
 *  (m), and how much it leans to the water (a metre of distance from the water costs this much). */
export const YARD_QUARTER = Object.freeze([
  ['market', 6, 0],
  ['tavern', 9, 0],
  ['warehouse', 12, 0.4],
  ['chandlery', 10, 0],
  ['netshed', 10, 0.6],
  ['netshed', 14, 0.6],
  ['smokehouse', 15, 0.5],
  ['cottage0', 20, 0],
  ['cottage1', 22, 0],
  ['cottage2', 24, 0],
  ['cottage0', 27, 0],
  ['cottage1', 30, 0],
]);
export const LIGHT_QUARTER = Object.freeze([
  ['netshed', 9, 0.6],
  ['smokehouse', 12, 0.5],
  ['cottage0', 14, 0],
  ['cottage2', 17, 0],
]);
/** Each turn's front, [x, z] (YARD_TURNS: turn 0 fronts +z, 1 +x, 2 -z, 3 -x). */
const FRONTS = Object.freeze([
  [0, 1],
  [1, 0],
  [0, -1],
  [-1, 0],
]);

/** A place's half extents in the location frame at `turn`. @param {{ hx: number, hz: number }} foot @param {number} turn */
const extentsOf = (foot, turn) => (turn % 2 ? [foot.hz, foot.hx] : [foot.hx, foot.hz]);
/** The turn whose front looks most toward the point (dx, dz) away. */
const turnToward = (/** @type {number} */ dx, /** @type {number} */ dz) => (Math.abs(dz) >= Math.abs(dx) ? (dz >= 0 ? 0 : 2) : dx >= 0 ? 1 : 3);
/** A rect of a place's own frame, [x0, z0, x1, z1], in the location frame (a turn of YARD_TURNS keeps it square to the
 *  axes). @param {any} site @param {number[]} local */
function rectOf(site, local) {
  const [firstX, firstZ] = siteToLocation(site, local[0], local[1]),
    [lastX, lastZ] = siteToLocation(site, local[2], local[3]);
  return [Math.min(firstX, lastX), Math.min(firstZ, lastZ), Math.max(firstX, lastX), Math.max(firstZ, lastZ)];
}
/** The distance from a point to a rect (0 inside). */
const toRect = (/** @type {number} */ x, /** @type {number} */ z, /** @type {number[]} */ rect) => {
  const dx = Math.max(rect[0] - x, 0, x - rect[2]),
    dz = Math.max(rect[1] - z, 0, z - rect[3]);
  return Math.sqrt(dx * dx + dz * dz);
};
/** The distance from a point to a segment. */
function toSegment(/** @type {number} */ x, /** @type {number} */ z, /** @type {number[]} */ from, /** @type {number[]} */ to) {
  const runX = to[0] - from[0],
    runZ = to[1] - from[1],
    len2 = runX * runX + runZ * runZ,
    share = len2 > 0 ? Math.max(0, Math.min(1, ((x - from[0]) * runX + (z - from[1]) * runZ) / len2)) : 0,
    dx = x - from[0] - runX * share,
    dz = z - from[1] - runZ * share;
  return Math.sqrt(dx * dx + dz * dz);
}
/** Whether two segments cross. */
function crosses(/** @type {number[]} */ a, /** @type {number[]} */ b, /** @type {number[]} */ start, /** @type {number[]} */ end) {
  const side = (/** @type {number[]} */ origin, /** @type {number[]} */ toward, /** @type {number[]} */ point) => (toward[0] - origin[0]) * (point[1] - origin[1]) - (toward[1] - origin[1]) * (point[0] - origin[0]);
  return side(a, b, start) * side(a, b, end) < 0 && side(start, end, a) * side(start, end, b) < 0;
}
/** The least distance from a rect to a segment: none where the segment enters it. */
function segmentGap(/** @type {number[]} */ rect, /** @type {number[]} */ from, /** @type {number[]} */ to) {
  if (toRect(from[0], from[1], rect) === 0 || toRect(to[0], to[1], rect) === 0) return 0;
  const corners = [
    [rect[0], rect[1]],
    [rect[2], rect[1]],
    [rect[2], rect[3]],
    [rect[0], rect[3]],
  ];
  for (let k = 0; k < 4; k++) if (crosses(from, to, corners[k], corners[(k + 1) % 4])) return 0;
  return Math.min(toRect(from[0], from[1], rect), toRect(to[0], to[1], rect), ...corners.map(([x, z]) => toSegment(x, z, from, to)));
}
/** Each grid cell's distance to the nearest wet one (m), walked out four ways from every wet cell. */
function waterField(/** @type {any} */ grid) {
  const cell = PORT_SHORE.cell,
    cols = grid.W,
    rows = grid.H,
    dist = new Float32Array(cols * rows).fill(Infinity),
    queue = new Int32Array(cols * rows);
  let head = 0,
    tail = 0;
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < cols; i++)
      if (grid.isWet(grid.x0 + (i + 0.5) * cell, grid.z0 + (j + 0.5) * cell)) {
        dist[j * cols + i] = 0;
        queue[tail++] = j * cols + i;
      }
  while (head < tail) {
    const at = queue[head++],
      i = at % cols,
      j = (at - i) / cols;
    for (const [nextCol, nextRow] of [
      [i + 1, j],
      [i - 1, j],
      [i, j + 1],
      [i, j - 1],
    ]) {
      if (nextCol < 0 || nextRow < 0 || nextCol >= cols || nextRow >= rows || dist[nextRow * cols + nextCol] !== Infinity) continue;
      dist[nextRow * cols + nextCol] = dist[at] + cell;
      queue[tail++] = nextRow * cols + nextCol;
    }
  }
  return (/** @type {number} */ x, /** @type {number} */ z) => {
    const i = Math.floor((x - grid.x0) / cell),
      j = Math.floor((z - grid.z0) / cell);
    return i >= 0 && j >= 0 && i < cols && j < rows ? dist[j * cols + i] : Infinity;
  };
}

/**
 * The quarter round `anchor` (a moved yard or light: its kind, middle, turn and its platform's rect): its square, its
 * buildings, its lamps, its well, its boats and its paths - or null where nothing fits. `grid` the shore's
 * (portShore.js shoreGrid); `others` other places' rects to keep off (the other port place); `town` its blocks' rect;
 * `gate` the anchor's gate in its frame ([x, z] past its front edge, its stair's foot); `footOf(kind)` a building's half
 * extents; `kinds` the quarter's list (YARD_QUARTER or LIGHT_QUARTER).
 * @param {{ grid: any, anchor: any, others: number[][], town: number[], gate: number[], footOf: (kind: string) => ({ hx: number, hz: number }|undefined), kinds: ReadonlyArray<any> }} o
 */
export function planHarbour({ grid, anchor, others, town, gate, footOf, kinds }) {
  const squareLaw = HARBOUR.square,
    taken = [anchor.rect, ...others];
  // the square before the gate: shifted across or out where its first spot is not free
  let square = null,
    focus = siteToLocation(anchor, gate[0], gate[1] + 4);
  for (const [shift, out] of [
    [0, 0],
    [-3, 0],
    [3, 0],
    [-6, 0],
    [6, 0],
    [0, 3],
  ]) {
    const middle = gate[1] + squareLaw.out + out;
    const rect = rectOf(anchor, [gate[0] + shift - squareLaw.across, middle - squareLaw.deep, gate[0] + shift + squareLaw.across, middle + squareLaw.deep]);
    if (grid.badIn(rect[0], rect[1], rect[2], rect[3]) !== 0 || taken.some((other) => rectGap(rect, other) < 0.5)) continue;
    square = rect;
    focus = [(rect[0] + rect[2]) / 2, (rect[1] + rect[3]) / 2];
    break;
  }
  if (square) taken.push(square);
  // the way to the town: from the square's middle to the town's nearest ground, kept clear
  const toTown = [Math.max(town[0], Math.min(town[2], focus[0])), Math.max(town[1], Math.min(town[3], focus[1]))];
  const waterAt = waterField(grid);
  const buildings = [];
  kinds.forEach(([kind, want, lean], index) => {
    const foot = footOf(kind);
    if (!foot) return;
    let best = null,
      bestScore = Infinity;
    for (let z = focus[1] - HARBOUR.reach; z <= focus[1] + HARBOUR.reach; z += HARBOUR.step)
      for (let x = focus[0] - HARBOUR.reach; x <= focus[0] + HARBOUR.reach; x += HARBOUR.step) {
        const turn = turnToward(focus[0] - x, focus[1] - z),
          front = [x + FRONTS[turn][0] * foot.hz, z + FRONTS[turn][1] * foot.hz], // its front edge's middle
          far = Math.sqrt((front[0] - focus[0]) ** 2 + (front[1] - focus[1]) ** 2);
        if (far > HARBOUR.reach || Math.abs(far - want) >= bestScore) continue; // no nearer to its want than the best
        const [halfX, halfZ] = extentsOf(foot, turn),
          rect = [x - halfX, z - halfZ, x + halfX, z + halfZ],
          ring = HARBOUR.ring;
        if (grid.badIn(rect[0] - ring, rect[1] - ring, rect[2] + ring, rect[3] + ring) !== 0) continue;
        if (taken.some((other) => rectGap(rect, other) < ring)) continue;
        if (segmentGap(rect, focus, toTown) < HARBOUR.way) continue;
        const [level, low] = grid.rangeIn(rect[0], rect[1], rect[2], rect[3]);
        if (!(level - low <= HARBOUR.rise)) continue;
        const score = Math.abs(far - want) + 2 * (level - low) + lean * Math.min(waterAt(x, z), 60);
        if (score < bestScore) {
          bestScore = score;
          best = { kind, key: index, x, z, turn, yaw: YARD_TURNS[turn], rect, level, low };
        }
      }
    if (!best) return;
    buildings.push(best);
    taken.push(best.rect);
    taken.push(rectOf(best, [-1.2, foot.hz + 0.01, 1.2, foot.hz + HARBOUR.doorYard])); // the ground before its door
  });
  if (!buildings.length) return null;
  // lamps at the square's corners and along the way to the town; a well on the square
  const lamps = [];
  const free = (/** @type {number} */ x, /** @type {number} */ z, /** @type {number} */ half) =>
    grid.badIn(x - half, z - half, x + half, z + half) === 0 && !buildings.some((b) => toRect(x, z, b.rect) < half + 0.6);
  if (square)
    for (const [x, z] of [
      [square[0] + 0.8, square[1] + 0.8],
      [square[2] - 0.8, square[1] + 0.8],
      [square[0] + 0.8, square[3] - 0.8],
      [square[2] - 0.8, square[3] - 0.8],
    ])
      if (free(x, z, 0.4)) lamps.push([x, z]);
  const wayLen = Math.sqrt((toTown[0] - focus[0]) ** 2 + (toTown[1] - focus[1]) ** 2);
  if (wayLen > 1) {
    const along = [(toTown[0] - focus[0]) / wayLen, (toTown[1] - focus[1]) / wayLen];
    for (let reach = HARBOUR.lampStep; reach < wayLen - 4 && lamps.length < 7; reach += HARBOUR.lampStep) {
      const x = focus[0] + along[0] * reach - along[1] * 1.8,
        z = focus[1] + along[1] * reach + along[0] * 1.8;
      if (free(x, z, 0.4)) lamps.push([x, z]);
    }
  }
  const well = square ? [(square[0] + square[2]) / 2 + (square[2] - square[0]) * 0.22, (square[1] + square[3]) / 2] : null;
  // boats drawn up on the beach near the square: dry, a few metres from the water, apart; their bows to the water
  const boats = [];
  const boatFoot = footOf('boat');
  if (boatFoot)
    for (let k = 0; k < HARBOUR.boats; k++) {
      let best = null,
        bestFar = Infinity;
      for (let z = focus[1] - 36; z <= focus[1] + 36; z += 2)
        for (let x = focus[0] - 36; x <= focus[0] + 36; x += 2) {
          const wet = waterAt(x, z);
          if (wet < 1.6 || wet > 5) continue;
          const far = Math.sqrt((x - focus[0]) ** 2 + (z - focus[1]) ** 2);
          if (far >= bestFar || far > 36) continue;
          if (boats.some((boat) => Math.sqrt((boat.x - x) ** 2 + (boat.z - z) ** 2) < 6)) continue;
          // its bow toward the water: the way the distance to it falls fastest
          const fall = FRONTS.map(([frontX, frontZ]) => wet - waterAt(x + frontX * 2, z + frontZ * 2));
          const turn = fall.indexOf(Math.max(...fall)),
            [halfX, halfZ] = extentsOf(boatFoot, turn),
            rect = [x - halfX, z - halfZ, x + halfX, z + halfZ];
          if (grid.badIn(rect[0], rect[1], rect[2], rect[3]) !== 0 || taken.some((other) => rectGap(rect, other) < 0.5)) continue;
          bestFar = far;
          best = { x, z, turn, yaw: YARD_TURNS[turn], rect };
        }
      if (!best) break;
      boats.push(best);
      taken.push(best.rect);
    }
  // a path from each door to the square (or its middle), where nothing else stands across it
  const paths = [];
  for (const b of buildings) {
    const foot = /** @type {{ hx: number, hz: number }} */ (footOf(b.kind)),
      door = siteToLocation(b, 0, foot.hz + 0.6),
      end = square ? [Math.max(square[0], Math.min(square[2], door[0])), Math.max(square[1], Math.min(square[3], door[1]))] : focus;
    const len = Math.sqrt((end[0] - door[0]) ** 2 + (end[1] - door[1]) ** 2);
    if (len < 0.5) continue;
    if (buildings.some((other) => other !== b && segmentGap(other.rect, door, end) < 0.6)) continue;
    paths.push([door[0], door[1], end[0], end[1]]);
  }
  return { square, focus, toTown, buildings, lamps, well, boats, paths };
}
