// Roads past the Bay drawn as curves (src/world/road/roadPainter.js paintRoads with `curve`, roadCurves.js
// paintCurvedPaths) and the heights under them smoothed (smoothRoadHeights), on made-up ground: each case's tiles,
// paths, worn corners and heights hashed for crates/dfo-terrain/tests/portb_curves.rs.
import { paintRoads, smoothRoadHeights } from '../../../src/world/road/roadPainter.js';
import { write, fnv } from './common.mjs';

const D = 128,
  TD = 129;

/** A small LCG, so the Rust test can make the same ground. */
function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    return s;
  };
}

/** The made-up ground: corner classes (mostly grass, some dirt, stone and water) and heights. */
function ground(seed) {
  const r = rng(seed);
  const tileData = new Uint8Array(TD * TD);
  for (let i = 0; i < tileData.length; i++) {
    const v = r() % 100;
    tileData[i] = v < 3 ? 0 : v < 15 ? 1 : v < 90 ? 2 : 3;
  }
  const samples = new Float32Array(TD * TD);
  for (let i = 0; i < samples.length; i++) samples[i] = (r() % 100000) / 1000;
  return { tileData, samples };
}

// [name, seed, the 3 x 3 roads' bytes (row by row, north first), the 3 x 3 tracks', rect?, ring?]
const CASES = [
  ['ns', 1, [0, 8, 0, 0, 136, 0, 0, 128, 0], null],
  ['ew', 2, [0, 0, 0, 2, 34, 32, 0, 0, 0], null],
  ['diag', 3, [1, 0, 0, 0, 17, 0, 0, 0, 16], null],
  ['bend', 4, [0, 8, 0, 0, 160, 2, 0, 0, 0], null],
  ['junction', 5, [0, 8, 0, 2, 168, 32, 0, 128, 0], null],
  ['track', 6, null, [0, 8, 0, 0, 72, 0, 4, 0, 0]],
  ['both', 7, [0, 0, 0, 2, 34, 32, 0, 0, 0], [0, 8, 0, 0, 136, 0, 0, 128, 0]],
  ['neighbours', 8, [0, 8, 0, 32, 0, 2, 0, 128, 0], null],
  ['rect', 9, [0, 8, 0, 0, 136, 0, 0, 128, 0], null, { xMin: 40, xMax: 88, yMin: 40, yMax: 88 }],
  ['ring', 10, [0, 0, 0, 2, 34, 32, 0, 0, 0], null, { xMin: 40, xMax: 88, yMin: 40, yMax: 88 }, true],
];

/** A ring round the rect: its edge paved, its corners' half tiles (codes 2..5). */
function ring(rect) {
  const a = new Uint8Array(D * D);
  for (let y = rect.yMin; y <= rect.yMax; y++) {
    for (let x = rect.xMin; x <= rect.xMax; x++) {
      const edge = x === rect.xMin || x === rect.xMax || y === rect.yMin || y === rect.yMax;
      if (!edge) continue;
      const cx = x === rect.xMin ? 0 : x === rect.xMax ? 1 : -1,
        cy = y === rect.yMin ? 0 : y === rect.yMax ? 1 : -1;
      a[y * D + x] = cx < 0 || cy < 0 ? 1 : 2 + cy * 2 + cx;
    }
  }
  return a;
}

const PX = 1400,
  PY = 300;
const out = [];
for (const [name, seed, roads, tracks, rect0, withRing] of CASES) {
  const { tileData, samples } = ground(seed);
  const tilemap = new Uint8Array(D * D),
    paths = new Uint8Array(D * D);
  const rect = rect0 ? { ...rect0, ...(withRing ? { ring: ring(rect0) } : {}) } : null;
  const grid = { roads: roads ?? new Array(9).fill(0), tracks: tracks ?? new Array(9).fill(0) };
  const byteAt = (kind, x, y) => {
    const dx = x - PX,
      dy = y - PY;
    return Math.abs(dx) <= 1 && Math.abs(dy) <= 1 ? grid[kind][(dy + 1) * 3 + dx + 1] : 0;
  };
  const painted = paintRoads(tileData, tilemap, grid.roads[4], grid.tracks[4], rect, TD, {
    corners: {},
    paths,
    curve: { px: PX, py: PY, byteAt },
  });
  const smoothed = smoothRoadHeights(samples, tilemap, TD, rect);
  out.push({
    name,
    painted,
    smoothed,
    tilemap: fnv(tilemap),
    tileData: fnv(tileData),
    paths: fnv(paths),
    samples: fnv(samples),
    pavedTiles: tilemap.reduce((n, t) => n + (t !== 0), 0),
    sample: Array.from(samples.subarray(64 * TD, 64 * TD + 4)),
  });
}
write('curves', { px: PX, py: PY, cases: out });
console.log(`portb-terrain curves: ${out.length} cases`);
