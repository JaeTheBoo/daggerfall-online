// @ts-check
// A TIERED GROUND'S MASK: a grid of cells over the world's map pixels that says which pixels are the ground's, how deep
// each lies from its edge, and so (with how far it lies from a centre) which of the four rings it stands in. Cyrodiil's
// tiers are laid on one (cyrodiilZone.js builds it). The maps draw the rings off it, the halls and the giants stand by
// it, and a foe's or a pile's ring is read off it. A leaf: it imports only the ring count, so a dungeon's build and the
// maps can read it.
import { WILD_RINGS } from './wildZone.js';

/** How far from the ground's edge the mask's `near` band reaches, in map pixels (one is ~820 m). */
export const WILD_NEAR_PX = 6;

/** The mask the world host registered for the session (Cyrodiil's, online), so a host with no map of its own - a
 *  dungeon's build, a quest's draw - reads a place's ring by its map pixel. Null offline and before the trace lands. */
let _mask = null;
export function setWildMask(mask) {
  _mask = mask ?? null;
}
export const wildMask = () => _mask;

// ── the mask: the ground's cells and the band around them ────────────────────────────────────────────────────────────
// A MASK IS A GRID OF CELLS over the world's map pixels - `cell` pixels a side from its origin (`ox`, `oy`, a world map
// pixel) - so a ground a province wide (Cyrodiil's two million pixels) is laid on a grid its laws can walk. Every law that
// takes or answers a place takes and answers WORLD map pixels (fractions allowed): only the grid's own arrays and its box
// are its cells. A mask of cell 1 at (0, 0) is a map's own pixels, one for one.

/** The cell of world map pixel (x, y) on `mask`'s grid, [cx, cy] - off the grid where the pixel is. */
export const maskCellOf = (mask, x, y) => {
  const c = mask?.cell ?? 1;
  return [Math.floor((x - (mask?.ox ?? 0)) / c), Math.floor((y - (mask?.oy ?? 0)) / c)];
};
/** The world point of grid point (cx, cy): a cell's corner - its middle at + 0.5 a side. */
export const maskWorld = (mask, cx, cy) => {
  const c = mask?.cell ?? 1;
  return [(mask?.ox ?? 0) + cx * c, (mask?.oy ?? 0) + cy * c];
};
const onGrid = (mask, cx, cy) => cx >= 0 && cy >= 0 && cx < mask.width && cy < mask.height;
/** The ground's box on the world, map pixels `{ x0, y0, x1, y1 }` (inclusive) - its cells' box laid on the world; null for
 *  a mask with no ground. */
export function maskWorldBox(mask) {
  if (!mask?.box) return null;
  const c = mask.cell ?? 1,
    [x0, y0] = maskWorld(mask, mask.box.x0, mask.box.y0);
  return { x0, y0, x1: x0 + (mask.box.x1 - mask.box.x0 + 1) * c - 1, y1: y0 + (mask.box.y1 - mask.box.y0 + 1) * c - 1 };
}
/** The ring a cell of depth `d` stands in - 1 (the outer quarter of the ground's depth) to 4 (its heart); 0 for none. */
export const ringOfDepth = (mask, d) =>
  d && mask?.maxDepth ? Math.max(1, Math.min(WILD_RINGS, Math.ceil((d / mask.maxDepth) * WILD_RINGS))) : 0;
/** A cell's ring by its index on the grid: the mask's centred rings where it has a centre (buildWildMask's `rings`), else
 *  by its depth (ringOfDepth); 0 outside the ground. */
export const ringOfIndex = (mask, i) => (mask?.rings ? mask.rings[i] : ringOfDepth(mask, mask?.depth?.[i] ?? 0));
/** A cell's ring (ringOfIndex); 0 outside the ground. */
export function ringOfCell(mask, cx, cy) {
  if (!mask?.depth || !onGrid(mask, cx, cy)) return 0;
  return ringOfIndex(mask, cy * mask.width + cx);
}

/** The share of a centred ground each ring holds, outer first, in sixteenths: the shares four rings of equal width hold
 *  on a round ground. */
export const CENTRED_RING_SHARES = Object.freeze([7, 5, 3, 1]);

