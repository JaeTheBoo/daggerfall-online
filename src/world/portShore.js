// @ts-check
// A PORT'S PLACES AT THE WATER. A port town's shipyard and lighthouse stand on its free ground nearest the sea
// (world/portSites.js); where its blocks stand back from the shore, that is a field. Each place not at the water is
// looked for again within PORT_SHORE.reach of the blocks, on ground no building, field, yard, road, wall or camp holds:
// the SHIPYARD on the shore, its back to the sea and its slipway's foot in the water; the LIGHTHOUSE on the coast's most
// open point, its back to the open water, apart from the yard. Each stands down to the water's edge on a stone PLATFORM
// at the highest ground under it (world/portPlatform.js), never PORT_SHORE.rise over the lowest. A place the shore cannot
// take is marked dry: no yard or light stands on dry ground. Exact readings (sums, Math.sqrt): one spot on every client.
// Pure.
import { PORT_FOOT, siteToLocation } from './portSites.js';
import { NAV_CELL } from './city/cityNavigation.js';
import { YARD_TURNS } from './merchantYards/merchantYardSites.js';

/** In metres: how far past the town's blocks the shore is looked for, the grid it is read on and the candidates' step,
 *  the most a platform stands over the land under it, the clear ring round a place (the yard's seaward side aside), how
 *  far apart the light keeps from the yard, how far round the light reads the sea, how far a place already "at the
 *  water" may stand back from it, and the yard's slipway (its x in the yard's frame, the points out from its back it reads
 *  the water at and how many of them must be wet). */
export const PORT_SHORE = Object.freeze({
  reach: 180,
  cell: 1.6,
  step: 2,
  rise: 3.6,
  clear: 2,
  apart: 30,
  open: 44,
  rays: 24,
  openLeast: 8,
  atSea: 10,
  slip: Object.freeze({ x: -5.2, out: Object.freeze([1.6, 3.2, 4.8, 6.4, 8, 9.6]), wet: 3 }),
});

/**
 * @typedef {{ height: (x: number, z: number) => number, wet: (x: number, z: number) => boolean, sea: number,
 *   closed: (x: number, z: number) => boolean, town: number[], held?: ?((x: number, z: number) => boolean),
 *   bounds: number[] }} ShoreLand the land in the location frame: `height` the ground's y, `wet` water, `sea` the sea's
 *   top, `closed` a point nothing may stand on (a road, a wall, a camp), `town` its blocks [x0, z0, x1, z1], `held`
 *   whether a point in them is the town's (a building, a field, a yard; none: all of it), `bounds` the ground looked in
 */

