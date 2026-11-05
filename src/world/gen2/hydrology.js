// WG2 HYDROLOGY: rivers, lakes, falls, wetlands and the water table from
// the worked land and the climate. Rain less what the warmth takes runs down the drainage; a closed hollow fills to
// where its evaporation meets its inflow - brimful and spilling in a wet land, a terminal lake or a salt flat in a
// dry one. A river's surface never rises downstream (each cell's is at most every donor's), and its bed sits under it.
import { Field, D8X, D8Y } from './field.js';
import { routeFlow, hollowsOf } from './drainage.js';
import { clampExact } from './exact.js';
import { riverWidth, riverDepth, riverCourse } from './riverLaw.js';

export { riverWidth, riverDepth, riverCourse };

/** Seconds a year. */
const YEAR_S = 31557600;
/** Least discharge a river carries, m3/s. */
export const RIVER_Q = 0.25;
/** A hollow deeper than this holds water, metres. */
export const LAKE_DEPTH = 1.5;
/** A hollow smaller than this many cells is the ground's own roughness, not a basin. */
export const HOLLOW_CELLS = 4;
/** A drop along a river this tall over a cell at this slope is a fall; a smaller steep drop is rapids. */
export const FALL_DROP = 6;
export const FALL_SLOPE = 0.1;
export const RAPIDS_DROP = 2;
/** The share of a dry river's water lost a kilometre (to sand and air) where the rain is under DRY_MM. */
export const DRY_LOSS = 0.02;
export const DRY_MM = 400;
/** A flood plain reaches this many world pixels from its river along the drainage. */
export const FLOOD_CELLS = 3;
/** A channel drains at least this many square kilometres (a wet land does not cut a channel in every hollow). */
export const RIVER_KM2 = 20;

/** Water flags a cell carries (the `water` field). */
export const WATER_KIND = Object.freeze({ river: 1, lake: 2, wetland: 4, floodplain: 8, spring: 16, playa: 32, fall: 64 });

/** Evaporation from open water and the land's own (potential), metres a year, from the mean air. @param {number} temperature */
export const evaporation = (temperature) => clampExact(0.35 + 0.075 * temperature, 0.2, 2.6);
/** The rain that runs off, metres a year, for rain `p` and the warmth's evaporation `e` (both metres a year): p^3 / (p^2 +
 *  e^2) - a dry land sheds a few hundredths of its storms, a wet one most of its rain (Budyko's shape, exact). */
export const runoff = (rain, e) => (rain * rain * rain) / (rain * rain + e * e);

/**
 * @param {import('./geology.js').RegionSpec} spec @param {Field} elev worked land, metres @param {ReturnType<import('./climate.js').climate>} air
 * @param {number} cellM @param {{ isSea?: (k: number) => boolean, inflow?: Float64Array, wet?: Field, forced?: Uint8Array }} [options]
 *   inflow: m3/s entering each cell from upstream past the region; wet: the province's share of flat land that holds water;
 *   forced: cells a designer drew a river through (a river whatever it carries)
 */
