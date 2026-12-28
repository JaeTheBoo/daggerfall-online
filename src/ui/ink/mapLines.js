// The maps' shared line work: a pixel set's edges linked into chains, thinned and rounded for the pen, and where a
// region's name hangs. It imports nothing, so a light page (the staff's map) draws with the very functions the game does.

/** Ramer-Douglas-Peucker, run BEFORE the corner cut: a traced chain's pixel staircase is the grid's, not the
 *  road's, so a straight run collapses to a line while a real turn keeps its corner. The tolerance is just under
 *  one pixel, as a diagonal step sits at most ~0.71 off its line. */
export const SIMPLIFY_EPSILON = 0.9;
/** Iterative, because a recursive split on a long regular zigzag (some
 *  20k points) overflows the call stack. An explicit stack of index
 *  ranges and a keep mask give the same answer (the farthest point of
 *  each range, first maximum, strictly over eps) with no copies. */
export function simplifyChain(line, eps = SIMPLIFY_EPSILON) {
  if (line.length < 3) return line.slice();
  const keep = new Uint8Array(line.length);
  keep[0] = 1;
  keep[line.length - 1] = 1;
  const stack = [[0, line.length - 1]];
  while (stack.length) {
    const [lo, hi] = stack.pop();
    if (hi - lo < 2) continue;
    const a = line[lo],
      b = line[hi];
    const dx = b.x - a.x,
      dy = b.y - a.y;
    const len = Math.hypot(dx, dy);
    let idx = -1,
      dmax = 0;
    for (let i = lo + 1; i < hi; i++) {
      const p = line[i];
      const d =
        len === 0 ? Math.hypot(p.x - a.x, p.y - a.y) : Math.abs(dy * p.x - dx * p.y + b.x * a.y - b.y * a.x) / len;
      if (d > dmax) {
        dmax = d;
        idx = i;
      }
    }
    if (dmax <= eps) continue;
    keep[idx] = 1;
    stack.push([idx, hi], [lo, idx]);
  }
  const out = [];
  for (let i = 0; i < line.length; i++) if (keep[i]) out.push(line[i]);
  return out;
}

/**
 * The boundary of a pixel set as unit segments along pixel EDGES: pixel (x, y) owns the square [x, x+1] x [y, y+1],
 * and an edge is emitted wherever `inside` differs across it. THE EDGE OF THE DATA IS NOT A SHORE: no segment runs
 * along the map's outer edge, so a coast that runs off the sheet ends there rather than boxing the whole bay.
 * @param {(x: number, y: number) => boolean} inside
 * @returns {number[][]} [x0, y0, x1, y1] per segment
 */
export function boundarySegments(inside, width, height) {
  const segs = [];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const here = inside(x, y);
      if (x + 1 < width && here !== inside(x + 1, y)) segs.push([x + 1, y, x + 1, y + 1]);
      if (y + 1 < height && here !== inside(x, y + 1)) segs.push([x, y + 1, x + 1, y + 1]);
    }
  }
  return segs;
}

/**
 * Join unit segments that share endpoints into polylines. Every segment
 * is walked once; a closed loop comes back with its first point
 * repeated at the end, so a stroke closes without a special case.
 * @param {number[][]} segs
 * @returns {{x: number, y: number}[][]}
 */
export function linkSegments(segs) {
  const key = (x, y) => `${x},${y}`;
  const at = new Map(); // endpoint -> [segment index...]
  segs.forEach((s, i) => {
    for (const [x, y] of [
      [s[0], s[1]],
      [s[2], s[3]],
    ]) {
      const k = key(x, y);
      const l = at.get(k);
      if (l) l.push(i);
      else at.set(k, [i]);
    }
  });
  const used = new Uint8Array(segs.length);
  const chains = [];
  const degree = (x, y) => at.get(key(x, y))?.length ?? 0;
  const step = (x, y) => {
    const l = at.get(key(x, y));
    if (!l) return -1;
    for (const i of l) if (!used[i]) return i;
    return -1;
  };
  // a chain ENDS at a junction vertex (degree other than two - three
  // provinces meeting, or two loops touching at a corner), as traceChains
  // ends a road at one: walked through, roundCorners would cut the
  // junction away from the third arm's end and leave a gap in the border
  // walk on from (x, y) through vertices of degree two, until a junction
  // or a loose end; the points reached, in order
  const walk = (x, y) => {
    const out = [];
    while (degree(x, y) === 2) {
      const i = step(x, y);
      if (i < 0) break;
      used[i] = 1;
      const s = segs[i];
      const nx = s[0] === x && s[1] === y ? s[2] : s[0];
      const ny = s[0] === x && s[1] === y ? s[3] : s[1];
      out.push({ x: nx, y: ny });
      x = nx;
      y = ny;
    }
    return out;
  };
  const from = (i) => {
    used[i] = 1;
    const s = segs[i];
    const a = { x: s[0], y: s[1] },
      b = { x: s[2], y: s[3] };
    // THIS segment first, then on from both its ends - so an open chain
    // comes back whole, and a chain starting at a junction starts THERE
    const forward = walk(b.x, b.y);
    const backward = walk(a.x, a.y);
    chains.push([...backward.reverse(), a, b, ...forward]);
  };
  // the junction-touching segments first, so every arm starts AT its
  // junction; then whatever is left (loops of degree-2 vertices)
  for (let i = 0; i < segs.length; i++) {
    if (used[i]) continue;
    const s = segs[i];
    if (degree(s[0], s[1]) !== 2 || degree(s[2], s[3]) !== 2) from(i);
  }
  for (let i = 0; i < segs.length; i++) if (!used[i]) from(i);
  return chains;
}