/** The land's grid: each cell's ground, whether it is wet, and whether nothing may stand on it (water, held, closed). */
export function shoreGrid(/** @type {ShoreLand} */ land) {
  const cellM = PORT_SHORE.cell,
    [x0, z0, x1, z1] = land.bounds,
    cols = Math.max(1, Math.floor((x1 - x0) / cellM)),
    rows = Math.max(1, Math.floor((z1 - z0) / cellM));
  const height = new Float32Array(cols * rows),
    wet = new Uint8Array(cols * rows),
    bad = new Uint8Array(cols * rows);
  const [tx0, tz0, tx1, tz1] = land.town;
  for (let j = 0; j < rows; j++)
    for (let i = 0; i < cols; i++) {
      const x = x0 + (i + 0.5) * cellM,
        z = z0 + (j + 0.5) * cellM,
        k = j * cols + i,
        ground = land.height(x, z);
      height[k] = Number.isFinite(ground) ? ground : NaN;
      wet[k] = Number.isFinite(ground) && (land.wet(x, z) || ground < land.sea) ? 1 : 0;
      const inTown = x >= tx0 && x <= tx1 && z >= tz0 && z <= tz1;
      bad[k] = !Number.isFinite(ground) || wet[k] || (inTown && (land.held ? land.held(x, z) : true)) || land.closed(x, z) ? 1 : 0;
    }
  // summed-area tables of the cells nothing may stand on and of the wet ones
  const summed = (/** @type {Uint8Array} */ field) => {
    const table = new Int32Array((cols + 1) * (rows + 1));
    for (let j = 0; j < rows; j++)
      for (let i = 0; i < cols; i++) table[(j + 1) * (cols + 1) + i + 1] = field[j * cols + i] + table[j * (cols + 1) + i + 1] + table[(j + 1) * (cols + 1) + i] - table[j * (cols + 1) + i];
    return table;
  };
  const sat = summed(bad),
    wetSat = summed(wet);
  const cellOf = (/** @type {number} */ x, /** @type {number} */ z) => [Math.floor((x - x0) / cellM), Math.floor((z - z0) / cellM)];
  /** How many cells of the rect (location metres) nothing may stand on - the rect's cells off the grid count. */
  const badIn = (/** @type {number} */ fromX, /** @type {number} */ fromZ, /** @type {number} */ toX, /** @type {number} */ toZ) => {
    const [col0, row0] = cellOf(fromX, fromZ),
      [col1, row1] = cellOf(toX, toZ);
    if (col0 < 0 || row0 < 0 || col1 >= cols || row1 >= rows) return Infinity;
    return sat[(row1 + 1) * (cols + 1) + col1 + 1] - sat[row0 * (cols + 1) + col1 + 1] - sat[(row1 + 1) * (cols + 1) + col0] + sat[row0 * (cols + 1) + col0];
  };
  /** How many of the rect's cells are wet - none off the grid, as isWet answers there. */
  const wetIn = (/** @type {number} */ fromX, /** @type {number} */ fromZ, /** @type {number} */ toX, /** @type {number} */ toZ) => {
    const [first0, first1] = cellOf(fromX, fromZ),
      [last0, last1] = cellOf(toX, toZ),
      col0 = Math.max(0, first0),
      row0 = Math.max(0, first1),
      col1 = Math.min(cols - 1, last0),
      row1 = Math.min(rows - 1, last1);
    if (col0 > col1 || row0 > row1) return 0;
    return wetSat[(row1 + 1) * (cols + 1) + col1 + 1] - wetSat[row0 * (cols + 1) + col1 + 1] - wetSat[(row1 + 1) * (cols + 1) + col0] + wetSat[row0 * (cols + 1) + col0];
  };
  /** The highest and lowest ground over the rect. */
  const rangeIn = (/** @type {number} */ fromX, /** @type {number} */ fromZ, /** @type {number} */ toX, /** @type {number} */ toZ) => {
    const [col0, row0] = cellOf(fromX, fromZ),
      [col1, row1] = cellOf(toX, toZ);
    let hi = -Infinity,
      lo = Infinity;
    for (let j = row0; j <= row1; j++)
      for (let i = col0; i <= col1; i++) {
        const ground = height[j * cols + i];
        if (ground > hi) hi = ground;
        if (ground < lo) lo = ground;
      }
    return [hi, lo];
  };
  const at = (/** @type {Uint8Array} */ field, /** @type {number} */ x, /** @type {number} */ z) => {
    const [i, j] = cellOf(x, z);
    return i >= 0 && j >= 0 && i < cols && j < rows ? field[j * cols + i] === 1 : false;
  };
  return { W: cols, H: rows, x0, z0, badIn, rangeIn, wetIn, isWet: (/** @type {number} */ x, /** @type {number} */ z) => at(wet, x, z) };
}

/** A place's half extents in the location frame at `turn` (its width along x at turns 0 and 2). */
const extents = (/** @type {string} */ kind, /** @type {number} */ turn) => {
  const foot = PORT_FOOT[/** @type {'shipyard'|'lighthouse'} */ (kind)];
  return turn % 2 ? [foot.hz, foot.hx] : [foot.hx, foot.hz];
};
/** The distance from a point to a rect [x0, z0, x1, z1] (0 inside). */
const rectDistance = (/** @type {number} */ x, /** @type {number} */ z, /** @type {number[]} */ rect) => {
  const dx = Math.max(rect[0] - x, 0, x - rect[2]),
    dz = Math.max(rect[1] - z, 0, z - rect[3]);
  return Math.sqrt(dx * dx + dz * dz);
};
/** The gap between two rects [x0, z0, x1, z1] (0 where they meet). */
export const rectGap = (/** @type {number[]} */ a, /** @type {number[]} */ b) => {
  const dx = Math.max(b[0] - a[2], 0, a[0] - b[2]),
    dz = Math.max(b[1] - a[3], 0, a[1] - b[3]);
  return Math.sqrt(dx * dx + dz * dz);
};

/** Whether a site already stands at the water: open water within PORT_SHORE.atSea behind the middle of its back. */
export function standsAtSea(/** @type {any} */ site, /** @type {(x: number, z: number) => boolean} */ wet) {
  const foot = PORT_FOOT[site.kind];
  if (!foot) return false;
  for (let back = 0; back <= PORT_SHORE.atSea; back += PORT_SHORE.cell) {
    const [x, z] = siteToLocation(site, 0, -foot.hz - back);
    if (wet(x, z)) return true;
  }
  return false;
}