/**
 * THE RINGS ROUND A CENTRE: a cell's way out (its distance from the centre over that and its depth together) sets its
 * ring, cut so each ring holds its share (CENTRED_RING_SHARES). The cells nearest the centre are the heart, which reaches
 * out where the ground is deepest. Distance runs in the depth's measure, three a cell's side. Math.sqrt, not Math.hypot,
 * and a tie to the lower index, so every engine cuts the same rings.
 * @param {{ width: number, height: number, ox: number, oy: number, cell: number, depth: Uint16Array, box: {x0:number,y0:number,x1:number,y1:number} }} p
 * @param {{ x: number, y: number }} centre a world map pixel
 */
function centredRings({ width, height, ox, oy, cell, depth, box }, centre) {
  const wayOut = new Float64Array(width * height);
  /** @type {number[]} */ const cells = [];
  const centreX = (centre.x - ox) / cell,
    centreY = (centre.y - oy) / cell;
  for (let y = box.y0; y <= box.y1; y++) {
    for (let x = box.x0; x <= box.x1; x++) {
      const i = y * width + x,
        d = depth[i];
      if (!d) continue;
      const dx = x + 0.5 - centreX,
        dy = y + 0.5 - centreY,
        fromCentre = 3 * Math.sqrt(dx * dx + dy * dy);
      wayOut[i] = fromCentre / (fromCentre + d);
      cells.push(i);
    }
  }
  cells.sort((a, b) => wayOut[a] - wayOut[b] || a - b);
  const rings = new Uint8Array(width * height),
    sixteenths = CENTRED_RING_SHARES.reduce((sum, share) => sum + share, 0);
  let ring = WILD_RINGS,
    taken = CENTRED_RING_SHARES[WILD_RINGS - 1],
    end = Math.ceil((cells.length * taken) / sixteenths);
  for (let rank = 0; rank < cells.length; rank++) {
    while (rank >= end && ring > 1) {
      ring--;
      taken += CENTRED_RING_SHARES[ring - 1];
      end = Math.ceil((cells.length * taken) / sixteenths);
    }
    rings[cells[rank]] = ring;
  }
  return rings;
}

/**
 * WHAT A GROUND ENCLOSES IS THE GROUND'S - every cell outside it that no run of outside cells joins to the grid's edge,
 * taken inside, in place. Water inside a province (Lake Rumare round the Imperial City's isle) would otherwise be an edge
 * the depth runs from, and the city would stand in the outer ring. The outside reaches through a cell's sides alone: the
 * cells meet at their corners (the depth's chamfer reads all eight neighbours), so a corner is no way out.
 * @param {Uint8Array} inside @param {number} width @param {number} height
 */
export function fillEnclosed(inside, width, height) {
  const reached = new Uint8Array(width * height);
  /** @type {number[]} */ const stack = [];
  const seed = (/** @type {number} */ i) => {
    if (!inside[i] && !reached[i]) {
      reached[i] = 1;
      stack.push(i);
    }
  };
  for (let x = 0; x < width; x++) {
    seed(x);
    seed((height - 1) * width + x);
  }
  for (let y = 0; y < height; y++) {
    seed(y * width);
    seed(y * width + width - 1);
  }
  while (stack.length) {
    const i = /** @type {number} */ (stack.pop()),
      x = i % width;
    if (x > 0) seed(i - 1);
    if (x < width - 1) seed(i + 1);
    if (i >= width) seed(i - width);
    if (i < (height - 1) * width) seed(i + width);
  }
  for (let i = 0; i < inside.length; i++) if (!inside[i] && !reached[i]) inside[i] = 1;
}

/** The most map pixels a side a cell keeps as bits (sixteen bits a cell, buildWildMask's `bits`). */
export const PIXEL_CELL_MAX = 4;