export function hydrology(spec, elev, air, cellM, options = {}) {
  const { w, h: height } = elev, n = w * height, area = cellM * cellM, isSea = options.isSea ?? (() => false);
  const routing = routeFlow(elev, cellM, isSea);
  // the water each cell gives: the rain that runs off, springs, and what flows in past the region's edge
  const own = new Float64Array(n);
  for (let k = 0; k < n; k++) own[k] = (runoff(air.precip.data[k] / 1000, evaporation(air.temp.data[k])) * area) / YEAR_S + (options.inflow?.[k] ?? 0);
  const springs = [];
  for (const spring of spec.springs ?? []) {
    const k = cellIndex(elev, spring.x, spring.y);
    if (k >= 0) { own[k] += spring.flow; springs.push({ ...spring, cell: k }); }
  }
  // the hollows that hold water: deeper than LAKE_DEPTH and wider than the ground's roughness; inside one the water runs
  // down the real ground to its floor and the lake is one node of the network (basinNet), so no river crosses the flood's
  // flat in a straight line
  const hollows = hollowsOf(routing, elev).filter((hollow) => hollow.deep > LAKE_DEPTH && hollow.cells.length >= HOLLOW_CELLS);
  const net = basinNet(routing, elev, hollows, cellM), nodes = net.rcv.length, up = net.up;
  // the water down the network, upstream first: a dry land's rivers lose water; a hollow's balance is struck at its node
  const flow = new Float64Array(nodes), lakeId = new Field(w, height, elev.frame, Uint16Array), lakes = [], lakeOf = new Int32Array(hollows.length);
  flow.set(own);
  for (const k of up) {
    const receiver = net.rcv[k];
    if (k >= n) {
      const hollow = hollows[k - n], evap = evaporation(air.temp.data[hollow.outlet]);
      const inflowYr = flow[k] * YEAR_S, cells = hollow.cells.slice().sort((a, b) => elev.data[a] - elev.data[b] || a - b);
      const full = cells.length * area * evap;
      let level, kept;
      if (inflowYr >= full) { level = routing.filled[hollow.outlet]; kept = cells.filter((cell) => elev.data[cell] < level); flow[k] = (inflowYr - full) / YEAR_S; }
      else {
        const nWet = Math.floor(inflowYr / (area * evap));
        kept = cells.slice(0, nWet);
        level = nWet ? Math.min(routing.filled[hollow.outlet], elev.data[cells[Math.min(nWet, cells.length - 1)]]) : elev.data[cells[0]];
        flow[k] = 0;
      }
      const dry = kept.length === 0, terminal = flow[k] === 0;
      const lake = { id: lakes.length + 1, level, cells: kept.length, hollow: cells.length, inflow: inflowYr / YEAR_S, outflow: flow[k],
        kind: dry ? 'playa' : terminal ? 'terminal' : kept.length * area < 4e5 ? 'pond' : 'lake', x: 0, y: 0, floor: elev.data[cells[0]] };
      const at = kept.length ? kept : [cells[0]];
      let sumX = 0, sumY = 0;
      for (const cell of at) { lakeId.data[cell] = lake.id; sumX += cell % w; sumY += (cell / w) | 0; }
      lake.x = elev.x0 + (sumX / at.length + 0.5) / elev.res; lake.y = elev.y0 + (sumY / at.length + 0.5) / elev.res;
      lakes.push(lake);
      lakeOf[k - n] = lake.id;
    }
    if (receiver < 0) continue;
    const rain = k < n ? air.precip.data[k] : DRY_MM, dry = rain < DRY_MM ? DRY_LOSS * (net.dist[k] / 1000) * (1 - rain / DRY_MM) : 0;
    flow[receiver] += flow[k] * (1 - dry);
  }
  // the rivers' cells, and each one's surface: at most every river cell that drains to it, at most its own ground
  const water = new Field(w, height, elev.frame, Uint8Array), surface = new Float64Array(nodes).fill(Infinity), order = new Uint8Array(nodes);
  const cellsKm2 = area / 1e6, drained = new Float64Array(nodes).fill(cellsKm2);
  for (const k of up) { const receiver = net.rcv[k]; if (receiver >= 0) drained[receiver] += drained[k]; }
  const forced = options.forced ?? null;
  const isRiver = (k) => k < n && !lakeId.data[k] && ((flow[k] >= RIVER_Q && drained[k] >= RIVER_KM2) || (!!forced && forced[k] === 1 && flow[k] > 0));
  for (const k of up) {
    if (k >= n) continue;
    if (lakeId.data[k]) water.data[k] |= lakes[lakeId.data[k] - 1].kind === 'playa' ? WATER_KIND.playa : WATER_KIND.lake;
    if (!isRiver(k)) continue;
    water.data[k] |= WATER_KIND.river;
    surface[k] = Math.min(surface[k], elev.data[k]);
    if (!order[k]) order[k] = 1;
    const receiver = net.rcv[k];
    if (receiver >= 0 && receiver < n) {
      surface[receiver] = Math.min(surface[receiver], surface[k]);
      order[receiver] = order[receiver] === order[k] ? order[k] + 1 : Math.max(order[receiver], order[k]);
    }
  }
  for (const spring of springs) water.data[spring.cell] |= WATER_KIND.spring;
  const rivers = traceRivers(elev, net, flow, surface, order, isRiver, lakeId, lakeOf);
  const falls = [];
  for (let k = 0; k < n; k++) {
    const receiver = net.rcv[k];
    if (!(water.data[k] & WATER_KIND.river) || receiver < 0 || receiver >= n || !(surface[receiver] < Infinity)) continue;
    const drop = surface[k] - surface[receiver], slope = drop / net.dist[k];
    if (drop >= FALL_DROP && slope >= FALL_SLOPE) { water.data[k] |= WATER_KIND.fall; falls.push({ x: betweenX(elev, k, receiver), y: betweenY(elev, k, receiver), drop, q: flow[k], kind: 'fall' }); }
    else if (drop >= RAPIDS_DROP && slope >= FALL_SLOPE * 0.3) falls.push({ x: betweenX(elev, k, receiver), y: betweenY(elev, k, receiver), drop, q: flow[k], kind: 'rapids' });
  }
  // the valley floor under a river stands at its water (the channel itself is carved by the vector river)
  const carved = elev.clone();
  for (let k = 0; k < n; k++) if (water.data[k] & WATER_KIND.river) carved.data[k] = Math.min(carved.data[k], surface[k] + 0.5);
  // height above the nearest water down the network, and that water's depth (for the flood plain), downstream first
  const hand = elev.like(), chanH = new Float64Array(nodes), chanD = new Float64Array(nodes), chanN = new Int32Array(nodes);
  for (let orderIndex = up.length - 1; orderIndex >= 0; orderIndex--) {
    const k = up[orderIndex], receiver = net.rcv[k], cellLake = k < n ? lakeId.data[k] : 0;
    if (k >= n) { chanH[k] = lakes[lakeOf[k - n] - 1].level; chanD[k] = 0; chanN[k] = 0; continue; }
    if (water.data[k] & WATER_KIND.river) { chanH[k] = surface[k]; chanD[k] = riverDepth(flow[k]); chanN[k] = 0; }
    else if (cellLake) { chanH[k] = lakes[cellLake - 1].level; chanD[k] = 0; chanN[k] = 0; }
    else if (receiver >= 0) { chanH[k] = chanH[receiver]; chanD[k] = chanD[receiver]; chanN[k] = chanN[receiver] + 1; }
    else { chanH[k] = carved.data[k]; chanD[k] = 0; chanN[k] = 0; }
    hand.data[k] = Math.max(0, carved.data[k] - chanH[k]);
  }
  const table = elev.like(), discharge = elev.like();
  for (let k = 0; k < n; k++) {
    discharge.data[k] = flow[k];
    const rain = air.precip.data[k], slope = slopeAtCell(carved, k, cellM), wet = options.wet?.data[k] ?? 0.2;
    const flood = chanD[k] > 0 && chanN[k] <= FLOOD_CELLS * elev.res && hand.data[k] <= 1 + 2 * chanD[k] && slope < 0.04 && !(water.data[k] & (WATER_KIND.river | WATER_KIND.lake));
    if (flood) water.data[k] |= WATER_KIND.floodplain;
    const soggy = slope < 0.025 && !(water.data[k] & WATER_KIND.lake) && (hand.data[k] < 1.2 * (0.5 + wet) * (rain / 600) || (wet >= 0.5 && hand.data[k] < 3 * wet));
    if (soggy && rain > 500) water.data[k] |= WATER_KIND.wetland;
    table.data[k] = water.data[k] & (WATER_KIND.wetland | WATER_KIND.lake | WATER_KIND.river) ? 0 : clampExact(hand.data[k] * (rain < DRY_MM ? 1 : 0.55), 0, 80);
  }
  return { elev: carved, water, lakeId, lakes, rivers, falls, springs, discharge, hand, table, surface: surface };
}