/**
 * Chaikin's corner cut with a BOUND: each corner becomes two points a quarter of the way along its legs, but never
 * more than `maxCut` map pixels from the corner. A pixel staircase rounds exactly as Chaikin rounds it; a long
 * straight run keeps its corner instead of losing a quarter of its length to a chamfer. A closed chain (first point
 * repeated last) is cut at that shared corner too, so the loop closes round rather than with a notch.
 */
export function roundCorners(line, maxCut = 1.5) {
  if (line.length < 3) return line.slice();
  const closed = line[0].x === line[line.length - 1].x && line[0].y === line[line.length - 1].y;
  const pts = closed ? line.slice(0, -1) : line;
  const n = pts.length;
  const cut = (a, b) => {
    const dx = b.x - a.x,
      dy = b.y - a.y,
      len = Math.hypot(dx, dy);
    const t = len === 0 ? 0 : Math.min(0.25, maxCut / len);
    return [
      { x: a.x + dx * t, y: a.y + dy * t },
      { x: b.x - dx * t, y: b.y - dy * t },
    ];
  };
  const out = [];
  if (!closed) out.push(pts[0]);
  const first = closed ? 0 : 0,
    last = closed ? n : n - 1;
  for (let i = first; i < last; i++) {
    const a = pts[i],
      b = pts[(i + 1) % n];
    const [p, q] = cut(a, b);
    if (closed || i > 0) out.push(p);
    if (closed || i < n - 2) out.push(q);
  }
  if (!closed) out.push(pts[n - 1]);
  else out.push(out[0]);
  return out;
}

/** A chain softened for the pen: the pixel staircase simplified, then
 *  the bounded corner cut so a coast reads as a shore and not a
 *  sawtooth - and a straight run stays straight. */
export function inkChain(chain, eps = 0.7) {
  return roundCorners(simplifyChain(chain, eps));
}

/**
 * The province borders: every edge between two LAND pixels whose region
 * differs. Sea-facing edges are the coast's, not a border's - a region
 * that meets the sea is bounded by the shore, as the province page draws
 * it. `regionAt` answers the region index or -1 where the politic byte
 * names none.
 */
export function borderChains({ width, height, regionAt, isLand }) {
  const segs = [];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (!isLand(x, y)) continue;
      const r = regionAt(x, y);
      if (r < 0) continue;
      if (x + 1 < width && isLand(x + 1, y)) {
        const q = regionAt(x + 1, y);
        if (q >= 0 && q !== r) segs.push([x + 1, y, x + 1, y + 1]);
      }
      if (y + 1 < height && isLand(x, y + 1)) {
        const q = regionAt(x, y + 1);
        if (q >= 0 && q !== r) segs.push([x, y + 1, x + 1, y + 1]);
      }
    }
  }
  return linkSegments(segs).map((c) => inkChain(c, 0.9));
}

/** Where each province's name sits: the mean of its land pixels. */
export function regionCentroids({ width, height, regionAt, isLand, regionCount }) {
  const sx = new Float64Array(regionCount),
    sy = new Float64Array(regionCount),
    n = new Uint32Array(regionCount);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (!isLand(x, y)) continue;
      const r = regionAt(x, y);
      // BAY-OWN: the Bay's regions, as MAPS.BSA and POLITIC.PAK name them
      if (r < 0 || r >= regionCount) continue;
      sx[r] += x + 0.5;
      sy[r] += y + 0.5;
      n[r]++;
    }
  }
  const out = [];
  // BAY-OWN: the same regions
  for (let r = 0; r < regionCount; r++)
    if (n[r] > 0) out.push({ region: r, x: sx[r] / n[r], y: sy[r] / n[r], n: n[r] });
  return out;
}

/** The point a region's NAME is hung on: the inside pixel furthest
 *  from any outside pixel, which is the one place a label sits clear
 *  of every coastline. A centroid would land in the Iliac Bay for
 *  High Rock, whose provinces wrap around it. */
