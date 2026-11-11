// @ts-check
// WG2 DRAINAGE: where each cell's water goes. A priority flood from the
// region's edge and the sea (Barnes, Lehman and Mulla 2014, with an epsilon) fills every closed hollow to its spill,
// so water crosses a lake to its outlet; each cell then drains to its steepest lower neighbour on the filled ground.
// The flood's pop order runs downstream to upstream: the order every pass below walks.
import { Field, D8X, D8Y, D8L } from './field.js';
import { CellHeap } from './gridOps.js';

/** The rise a filled flat gains a cell, metres, so every filled cell has a way down. */
export const EPSILON = 0.001;

/**
 * Route a surface. `filled` is the ground with every hollow brimful (EPSILON-graded), `rcv` each cell's receiver
 * (-1 at an outlet: the region's edge or the sea), `dist` the metres to it, `order` the cells downstream first.
 * @param {Field} ground metres @param {number} cellM @param {(k: number) => boolean} [isSea]
 */
export function routeFlow(ground, cellM, isSea = () => false) {
  const { w, h: height } = ground, n = w * height, heap = new CellHeap(n);
  const filled = new Float64Array(n), seen = new Uint8Array(n), order = new Int32Array(n), rcv = new Int32Array(n).fill(-1), dist = new Float64Array(n);
  for (let k = 0; k < n; k++) {
    const i = k % w, j = (k / w) | 0;
    if (i === 0 || j === 0 || i === w - 1 || j === height - 1 || isSea(k)) { seen[k] = 1; filled[k] = ground.data[k]; heap.push(k, ground.data[k]); }
  }
  let orderCount = 0;
  while (heap.size) {
    const cell = heap.pop(), cellFill = filled[cell];
    order[orderCount++] = cell;
    const cellColumn = cell % w, cellRow = (cell / w) | 0;
    for (let direction = 0; direction < 8; direction++) {
      const i = cellColumn + D8X[direction], j = cellRow + D8Y[direction];
      if (i < 0 || j < 0 || i >= w || j >= height) continue;
      const neighbour = j * w + i;
      if (seen[neighbour]) continue;
      seen[neighbour] = 1;
      const fill = ground.data[neighbour] > cellFill + EPSILON ? ground.data[neighbour] : cellFill + EPSILON;
      filled[neighbour] = fill;
      heap.push(neighbour, fill);
    }
  }
  // the steepest way down on the filled ground (the flood's discoverer is lower, so every inner cell has one)
  for (let k = 0; k < n; k++) {
    const i = k % w, j = (k / w) | 0;
    if (i === 0 || j === 0 || i === w - 1 || j === height - 1 || isSea(k)) continue;
    let best = 0, receiver = -1, receiverDistance = 0;
    for (let direction = 0; direction < 8; direction++) {
      const neighbour = (j + D8Y[direction]) * w + i + D8X[direction], stepLength = D8L[direction] * cellM, slope = (filled[k] - filled[neighbour]) / stepLength;
      if (slope > best) { best = slope; receiver = neighbour; receiverDistance = stepLength; }
    }
    rcv[k] = receiver; dist[k] = receiverDistance;
  }
  return { filled, rcv, dist, order };
}

/** Sum `own` down the routing: each cell's total of itself and everything upstream of it. @param {{ rcv: Int32Array, order: Int32Array }} routing
 *  @param {Float64Array} own */
export function accumulate(routing, own) {
  const acc = Float64Array.from(own);
  for (let orderIndex = routing.order.length - 1; orderIndex >= 0; orderIndex--) { const k = routing.order[orderIndex], receiver = routing.rcv[k]; if (receiver >= 0) acc[receiver] += acc[k]; }
  return acc;
}

/**
 * The filled flats: each closed hollow the flood brimmed, whole - its cells, its spill (its most downstream cell; every
 * cell of a filled flat drains to it) and its greatest depth.
 * @param {{ filled: Float64Array, order: Int32Array }} routing @param {Field} ground
 * @returns {{ cells: number[], outlet: number, deep: number }[]}
 */
export function hollowsOf(routing, ground) {
  const { w, h: height } = ground, n = w * height, pos = new Int32Array(n), seen = new Uint8Array(n), out = [];
  for (let orderIndex = 0; orderIndex < n; orderIndex++) pos[routing.order[orderIndex]] = orderIndex;
  const wet = (k) => routing.filled[k] - ground.data[k] > 1e-6;
  for (let k = 0; k < n; k++) {
    if (seen[k] || !wet(k)) continue;
    const cells = [k];
    seen[k] = 1;
    let deep = 0, outlet = k;
    for (let queued = 0; queued < cells.length; queued++) {
      const cell = cells[queued], cellColumn = cell % w, cellRow = (cell / w) | 0;
      deep = Math.max(deep, routing.filled[cell] - ground.data[cell]);
      if (pos[cell] < pos[outlet]) outlet = cell;
      for (let direction = 0; direction < 8; direction++) {
        const i = cellColumn + D8X[direction], j = cellRow + D8Y[direction], neighbour = j * w + i;
        if (i < 0 || j < 0 || i >= w || j >= height || seen[neighbour] || !wet(neighbour)) continue;
        seen[neighbour] = 1; cells.push(neighbour);
      }
    }
    out.push({ cells, outlet, deep });
  }
  return out;
}