/**
 * THE PIXEL'S OWN LAW ON THE CELLS' GRID. `pixelIn(x, y)` answers a whole world map pixel; each cell keeps its pixels
 * as bits (bit `sy * cell + sx`), so the ground is its law's to the pixel and every ask is one bit. The law is asked at
 * every cell's middle first; a cell whose eight neighbours' middles all answer as its own is that answer whole, and every
 * pixel of any other cell is asked (exact for the traced picture's squares). The enclosed is found at the pixel, the
 * outside walked from the grid's edge. Answers `{ bits, band }` (band: the cells asked a pixel at a time).
 * @param {{ width: number, height: number, ox: number, oy: number, cell: number, pixelIn: (x: number, y: number) => boolean }} p
 */
function pixelBits({ width, height, ox, oy, cell, pixelIn }) {
  const n = width * height,
    full = (1 << (cell * cell)) - 1,
    m = Math.floor(cell / 2),
    S = cell * cell;
  const mid = new Uint8Array(n),
    bits = new Uint16Array(n),
    band = new Uint8Array(n);
  for (let cy = 0; cy < height; cy++)
    for (let cx = 0; cx < width; cx++) mid[cy * width + cx] = pixelIn(ox + cx * cell + m, oy + cy * cell + m) ? 1 : 0;
  // the band: both cells of every two neighbours (eight ways) whose middles differ, and an inside cell on the grid's edge
  for (let cy = 0; cy < height; cy++) {
    for (let cx = 0; cx < width; cx++) {
      const i = cy * width + cx,
        v = mid[i];
      if (v && (cx === 0 || cy === 0 || cx === width - 1 || cy === height - 1)) band[i] = 1;
      if (cx + 1 < width && mid[i + 1] !== v) band[i] = band[i + 1] = 1;
      if (cy + 1 < height) {
        const j = i + width;
        if (mid[j] !== v) band[i] = band[j] = 1;
        if (cx + 1 < width && mid[j + 1] !== v) band[i] = band[j + 1] = 1;
        if (cx > 0 && mid[j - 1] !== v) band[i] = band[j - 1] = 1;
      }
    }
  }
  for (let cy = 0; cy < height; cy++) {
    for (let cx = 0; cx < width; cx++) {
      const i = cy * width + cx;
      if (!band[i]) {
        bits[i] = mid[i] ? full : 0;
        continue;
      }
      let b = 0;
      for (let sy = 0; sy < cell; sy++)
        for (let sx = 0; sx < cell; sx++)
          if (pixelIn(ox + cx * cell + sx, oy + cy * cell + sy)) b |= 1 << (sy * cell + sx);
      bits[i] = b;
    }
  }
  // the outside, walked from the grid's edge: `reached` its pixels as bits, a uniform outside cell all at once
  const reached = new Uint16Array(n);
  /** @type {number[]} */ const units = [];
  /** @type {number[]} */ const pix = [];
  const enter = (cx, cy, sx, sy) => {
    if (cx < 0 || cy < 0 || cx >= width || cy >= height) return;
    const i = cy * width + cx,
      b = 1 << (sy * cell + sx);
    if ((bits[i] | reached[i]) & b) return;
    if (!band[i]) {
      reached[i] = full;
      units.push(i);
      return;
    }
    reached[i] |= b;
    pix.push(i * S + sy * cell + sx);
  };
  /** A neighbour's side met whole (`sx` or `sy` the side's own column or row, the other -1): a uniform cell in one step. */
  const side = (cx, cy, sx, sy) => {
    if (cx < 0 || cy < 0 || cx >= width || cy >= height) return;
    const i = cy * width + cx;
    if (!band[i]) {
      if (!bits[i] && !reached[i]) {
        reached[i] = full;
        units.push(i);
      }
      return;
    }
    for (let s = 0; s < cell; s++) enter(cx, cy, sx < 0 ? s : sx, sy < 0 ? s : sy);
  };
  for (let cx = 0; cx < width; cx++) {
    side(cx, 0, -1, 0);
    side(cx, height - 1, -1, cell - 1);
  }
  for (let cy = 0; cy < height; cy++) {
    side(0, cy, 0, -1);
    side(width - 1, cy, cell - 1, -1);
  }
  while (units.length || pix.length) {
    if (units.length) {
      const i = /** @type {number} */ (units.pop()),
        cx = i % width,
        cy = (i - cx) / width;
      side(cx - 1, cy, cell - 1, -1);
      side(cx + 1, cy, 0, -1);
      side(cx, cy - 1, -1, cell - 1);
      side(cx, cy + 1, -1, 0);
      continue;
    }
    const k = /** @type {number} */ (pix.pop()),
      i = Math.floor(k / S),
      j = k - i * S,
      sx = j % cell,
      sy = (j - sx) / cell,
      cx = i % width,
      cy = (i - cx) / width;
    if (sx > 0) enter(cx, cy, sx - 1, sy);
    else enter(cx - 1, cy, cell - 1, sy);
    if (sx < cell - 1) enter(cx, cy, sx + 1, sy);
    else enter(cx + 1, cy, 0, sy);
    if (sy > 0) enter(cx, cy, sx, sy - 1);
    else enter(cx, cy - 1, sx, cell - 1);
    if (sy < cell - 1) enter(cx, cy, sx, sy + 1);
    else enter(cx, cy + 1, sx, 0);
  }
  for (let i = 0; i < n; i++) bits[i] = full & (bits[i] | ~reached[i]);
  return { bits, band };
}