export function labelPoint(inside, w, h) {
  // one chebyshev pass out from the edge, then one back - cheap, and
  // exact enough for a label; the continent's province names hang here too
  const dist = new Int32Array(w * h);
  const BIG = 1 << 20;
  for (let i = 0; i < dist.length; i++) dist[i] = inside[i] ? BIG : 0;
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      if (!dist[i]) continue;
      let best = dist[i];
      if (y > 0) best = Math.min(best, dist[i - w] + 1);
      if (x > 0) best = Math.min(best, dist[i - 1] + 1);
      if (y > 0 && x > 0) best = Math.min(best, dist[i - w - 1] + 1);
      if (y > 0 && x < w - 1) best = Math.min(best, dist[i - w + 1] + 1);
      dist[i] = best;
    }
  }
  let bx = 0;
  let by = 0;
  let bd = -1;
  for (let y = h - 1; y >= 0; y--) {
    for (let x = w - 1; x >= 0; x--) {
      const i = y * w + x;
      if (!dist[i]) continue;
      let best = dist[i];
      if (y < h - 1) best = Math.min(best, dist[i + w] + 1);
      if (x < w - 1) best = Math.min(best, dist[i + 1] + 1);
      if (y < h - 1 && x < w - 1) best = Math.min(best, dist[i + w + 1] + 1);
      if (y < h - 1 && x > 0) best = Math.min(best, dist[i + w - 1] + 1);
      dist[i] = best;
      if (best > bd) {
        bd = best;
        bx = x;
        by = y;
      }
    }
  }
  return [bx + 0.5, by + 0.5, bd];
}

// The eight directions a path may leave a pixel by, north first and clockwise: the bit in its byte, and the step.
const DIR_BIT = [128, 64, 32, 16, 8, 4, 2, 1];
const DIR_DX = [0, 1, 1, 1, 0, -1, -1, -1];
const DIR_DY = [-1, -1, 0, 1, 1, 1, 0, -1];
/** How many directions a byte holds. */
const POPCOUNT = Uint8Array.from({ length: 256 }, (_, byte) => DIR_BIT.filter((bit) => byte & bit).length);

/**
 * A path mask (one byte a pixel, its bits the directions a path leaves by) as chains of pixels between nodes: a
 * junction, a dead end, anything whose degree is not two. Every edge is walked once; a loop with no node is walked
 * from any pixel on it.
 * @param {ArrayLike<number>} mask @param {number} width @param {number} height
 * @returns {{x: number, y: number}[][]}
 */
export function traceChains(mask, width, height) {
  const walked = new Uint8Array(mask.length); // the bits of each pixel already walked
  const chains = [];
  const walk = (start, d) => {
    const chain = [{ x: start % width, y: (start / width) | 0 }];
    let i = start;
    for (;;) {
      if (walked[i] & DIR_BIT[d]) break;
      walked[i] |= DIR_BIT[d];
      const x = (i % width) + DIR_DX[d],
        y = ((i / width) | 0) + DIR_DY[d];
      if (x < 0 || y < 0 || x >= width || y >= height) break;
      const j = y * width + x;
      const back = (d + 4) & 7;
      walked[j] |= DIR_BIT[back];
      chain.push({ x, y });
      if (POPCOUNT[mask[j]] !== 2) break;
      let nd = -1;
      for (let k = 0; k < 8; k++)
        if (mask[j] & DIR_BIT[k] && k !== back) {
          nd = k;
          break;
        }
      if (nd < 0) break;
      i = j;
      d = nd;
    }
    if (chain.length > 1) chains.push(chain);
  };
  for (let i = 0; i < mask.length; i++) {
    const m = mask[i];
    if (!m || POPCOUNT[m] === 2) continue;
    for (let d = 0; d < 8; d++) if (m & DIR_BIT[d] && !(walked[i] & DIR_BIT[d])) walk(i, d);
  }
  for (let i = 0; i < mask.length; i++) {
    // pure loops
    const m = mask[i];
    if (!m) continue;
    for (let d = 0; d < 8; d++) if (m & DIR_BIT[d] && !(walked[i] & DIR_BIT[d])) walk(i, d);
  }
  return chains;
}

/** A pixel chain on its pixels' centres. */
const centred = (chain) => chain.map((point) => ({ x: point.x + 0.5, y: point.y + 0.5 }));
/**
 * A path mask's chains as the sheet inks a road: walked, on pixel centres (so a road meets a town's mark, not its
 * corner), thinned and rounded; none with no mask.
 * @param {?ArrayLike<number>} mask @param {number} width @param {number} height
 * @returns {{x: number, y: number}[][]}
 */
export function pathChains(mask, width, height) {
  return mask ? traceChains(mask, width, height).map((chain) => roundCorners(simplifyChain(centred(chain)))) : [];
}