/** The candidate's record: its middle, its turn and yaw, its footprint's rect and cells, and its platform's height. */
function candidate(/** @type {string} */ kind, /** @type {number} */ x, /** @type {number} */ z, /** @type {number} */ turn, /** @type {number} */ level, /** @type {number} */ low) {
  const [halfX, halfZ] = extents(kind, turn);
  const spanX = Math.ceil((2 * halfX) / NAV_CELL - 1e-9),
    spanZ = Math.ceil((2 * halfZ) / NAV_CELL - 1e-9);
  return { kind, x, z, turn, yaw: YARD_TURNS[turn], nx: spanX, nz: spanZ, gx: Math.round((x - halfX) / NAV_CELL), gy: Math.round((z - halfZ) / NAV_CELL), rect: [x - halfX, z - halfZ, x + halfX, z + halfZ], level, low };
}

/** Which side of a rect [x0, z0, x1, z1] a place's back is on, by its turn (YARD_TURNS: turn 0 fronts +z, 1 +x, 2 -z,
 *  3 -x). */
const BACK_SIDE = Object.freeze([1, 0, 3, 2]);

/** The way a place's back faces, [x, z] per turn: the front's opposite. */
const BACK_WAY = Object.freeze([Object.freeze([0, -1]), Object.freeze([-1, 0]), Object.freeze([0, 1]), Object.freeze([1, 0])]);

/** The yard on the shore: the best candidate, or null. `old` the town ground's site (its distance a small pull). */
function shipyardOnShore(/** @type {ReturnType<typeof shoreGrid>} */ grid, /** @type {ShoreLand} */ land, /** @type {any} */ old) {
  const shore = PORT_SHORE,
    foot = PORT_FOOT.shipyard;
  let best = null,
    bestScore = Infinity;
  for (let turn = 0; turn < 4; turn++) {
    const [halfX, halfZ] = extents('shipyard', turn),
      origin = { kind: 'shipyard', x: 0, z: 0, yaw: YARD_TURNS[turn] };
    // the slipway's head and its run out, off the yard's middle: a quarter turn's offsets, the same at every spot
    const head = siteToLocation(origin, shore.slip.x, -foot.hz + 1),
      outs = shore.slip.out.map((out) => siteToLocation(origin, shore.slip.x, -foot.hz - out));
    for (let z = grid.z0 + halfZ + shore.clear; z <= grid.z0 + grid.H * shore.cell - halfZ - shore.clear; z += shore.step)
      for (let x = grid.x0 + halfX + shore.clear; x <= grid.x0 + grid.W * shore.cell - halfX - shore.clear; x += shore.step) {
        // the slipway's head on land and its foot in the water
        if (grid.isWet(x + head[0], z + head[1])) continue;
        let wet = 0;
        for (const [outX, outZ] of outs) if (grid.isWet(x + outX, z + outZ)) wet++;
        if (wet < shore.slip.wet) continue;
        const ring = [x - halfX - shore.clear, z - halfZ - shore.clear, x + halfX + shore.clear, z + halfZ + shore.clear];
        ring[BACK_SIDE[turn]] += turn === 0 || turn === 1 ? shore.clear : -shore.clear; // its back stands at the water
        if (grid.badIn(ring[0], ring[1], ring[2], ring[3]) !== 0) continue;
        const [level, low] = grid.rangeIn(x - halfX, z - halfZ, x + halfX, z + halfZ);
        if (!(level - low <= shore.rise)) continue;
        const offX = old ? x - old.x : 0,
          offZ = old ? z - old.z : 0;
        const score = rectDistance(x, z, land.town) + 3 * (level - low) + 0.05 * Math.sqrt(offX * offX + offZ * offZ);
        if (score < bestScore) {
          bestScore = score;
          best = candidate('shipyard', x, z, turn, level, low);
        }
      }
  }
  return best;
}

/** The cosines of 0, 15, ... 90 degrees by square roots alone, exact on every engine (Math.sin and Math.cos are not). */
const COS_15 = Object.freeze([1, (Math.sqrt(6) + Math.sqrt(2)) / 4, Math.sqrt(3) / 2, Math.SQRT1_2, 0.5, (Math.sqrt(6) - Math.sqrt(2)) / 4, 0]);
/** PORT_SHORE.rays bearings (a share of 24), each [x, z] a unit's way out: the k-th 15 degrees round from +z through +x. */
const RAY_WAYS = Object.freeze(
  Array.from({ length: PORT_SHORE.rays }, (_, k) => {
    const step = (k * 24) / PORT_SHORE.rays,
      quarter = Math.floor(step / 6),
      sin = COS_15[6 - (step % 6)],
      cos = COS_15[step % 6];
    return Object.freeze([[sin, cos, -sin, -cos][quarter], [cos, -sin, -cos, sin][quarter]]);
  }),
);
/** How many of PORT_SHORE.rays bearings from (x, z) meet the water within PORT_SHORE.open - none where the bearing
 *  `back` ([x, z]) does not: a light's back stands to the water. */