/**
 * The ground over a `width` x `height` grid of cells: `inside` and `near` (inside, or within `nearPx` map pixels of an
 * inside cell) a byte a cell, each inside cell's depth, the inside's box (cells), and with a `centre` (a world map pixel)
 * its rings round it (`rings`, centredRings). `inZone` answers a cell; what the ground encloses is inside too. With
 * `pixelIn` (a whole pixel's law, cells of PIXEL_CELL_MAX or less) the ground is that law's to the pixel (`bits`): a cell
 * is `inside` where its middle pixel is, the depth and rings run on cells, and a place's ask reads its own pixel's bit.
 * @param {{ width: number, height: number, inZone?: (cx: number, cy: number) => boolean, ox?: number, oy?: number, cell?: number, nearPx?: number, pixelIn?: ((x: number, y: number) => boolean)|null, centre?: { x: number, y: number }|null }} p
 */
export function buildWildMask({
  width,
  height,
  inZone,
  ox = 0,
  oy = 0,
  cell = 1,
  nearPx = WILD_NEAR_PX,
  pixelIn = null,
  centre = null,
}) {
  const exact = pixelIn && cell <= PIXEL_CELL_MAX ? pixelBits({ width, height, ox, oy, cell, pixelIn }) : null;
  const m = Math.floor(cell / 2),
    midBit = m * cell + m;
  const at = exact
    ? (x, y) => ((exact.bits[y * width + x] >> midBit) & 1) === 1
    : /** @type {(x: number, y: number) => boolean} */ (inZone);
  const inside = new Uint8Array(width * height);
  let x0 = width,
    y0 = height,
    x1 = -1,
    y1 = -1;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (!(exact ? exact.bits[y * width + x] : at(x, y))) continue; // the box takes every cell the ground touches
      if (at(x, y)) inside[y * width + x] = 1;
      if (x < x0) x0 = x;
      if (x > x1) x1 = x;
      if (y < y0) y0 = y;
      if (y > y1) y1 = y;
    }
  }
  if (x1 >= 0 && !exact) fillEnclosed(inside, width, height); // an enclosed cell lies within the box (the bits are filled at the pixel)
  const band = Math.max(1, Math.ceil(nearPx / cell)); // the near band in cells
  const near = new Uint8Array(width * height);
  const seed = exact ? exact.bits : inside; // the band from every cell the ground touches
  if (x1 >= 0) {
    // a separable square dilation (two passes over the box widened by the band) - a cell within the band on both axes
    const bx0 = Math.max(0, x0 - band),
      bx1 = Math.min(width - 1, x1 + band);
    const by0 = Math.max(0, y0 - band),
      by1 = Math.min(height - 1, y1 + band);
    const row = new Uint8Array(width * height);
    for (let y = y0; y <= y1; y++) {
      for (let x = bx0; x <= bx1; x++) {
        let hit = 0;
        for (let k = Math.max(0, x - band); k <= Math.min(width - 1, x + band) && !hit; k++)
          hit = seed[y * width + k] ? 1 : 0;
        row[y * width + x] = hit;
      }
    }
    for (let y = by0; y <= by1; y++) {
      for (let x = bx0; x <= bx1; x++) {
        let hit = 0;
        for (let k = Math.max(0, y - band); k <= Math.min(height - 1, y + band) && !hit; k++) hit = row[k * width + x];
        near[y * width + x] = hit;
      }
    }
  }
  // THE DEPTH - each inside cell's chamfer distance (3 a side, 4 a corner) from the nearest outside cell, by the
  // two-pass sweep over the box; the rings read it over the deepest
  const depth = new Uint16Array(width * height);
  let maxDepth = 0;
  if (x1 >= 0) {
    const BIG = 65000;
    const D = (x, y) => (x < 0 || y < 0 || x >= width || y >= height ? 0 : depth[y * width + x]);
    for (let y = y0; y <= y1; y++)
      for (let x = x0; x <= x1; x++) depth[y * width + x] = inside[y * width + x] ? BIG : 0;
    for (let y = y0; y <= y1; y++) {
      for (let x = x0; x <= x1; x++) {
        const i = y * width + x;
        if (!depth[i]) continue;
        depth[i] = Math.min(depth[i], D(x - 1, y) + 3, D(x, y - 1) + 3, D(x - 1, y - 1) + 4, D(x + 1, y - 1) + 4);
      }
    }
    for (let y = y1; y >= y0; y--) {
      for (let x = x1; x >= x0; x--) {
        const i = y * width + x;
        if (!depth[i]) continue;
        depth[i] = Math.min(depth[i], D(x + 1, y) + 3, D(x, y + 1) + 3, D(x + 1, y + 1) + 4, D(x - 1, y + 1) + 4);
        if (depth[i] > maxDepth) maxDepth = depth[i];
      }
    }
  }
  const box = x1 >= 0 ? { x0, y0, x1, y1 } : null;
  return {
    width,
    height,
    ox,
    oy,
    cell,
    inside,
    near,
    depth,
    maxDepth,
    box,
    bits: exact?.bits ?? null,
    rings: centre && box ? centredRings({ width, height, ox, oy, cell, depth, box }, centre) : null,
  };
}

