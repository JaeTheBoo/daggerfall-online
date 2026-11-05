// @ts-check
// WG2 EROSION (offline only: a client never runs it). Stream power with
// an implicit step (Braun and Willett 2013, n = 1): a river cuts in proportion to the square root of the rain it
// gathers and its slope, softer rock faster; what it cuts is carried down and laid where the slope can no longer carry
// it (fans and flood plains); a slope steeper than its rock can stand slides (thermal erosion). The region's edge holds
// its height. Every pass walks the drainage order, so the result is the same on any machine.
import { routeFlow, hollowsOf } from './drainage.js';
import { ROCKS } from './tables.js';
import { D8X, D8Y, D8L } from './field.js';

/** Years a step. */
export const DT = 2000;
/** The stream's erodibility for k = 1 (shale), per year, for metres of square-rooted rain-area. */
export const K_BASE = 3.2e-6;
/** The land's rise where the uplift is whole, metres a year. */
export const UPLIFT_RATE = 1.5e-4;
/** What a stream can carry, as a share of what it could cut on the same slope. */
export const SEDIMENT_CARRY = 1.2;
/** Thermal passes a step, and the share of a slope's excess moved a pass. */
export const SLIDE_PASSES = 2;
export const SLIDE_SHARE = 0.2;
/** A rock's talus (data/rocks.json, a slope's) read at a region cell's breadth: a face that stands at 50 degrees over
 *  ten metres does not over four hundred. */
export const TALUS_SCALE = 0.55;
/** The most a cell is built up a step, metres - a fan grows, it never dams its own stream in one step. */
export const LAY_MAX = 0.5;
/** The share of rain a river from beyond the region carries as water: its discharge is read back as the rain that made
 *  it, the measure the stream's power is taken in. */
export const INFLOW_RUNOFF = 0.3;

/**
 * Work a region's land. `elev` in metres (not changed); answers the worked land, the sediment the water laid on each
 * cell (metres, for the soils), what slid onto it from the slope above (`fallen`) and the depth cut from it.
 * @param {import('./field.js').Field} elev @param {import('./field.js').Field} rock @param {import('./field.js').Field} uplift
 * @param {import('./field.js').Field} precip mm a year @param {number} cellM
 * @param {{ steps?: number, k?: number, isSea?: (k: number) => boolean, inflow?: Float64Array|null }} [options] inflow: m3/s a cell from past the edge
 */
export function erode(elev, rock, uplift, precip, cellM, options = {}) {
  const steps = options.steps ?? 80, kScale = options.k ?? 1, isSea = options.isSea ?? (() => false), inflow = options.inflow ?? null;
  const { w, h: height } = elev, n = w * height, area = cellM * cellM;
  const land = Float64Array.from(elev.data), deposit = new Float64Array(n), cut = new Float64Array(n), fallen = new Float64Array(n);
  const erodibility = new Float64Array(n), talus = new Float64Array(n), rain = new Float64Array(n);
  for (let k = 0; k < n; k++) {
    const rockType = ROCKS[rock.data[k]];
    erodibility[k] = K_BASE * kScale * rockType.k;
    talus[k] = rockType.talus * TALUS_SCALE;
    rain[k] = area * (precip.data[k] / 1000) + (inflow ? (inflow[k] * 31557600) / INFLOW_RUNOFF : 0);
  }
  const edge = (k) => { const i = k % w, j = (k / w) | 0; return i === 0 || j === 0 || i === w - 1 || j === height - 1 || isSea(k); };
  const surf = { w, h: height, data: land };
  const gathered = new Float64Array(n), load = new Float64Array(n), eroded = new Float64Array(n), delta = new Float64Array(n);
  for (let step = 0; step < steps; step++) {
    const routing = routeFlow(/** @type {any} */ (surf), cellM, isSea);
    // the rain gathered, upstream first
    gathered.set(rain);
    for (let orderIndex = n - 1; orderIndex >= 0; orderIndex--) { const k = routing.order[orderIndex], receiver = routing.rcv[k]; if (receiver >= 0) gathered[receiver] += gathered[k]; }
    // the cut, downstream first: each cell solved against its receiver's new height
    for (let orderIndex = 0; orderIndex < n; orderIndex++) {
      const k = routing.order[orderIndex], receiver = routing.rcv[k];
      eroded[k] = 0;
      if (receiver < 0 || edge(k)) continue;
      const up = DT * UPLIFT_RATE * uplift.data[k];
      if (routing.filled[k] > land[k] + 1e-6) { land[k] += up; continue; }   // under a lake: no stream cuts
      const streamPower = (DT * erodibility[k] * Math.sqrt(gathered[k])) / routing.dist[k];
      const next = (land[k] + up + streamPower * land[receiver]) / (1 + streamPower);
      eroded[k] = Math.max(0, land[k] + up - next);
      land[k] = next;
    }
    // the load, upstream first: what a cell cuts joins what reaches it; past what its slope carries, it is laid down;
    // a lake keeps all it is given and lays it evenly over its floor, to its brim
    load.fill(0);
    const pools = hollowsOf(routing, /** @type {any} */ (surf)), poolOf = new Int32Array(n).fill(-1), held = new Float64Array(pools.length);
    pools.forEach((pool, i) => { for (const cell of pool.cells) poolOf[cell] = i; });
    for (let orderIndex = n - 1; orderIndex >= 0; orderIndex--) {
      const k = routing.order[orderIndex], receiver = routing.rcv[k];
      load[k] += eroded[k] * area;
      cut[k] += eroded[k];
      if (receiver < 0) continue;
      if (poolOf[k] >= 0) { held[poolOf[k]] += load[k]; load[k] = 0; continue; }
      const slope = Math.max(0, land[k] - land[receiver]) / routing.dist[k];
      const carry = SEDIMENT_CARRY * DT * erodibility[k] * Math.sqrt(gathered[k]) * slope * area;
      if (load[k] > carry) {
        const lay = Math.min((load[k] - carry) * 0.5 / area, LAY_MAX);
        land[k] += lay; deposit[k] += lay; load[k] -= lay * area;
      }
      load[receiver] += load[k];
    }
    pools.forEach((pool, i) => {
      const lay = held[i] / (pool.cells.length * area);
      for (const cell of pool.cells) { const add = Math.min(lay, routing.filled[cell] - land[cell]); land[cell] += add; deposit[cell] += add; }
    });
    // the slides: a slope past its rock's talus gives a share of its excess to the cell below (both read before either moves)
    for (let pass = 0; pass < SLIDE_PASSES; pass++) {
      delta.fill(0);
      for (let k = 0; k < n; k++) {
        if (edge(k)) continue;
        const i = k % w, j = (k / w) | 0;
        for (let direction = 0; direction < 8; direction++) {
          const neighbour = (j + D8Y[direction]) * w + i + D8X[direction], stepLength = D8L[direction] * cellM, drop = land[k] - land[neighbour], excess = drop - talus[k] * stepLength;
          if (excess > 0) { const moved = SLIDE_SHARE * excess / 8; delta[k] -= moved; delta[neighbour] += moved; }
        }
      }
      for (let k = 0; k < n; k++) if (!edge(k)) { land[k] += delta[k]; if (delta[k] > 0) fallen[k] += delta[k]; }
    }
  }
  const out = elev.like(), dep = elev.like(), cutF = elev.like(), fell = elev.like();
  out.data.set(land); dep.data.set(deposit); cutF.data.set(cut); fell.data.set(fallen);
  return { elev: out, deposit: dep, cut: cutF, fallen: fell };
}