function openness(/** @type {ReturnType<typeof shoreGrid>} */ grid, /** @type {number} */ x, /** @type {number} */ z, /** @type {readonly number[]} */ back) {
  const shore = PORT_SHORE;
  let count = 0;
  const meets = (/** @type {number} */ dx, /** @type {number} */ dz) => {
    for (let reach = shore.cell * 2; reach <= shore.open; reach += shore.cell * 2) if (grid.isWet(x + dx * reach, z + dz * reach)) return true;
    return false;
  };
  if (!meets(back[0], back[1])) return 0;
  for (const [dx, dz] of RAY_WAYS) if (meets(dx, dz)) count++;
  return count;
}

/** The light on the coast: the best candidate apart from the yard's rect (`yard`, or null), or null. */
function lighthouseOnShore(/** @type {ReturnType<typeof shoreGrid>} */ grid, /** @type {ShoreLand} */ land, /** @type {?number[]} */ yard) {
  const shore = PORT_SHORE;
  let best = null,
    bestScore = Infinity;
  for (let turn = 0; turn < 4; turn++) {
    const [halfX, halfZ] = extents('lighthouse', turn),
      back = BACK_WAY[turn];
    for (let z = grid.z0 + halfZ + shore.clear; z <= grid.z0 + grid.H * shore.cell - halfZ - shore.clear; z += shore.step)
      for (let x = grid.x0 + halfX + shore.clear; x <= grid.x0 + grid.W * shore.cell - halfX - shore.clear; x += shore.step) {
        const rect = [x - halfX, z - halfZ, x + halfX, z + halfZ];
        if (yard && rectGap(rect, yard) < shore.apart) continue;
        if (grid.badIn(rect[0] - shore.clear, rect[1] - shore.clear, rect[2] + shore.clear, rect[3] + shore.clear) !== 0) continue;
        const [level, low] = grid.rangeIn(rect[0], rect[1], rect[2], rect[3]);
        if (!(level - low <= shore.rise)) continue;
        if (grid.wetIn(x - shore.open, z - shore.open, x + shore.open, z + shore.open) === 0) continue; // no water a ray reaches
        const open = openness(grid, x, z, back);
        if (open < shore.openLeast) continue;
        const score = -3 * open + 0.35 * rectDistance(x, z, land.town) + 2 * (level - low) - 0.3 * Math.min(level - land.sea, 12);
        if (score < bestScore) {
          bestScore = score;
          best = candidate('lighthouse', x, z, turn, level, low);
        }
      }
  }
  return best;
}

/**
 * The port's places at the water: each of `sites` (portSitesOn's, the town's ground, location frame) that already stands
 * at the water (standsAtSea) kept as it is; each other one looked for on the shore round the town and, found, moved there
 * with its platform (`shore`: its floor's y, the lowest ground under it, its footprint's rect); one the shore cannot take
 * marked `dry`, for the stand to keep off dry ground. A town's own place (`pinned`: WESTHEAD-NORTH's rows) never moves.
 * Answers fresh records, the sites' own fields kept.
 * @param {ReadonlyArray<any>} sites @param {ShoreLand} land @param {boolean} [pinned]
 * @param {?ReturnType<typeof shoreGrid>} [grid] the land's grid, where the caller made it already
 */
export function shorePortSites(sites, land, pinned = false, grid = null) {
  if (pinned || !sites?.length) return sites.map((site) => ({ ...site }));
  grid ??= shoreGrid(land);
  const wetAt = (/** @type {number} */ x, /** @type {number} */ z) => grid.isWet(x, z) || land.wet(x, z);
  const out = [];
  let yardRect = null;
  for (const site of sites) {
    if (site.kind !== 'shipyard' && site.kind !== 'lighthouse') {
      out.push({ ...site });
      continue;
    }
    const atSea = standsAtSea(site, wetAt),
      found = atSea ? null : site.kind === 'shipyard' ? shipyardOnShore(grid, land, site) : lighthouseOnShore(grid, land, yardRect);
    if (found) {
      const { rect, level, low, ...at } = found;
      out.push({ ...site, ...at, shore: { level, low, rect } });
      if (site.kind === 'shipyard') yardRect = rect;
      continue;
    }
    if (site.kind === 'shipyard') {
      const [halfX, halfZ] = extents('shipyard', site.turn ?? 0);
      yardRect = [site.x - halfX, site.z - halfZ, site.x + halfX, site.z + halfZ];
    }
    // neither at the water nor taken by the shore: dry ground, where no yard or light may stand
    out.push(atSea ? { ...site } : { ...site, dry: true });
  }
  return out;
}