/**
 * THE RING of world map pixel (x, y) - 1 (by the ground's edge) to 4 (its heart) - or 0 outside the
 * ground (or with no mask). The mask defaults to the registered one (setWildMask).
 */
export function wildRingAt(x, y, mask = _mask) {
  if (!mask) return 0;
  if (!mask.depth || !mask.maxDepth) return wildInside(mask, x, y) ? WILD_RINGS : 0;
  if (mask.bits && !wildInside(mask, x, y)) return 0; // the pixel's own law first
  const [cx, cy] = maskCellOf(mask, x, y);
  return mask.bits ? Math.max(1, ringOfCell(mask, cx, cy)) : ringOfCell(mask, cx, cy); // a ground pixel of a cell whose middle is out: the edge's ring
}
const at = (mask, field, x, y) => {
  if (!mask) return false;
  const [cx, cy] = maskCellOf(mask, x, y);
  return onGrid(mask, cx, cy) && mask[field][cy * mask.width + cx] === 1;
};
/** A pixel's bit on a mask that keeps them (buildWildMask's `bits`) - world map pixel (x, y), fractions floored. */
const pixelBit = (mask, x, y) => {
  const [cx, cy] = maskCellOf(mask, x, y);
  if (!onGrid(mask, cx, cy)) return false;
  const c = mask.cell ?? 1,
    sx = Math.floor(x - (mask.ox ?? 0)) - cx * c,
    sy = Math.floor(y - (mask.oy ?? 0)) - cy * c;
  return ((mask.bits[cy * mask.width + cx] >> (sy * c + sx)) & 1) === 1;
};
/** Is world map pixel (x, y) - fractions allowed - inside the ground? Its own pixel's law where the mask keeps the
 *  pixels (Cyrodiil's: the province's own line, to the pixel), else its cell's. */
export const wildInside = (mask, x, y) => (mask?.bits ? pixelBit(mask, x, y) : at(mask, 'inside', x, y));

