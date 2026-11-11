// @ts-check
// THE GROUND UNDER A SETTLEMENT. Its pads are drawn
// and walked as their own paving and decks; the terrain is carved to sit just under every cut pad near it, so a
// 6.4 m grid never pokes through a terrace finer than itself, and eases back to the land's own past the town. A raised
// pad leaves the land under it alone. Pure and worker-safe: the terrain worker and this thread read the same law. A
// departure from DFU's BlendLocationTerrain, which flattens a location's whole rect to one height.
import { edgeDistance, pointInRing, padAt } from './settlementGeometry.js';

/** How far under its pad's paving the carved ground stands, metres. */
export const PAD_CLEAR = 0.2;
/** How far round a cut pad its carve reaches: one terrain cell's diagonal, so no vertex beside its rim stands over it. */
export const PAD_REACH = 6.4 * Math.SQRT2;
/** The square a point holds its pads in: a terrain cell either way east and north. At a vertex it is the four quads the
 *  vertex is a corner of, so a pad any of them meets has the vertex under its paving and none of their triangles over it,
 *  and a pad none of them meets leaves the vertex to the terrace it stands beside. */
export const PAD_HOLD = 6.4;
/** How far over the sea's line ground still counts as its water (a beach, the kernel's clamped sea floor), metres: the
 *  carve and the generator read water alike. */
export const SEA_SHORE = 0.5;
/** How far past the last pad the carve eases back to the land's own, metres. */
export const GROUND_EASE = 28;

const smooth = (/** @type {number} */ fraction) => { const k = fraction < 0 ? 0 : fraction > 1 ? 1 : fraction; return k * k * (3 - 2 * k); };

/**
 * The ground a settlement asks at a point of its plan's frame: null where it leaves the land alone - off every pad, it
 * never raises ground under the sea or a river, so a quay meets its harbour's water.
 * @param {import('./settlementContract.js').Pad[]} pads @param {number} datum metres @param {number} e @param {number} n
 * @param {number} natural the land's own height there, metres @param {number} [sea] the sea's height, metres
 * @param {boolean} [wet] the point stands in a river's channel or a lake (tamrielWaters.js carvedWaterAt)
 */
export function settlementGroundAt(pads, datum, e, n, natural, sea = -Infinity, wet = false) {
  /** @type {readonly [number, number]} */ const point = [e, n];
  const on = padAt(pads, point);
  if (on && (on.base === 'raised' || on.legacy)) return null;   // A legacy core's ground is its town's own
  const asked = (/** @type {number} */ height) => (!on && (wet || natural < sea + SEA_SHORE) && height > natural ? null : height);
  let low = Infinity, near = Infinity;
  for (const pad of pads) {
    if (pad.base === 'raised' || pad.legacy) continue;
    const distance = pointInRing(point, pad.poly) ? 0 : edgeDistance(point, pad.poly);
    near = Math.min(near, distance);
    if (holds(pad, distance, e, n)) low = Math.min(low, datum + pad.y - PAD_CLEAR);
  }
  if (low < Infinity) return asked(low);
  if (near >= PAD_REACH + GROUND_EASE) return null;
  // past the reach: the nearest pad's carve eased back to the land
  let best = null, bestDistance = Infinity;
  for (const pad of pads) {
    if (pad.base === 'raised' || pad.legacy) continue;
    const distance = edgeDistance(point, pad.poly);
    if (distance < bestDistance) { bestDistance = distance; best = pad; }
  }
  const carve = datum + /** @type {import('./settlementContract.js').Pad} */ (best).y - PAD_CLEAR;
  return asked(carve + (natural - carve) * smooth((bestDistance - PAD_REACH) / GROUND_EASE));
}

/** Whether a cut pad `off` metres away holds the ground at (e, n) under its paving. @param {import('./settlementContract.js').Pad} pad */
const holds = (pad, /** @type {number} */ off, /** @type {number} */ e, /** @type {number} */ n) => off <= PAD_REACH && squareMeets(pad.poly, e, n, PAD_HOLD);

/** Whether any cut pad holds the ground at (e, n) under its paving: the carve sets it there, never eases it.
 *  @param {import('./settlementContract.js').Pad[]} pads @param {number} e @param {number} n */
export function padHoldsAt(pads, e, n) {
  /** @type {readonly [number, number]} */ const at = [e, n];
  return pads.some((pad) => pad.base !== 'raised' && !pad.legacy && holds(pad, pointInRing(at, pad.poly) ? 0 : edgeDistance(at, pad.poly), e, n));
}