/** The cell a world point falls in, -1 outside. @param {Field} field */
function cellIndex(field, x, y) {
  if (!field.covers(x, y)) return -1;
  const [i, j] = field.cellOf(x, y);
  return j * field.w + i;
}
const betweenX = (field, a, b) => field.x0 + ((a % field.w) + (b % field.w) + 1) / (2 * field.res);
const betweenY = (field, a, b) => field.y0 + (((a / field.w) | 0) + ((b / field.w) | 0) + 1) / (2 * field.res);
function slopeAtCell(field, k, cellM) {
  const i = k % field.w, j = (k / field.w) | 0;
  const slopeX = (field.get(i + 1, j) - field.get(i - 1, j)) / (2 * cellM), slopeY = (field.get(i, j + 1) - field.get(i, j - 1)) / (2 * cellM);
  return Math.sqrt(slopeX * slopeX + slopeY * slopeY);
}

/**
 * The rivers as courses: from each source (a river cell no river cell drains into) down to where it ends - another
 * river (a junction), a lake, the region's edge or the sand. Each point: world pixel x, y, discharge q, width, depth
 * and surface s (metres); a course's surface never rises. Chaikin-smoothed twice, its ends kept.
 */
function traceRivers(elev, net, flow, surface, order, isRiver, lakeId, lakeOf) {
  const { w } = elev, n = w * elev.h, fed = new Uint8Array(n), taken = new Int32Array(n).fill(-1), rivers = [];
  for (let k = 0; k < n; k++) { const receiver = net.rcv[k]; if (receiver >= 0 && receiver < n && isRiver(k) && isRiver(receiver)) fed[receiver] = 1; }
  // sources upstream first, so a longer stem is traced before the tributaries that join it
  for (const src of net.up) {
    if (!isRiver(src) || fed[src]) continue;
    const cells = [];
    let k = src, into = 'edge';
    for (;;) {
      if (taken[k] >= 0) { into = `river:${taken[k]}`; cells.push(k); break; }
      cells.push(k);
      taken[k] = rivers.length + 1;
      const receiver = net.rcv[k];
      if (receiver < 0) { into = 'edge'; break; }
      if (receiver >= n) { into = `lake:${lakeOf[receiver - n]}`; break; }
      if (lakeId.data[receiver]) { into = `lake:${lakeId.data[receiver]}`; cells.push(receiver); break; }
      if (!isRiver(receiver)) { into = 'sink'; break; }
      k = receiver;
    }
    const raw = cells.map((cell) => ({ x: elev.x0 + ((cell % w) + 0.5) / elev.res, y: elev.y0 + (((cell / w) | 0) + 0.5) / elev.res, q: flow[cell], s: surface[cell] < Infinity ? surface[cell] : elev.data[cell] }));
    for (let i = 1; i < raw.length; i++) raw[i].s = Math.min(raw[i].s, raw[i - 1].s);
    rivers.push({ id: rivers.length + 1, order: order[cells[cells.length - 1]] || 1, into, raw, pts: riverCourse(raw), length: cells.length });
  }
  return rivers;
}