/**
 * THE GROUND'S EDGE as chains of world map points: every edge between an inside cell and an
 * outside one, joined end to end where they meet, each chain `[{x, y}, ...]` (the grid's cell corners laid on the
 * world). With `within(cx, cy)` - a set of cells inside the ground - the edge of that set instead (a ring's inner line:
 * `wildRingChains`).
 */
export function wildEdgeChains(mask, within = null) {
  if (!mask?.box) return [];
  if (mask.bits && !within) return pixelEdgeChains(mask); // the ground's own edge, a pixel's sides
  const { width, inside } = mask;
  const isIn = within
    ? (x, y) => onGrid(mask, x, y) && inside[y * width + x] === 1 && within(x, y)
    : (x, y) => onGrid(mask, x, y) && inside[y * width + x] === 1;
  const { x0, y0, x1, y1 } = mask.box;
  return linkEdges(
    (add) => {
      for (let y = y0; y <= y1; y++) {
        for (let x = x0; x <= x1; x++) {
          if (!isIn(x, y)) continue;
          // clockwise around the cell, so every chain runs one way
          if (!isIn(x, y - 1)) add(x, y, x + 1, y);
          if (!isIn(x + 1, y)) add(x + 1, y, x + 1, y + 1);
          if (!isIn(x, y + 1)) add(x + 1, y + 1, x, y + 1);
          if (!isIn(x - 1, y)) add(x, y + 1, x, y);
        }
      }
    },
    (x, y) => maskWorld(mask, x, y),
  );
}

/**
 * EDGES TO CHAINS: `each(add)` lays directed unit edges `add(ax, ay, bx, by)` on a lattice; they are joined end to end
 * where they meet, a straight run one segment, each chain `[{x, y}, ...]` laid on the world by `toWorld(x, y)`. A closed
 * set of edges (clockwise round a set of squares) gives closed chains, their first point their last; an open run's
 * walk begins at its head (a point no edge reaches), so a run is one chain.
 * @param {(add: (ax: number, ay: number, bx: number, by: number) => void) => void} each
 * @param {(x: number, y: number) => number[]} toWorld
 */
export function linkEdges(each, toWorld) {
  /** @type {Map<string, Array<[number, number]>>} */
  const from = new Map();
  /** @type {Map<string, number>} */
  const into = new Map();
  each((ax, ay, bx, by) => {
    const k = `${ax},${ay}`,
      t = `${bx},${by}`;
    const list = from.get(k);
    if (list) list.push([bx, by]);
    else from.set(k, [[bx, by]]);
    into.set(t, (into.get(t) ?? 0) + 1);
  });
  const chains = [];
  const take = (k) => {
    const list = from.get(k);
    if (!list?.length) return null;
    const next = list.pop();
    if (!list.length) from.delete(k);
    return next;
  };
  const heads = [...from.keys()].filter((k) => !into.get(k));
  while (from.size) {
    let startKey = heads.shift();
    while (startKey !== undefined && !from.has(startKey)) startKey = heads.shift();
    if (startKey === undefined) startKey = /** @type {string} */ (from.keys().next().value);
    const [sx, sy] = startKey.split(',').map(Number);
    const chain = [{ x: sx, y: sy }];
    let k = startKey;
    for (;;) {
      const n = take(k);
      if (!n) break;
      // a straight run is one segment: drop the middle corner
      const last = chain[chain.length - 1],
        prev = chain[chain.length - 2];
      if (prev && ((prev.x === last.x && last.x === n[0]) || (prev.y === last.y && last.y === n[1])))
        chain[chain.length - 1] = { x: n[0], y: n[1] };
      else chain.push({ x: n[0], y: n[1] });
      k = `${n[0]},${n[1]}`;
      if (k === startKey) break;
    }
    if (chain.length > 1)
      chains.push(
        chain.map((p) => {
          const [wx, wy] = toWorld(p.x, p.y);
          return { x: wx, y: wy };
        }),
      );
  }
  return chains;
}

/** THE GROUND'S EDGE TO THE PIXEL - every side between a ground pixel and another (buildWildMask's `bits`),
 *  clockwise, on the world's own pixel corners. A whole cell among whole cells has none and is passed over. */