/** Whether a ring meets the square of half side `half` round (e, n): a corner of either inside the other, or two edges
 *  crossing. Products and comparisons alone. @param {readonly (readonly [number, number])[]} ring */
function squareMeets(ring, e, n, half) {
  const square = [[e - half, n - half], [e + half, n - half], [e + half, n + half], [e - half, n + half]];
  if (ring.some(([east, north]) => east >= e - half && east <= e + half && north >= n - half && north <= n + half)) return true;
  if (square.some((corner) => pointInRing(/** @type {[number, number]} */ (corner), ring))) return true;
  const side = (from, to, at) => Math.sign((to[0] - from[0]) * (at[1] - from[1]) - (to[1] - from[1]) * (at[0] - from[0]));
  for (let i = 0; i < ring.length; i++) {
    const from = ring[i], to = ring[(i + 1) % ring.length];
    for (let k = 0; k < 4; k++) {
      const edgeFrom = square[k], edgeTo = square[(k + 1) % 4];
      if (side(from, to, edgeFrom) !== side(from, to, edgeTo) && side(edgeFrom, edgeTo, from) !== side(edgeFrom, edgeTo, to)) return true;
    }
  }
  return false;
}

/**
 * Carve a pixel's heights in place: `S[x * dim + y]` metres (x east from its west edge, y north from its south edge, `step`
 * metres apart); the plan's frame is the pixel's, shifted by its origin's metres. Answers how many vertices it moved.
 * @param {Float64Array|Float32Array|number[]} samples @param {number} dim @param {number} step @param {{ pads: import('./settlementContract.js').Pad[], origin: { east: number, north: number } }} plan
 * @param {number} datum @param {((e: number, n: number) => boolean)=} keep ground the carve never moves (a town's own)
 * @param {number} [sea] @param {((e: number, n: number) => boolean)|null} [wetAt] the sea's height, metres, and a river's or
 * a lake's water: off every pad, ground under either is never raised
 */
export function carveSettlementGround(samples, dim, step, plan, datum, keep = undefined, sea = -Infinity, wetAt = null) {
  let lo = [Infinity, Infinity], hi = [-Infinity, -Infinity], moved = 0;
  for (const pad of plan.pads) for (const [e, n] of pad.poly) { lo = [Math.min(lo[0], e), Math.min(lo[1], n)]; hi = [Math.max(hi[0], e), Math.max(hi[1], n)]; }
  const reach = PAD_REACH + GROUND_EASE, near = padsNear(plan.pads, reach);
  for (let x = 0; x < dim; x++) {
    const e = x * step - plan.origin.east;
    if (e < lo[0] - reach || e > hi[0] + reach) continue;
    for (let y = 0; y < dim; y++) {
      const n = y * step - plan.origin.north;
      if (n < lo[1] - reach || n > hi[1] + reach || keep?.(e, n)) continue;
      const i = x * dim + y, height = settlementGroundAt(near(e, n), datum, e, n, samples[i], sea, !!wetAt?.(e, n));
      if (height !== null && height !== samples[i]) { samples[i] = height; moved++; }
    }
  }
  return moved;
}

/** The size of padsNear's cells, metres. */
const NEAR_CELL = 32;
/**
 * The pads that can touch a point: each whose box, grown by `reach`, holds it, in the plan's own order - so the ground a
 * point asks of them is the ground it asks of every pad (a pad past its grown box is past `reach`), ties and all.
 * @param {import('./settlementContract.js').Pad[]} pads @param {number} reach @returns {(e: number, n: number) => import('./settlementContract.js').Pad[]}
 */
export function padsNear(pads, reach) {
  const cells = new Map(), none = [];
  pads.forEach((pad) => {
    let west = Infinity, east = -Infinity, south = Infinity, north = -Infinity;
    for (const [e, n] of pad.poly) { west = Math.min(west, e); east = Math.max(east, e); south = Math.min(south, n); north = Math.max(north, n); }
    for (let cellX = Math.floor((west - reach) / NEAR_CELL); cellX <= Math.floor((east + reach) / NEAR_CELL); cellX++) {
      for (let cellZ = Math.floor((south - reach) / NEAR_CELL); cellZ <= Math.floor((north + reach) / NEAR_CELL); cellZ++) {
        const key = `${cellX},${cellZ}`;
        if (!cells.has(key)) cells.set(key, []);
        cells.get(key).push(pad);
      }
    }
  });
  return (e, n) => cells.get(`${Math.floor(e / NEAR_CELL)},${Math.floor(n / NEAR_CELL)}`) ?? none;
}