/**
 * THE BASIN NETWORK: the flood's receivers, but inside each hollow that holds water the real ground's steepest lower
 * neighbour in the same hollow, a hollow's floor cells draining to its lake node (index n + i), and the node to the
 * spill's receiver. Strictly downhill inside, the flood's order outside: no cycle. `up` is every node upstream first
 * (Kahn's order, ties by index), `dist` the metres to each receiver (0 into a lake node).
 * @param {{ rcv: Int32Array, dist: Float64Array }} routing @param {Field} elev @param {{ cells: number[], outlet: number }[]} hollows @param {number} cellM
 */
export function basinNet(routing, elev, hollows, cellM) {
  const { w, h: height } = elev, n = w * height, nodes = n + hollows.length, rcv = new Int32Array(nodes), dist = new Float64Array(nodes), home = new Int32Array(n).fill(-1);
  rcv.set(routing.rcv); dist.set(routing.dist);
  hollows.forEach((hollow, i) => { for (const cell of hollow.cells) home[cell] = i; });
  hollows.forEach((hollow, i) => {
    for (const cell of hollow.cells) {
      const cellColumn = cell % w, cellRow = (cell / w) | 0;
      let best = 0, receiver = n + i, receiverDistance = 0;
      for (let direction = 0; direction < 8; direction++) {
        const a = cellColumn + D8X[direction], b = cellRow + D8Y[direction];
        if (a < 0 || b < 0 || a >= w || b >= height) continue;
        const neighbour = b * w + a, stepLength = (direction & 1 ? Math.SQRT2 : 1) * cellM, slope = (elev.data[cell] - elev.data[neighbour]) / stepLength;
        if (home[neighbour] === i && slope > best) { best = slope; receiver = neighbour; receiverDistance = stepLength; }
      }
      rcv[cell] = receiver; dist[cell] = receiverDistance;
    }
    rcv[n + i] = routing.rcv[hollow.outlet]; dist[n + i] = routing.dist[hollow.outlet];
  });
  const indeg = new Int32Array(nodes), up = new Int32Array(nodes);
  for (let k = 0; k < nodes; k++) if (rcv[k] >= 0) indeg[rcv[k]]++;
  let head = 0, tail = 0;
  for (let k = 0; k < nodes; k++) if (!indeg[k]) up[tail++] = k;
  while (head < tail) { const k = up[head++], receiver = rcv[k]; if (receiver >= 0 && --indeg[receiver] === 0) up[tail++] = receiver; }
  if (tail !== nodes) throw new Error(`wg2: the basin network has a cycle (${nodes - tail} nodes)`);
  return { rcv, dist, up, n };
}