function pixelEdgeChains(mask) {
  const { width, height, bits } = mask,
    c = mask.cell ?? 1,
    full = (1 << (c * c)) - 1;
  const isIn = (gx, gy) => {
    if (gx < 0 || gy < 0) return false;
    const cx = Math.floor(gx / c),
      cy = Math.floor(gy / c);
    return cx < width && cy < height && ((bits[cy * width + cx] >> ((gy - cy * c) * c + (gx - cx * c))) & 1) === 1;
  };
  const whole = (cx, cy) => onGrid(mask, cx, cy) && bits[cy * width + cx] === full;
  const { x0, y0, x1, y1 } = mask.box;
  return linkEdges(
    (add) => {
      for (let cy = y0; cy <= y1; cy++) {
        for (let cx = x0; cx <= x1; cx++) {
          const b = bits[cy * width + cx];
          if (!b || (b === full && whole(cx - 1, cy) && whole(cx + 1, cy) && whole(cx, cy - 1) && whole(cx, cy + 1)))
            continue;
          for (let sy = 0; sy < c; sy++) {
            for (let sx = 0; sx < c; sx++) {
              if (!((b >> (sy * c + sx)) & 1)) continue;
              const x = cx * c + sx,
                y = cy * c + sy;
              if (!isIn(x, y - 1)) add(x, y, x + 1, y);
              if (!isIn(x + 1, y)) add(x + 1, y, x + 1, y + 1);
              if (!isIn(x, y + 1)) add(x + 1, y + 1, x, y + 1);
              if (!isIn(x - 1, y)) add(x, y + 1, x, y);
            }
          }
        }
      }
    },
    (x, y) => [(mask.ox ?? 0) + x, (mask.oy ?? 0) + y],
  );
}

/** The line where ring `ring` (2-4) begins - the edge of every cell at that ring or deeper. */
export const wildRingChains = (mask, ring) => wildEdgeChains(mask, (cx, cy) => ringOfCell(mask, cx, cy) >= ring);

/**
 * WHERE EACH RING IS NAMED on a map - world map points `{ ring, x, y }`: the heart at the middle of its deepest
 * cells, and each outer ring on the line north from it, at the middle of that ring's run (so the four read as a column,
 * the outer at the top). A ring the line misses is named at its own cells' middle.
 */
export function wildRingAnchors(mask) {
  if (!mask?.box || !mask.maxDepth) return [];
  const { x0, y0, x1, y1 } = mask.box;
  const sum = Array.from({ length: WILD_RINGS + 1 }, () => ({ x: 0, y: 0, n: 0 }));
  for (let y = y0; y <= y1; y++)
    for (let x = x0; x <= x1; x++) {
      const r = ringOfCell(mask, x, y);
      if (r) {
        sum[r].x += x + 0.5;
        sum[r].y += y + 0.5;
        sum[r].n++;
      }
    }
  const heart = sum[WILD_RINGS].n
    ? { x: sum[WILD_RINGS].x / sum[WILD_RINGS].n, y: sum[WILD_RINGS].y / sum[WILD_RINGS].n }
    : null;
  const out = [];
  if (heart) out.push({ ring: WILD_RINGS, x: heart.x, y: heart.y });
  for (let r = WILD_RINGS - 1; r >= 1; r--) {
    let at = null;
    if (heart) {
      const cx = Math.floor(heart.x);
      let a = -1,
        b = -1;
      for (let y = Math.floor(heart.y); y >= y0; y--) {
        if (ringOfCell(mask, cx, y) === r) {
          if (b < 0) b = y;
          a = y;
        } else if (b >= 0) break;
      }
      if (b >= 0) at = { x: cx + 0.5, y: (a + b + 1) / 2 };
    }
    if (!at && sum[r].n) at = { x: sum[r].x / sum[r].n, y: sum[r].y / sum[r].n };
    if (at) out.push({ ring: r, ...at });
  }
  return out.map((p) => {
    const [wx, wy] = maskWorld(mask, p.x, p.y);
    return { ring: p.ring, x: wx, y: wy };
  });
}
