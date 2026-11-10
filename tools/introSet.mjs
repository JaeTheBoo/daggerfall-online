// Bakes the intro's set (src/ui/intro/introSet.js) from the game's own Imperial City: every block of the far view with
// its mass, court, park or square; the buildings one by one where the film's camera flies low; the ground's tiles; the
// trees' tiles; and where Daggerfall's arena stands. Run it again whenever the city's laws or the film's flight change:
// test/ui/intro5_set.test.js fails until the file matches them.
//
// Run: node tools/introSet.mjs [--check]. --check bakes and compares without writing (exit 1 on a difference).
import { readFileSync, writeFileSync } from 'node:fs';
import { gzipSync, gunzipSync } from 'node:zlib';
import { fileURLToPath } from 'node:url';
import {
  IMPERIAL,
  IMPERIAL_SPAN,
  IMPERIAL_CELLS,
  IMPERIAL_TREES,
  OPEN_TILE,
  imperialSliceRect,
  imperialTile,
  imperialTree,
  imperialArenaCell,
} from '../src/world/imperialCity.js';
import {
  fabricSetBlocks,
  fabricTreeOf,
  fabricParkPath,
  hoodAt,
  inQuad,
  centroid,
  GROUND,
} from '../src/world/imperialFabric.js';
import { BLOCK_M } from '../src/world/blockHash.js';
import { introCameraAt, ASCENT_TIME } from '../src/ui/intro/introCue.js';
import {
  encodeSet,
  SET_WALLS,
  SET_ROOFS,
  SET_DISTRICTS,
  BLOCK_COURT,
  BLOCK_PARK,
  BLOCK_SQUARE,
  BLOCK_GABLE,
  BLOCK_NEAR,
  BLOCK_GARDEN,
  ROOF_FLAT,
  ROOF_RIDGE_S,
  ROOF_RIDGE_T,
  GROUND_WATER,
  GROUND_SAND,
  GROUND_GRASS,
  GROUND_STONE,
  GROUND_OPEN,
  GROUND_STREET,
} from '../src/ui/intro/introSet.js';

const root = fileURLToPath(new URL('../', import.meta.url));
export const SET_FILE = `${root}src/assets/intro/imperialSet.bin`;
/** The ground's tiles a side, over the plan's whole square (10 m a tile). */
export const SET_GROUND_N = 2048;
export const SET_GROUND_SPAN = IMPERIAL_CELLS * BLOCK_M;
/** The game's ground tile (a pixel's 128th), the trees' grid, and how many of them each way from the middle cover the
 *  isle and its shore. */
export const SET_TREE_TILE = 6.4;
export const SET_TREE_R = Math.ceil((IMPERIAL.isle + 20) / SET_TREE_TILE);
/** A block is baked building by building where the camera, below NEAR_UNTIL metres, passes within NEAR_REACH + its
 *  height times NEAR_SLOPE of it. */
export const NEAR_UNTIL = 900,
  NEAR_REACH = 300,
  NEAR_SLOPE = 1;

/** The camera's low passes, sampled: [x, z, reach] each. */
export function nearPasses() {
  const out = [];
  for (let t = 0; t <= ASCENT_TIME + 3; t += 0.05) {
    const { eye } = introCameraAt(t);
    if (eye[1] < NEAR_UNTIL) out.push([eye[0], eye[2], NEAR_REACH + eye[1] * NEAR_SLOPE]);
  }
  return out;
}
/** Whether a block's middle stands within a low pass's reach. */
export const isNear = (m, passes) => passes.some(([x, z, r]) => (m[0] - x) ** 2 + (m[1] - z) ** 2 < r * r);

/** Where the arena's model stands: its record in its block (Daggerfall's RMB placement, DFU RMBLayout - x east, y up, z
 *  north of the block's south-west corner) moved into the city's frame (z south). */
export function arenaOrigin() {
  const rmb = JSON.parse(readFileSync(`${root}vendor/daggerfall-arena/Arena/ARENADAG.RMB.json`, 'utf8')).RmbBlock;
  const rec = rmb.Misc3dObjectRecords.find((o) => Number(o.ModelIdNum) === 864102);
  const [r, c] = imperialArenaCell(),
    half = IMPERIAL_CELLS / 2;
  return [(c - half) * BLOCK_M + rec.XPos * 0.025, -rec.YPos * 0.025, (r + 1 - half) * BLOCK_M - (rec.ZPos + 4096) * 0.025];
}

/** The set's blocks in the far view's order, a slice at a time, with the slices' first blocks. */
export function setBlocks(passes = nearPasses(), slices = null) {
  const blocks = [],
    sliceStart = [];
  for (let s = 0; s < IMPERIAL_SPAN * IMPERIAL_SPAN; s++) {
    sliceStart.push(blocks.length);
    if (slices && !slices.includes(s)) continue;
    for (const b of fabricSetBlocks(imperialSliceRect(s))) {
      const hs = b.plots.map((p) => p.h).sort((x, y) => x - y);
      const gable = b.plots.filter((p) => p.roof !== 'flat').length * 2 > b.plots.length;
      const near = b.plots.length > 0 && isNear(centroid(b.corners), passes);
      blocks.push({
        corners: b.corners,
        court: b.court,
        flags:
          (b.court ? BLOCK_COURT : 0) |
          (b.park ? BLOCK_PARK : 0) |
          (b.square ? BLOCK_SQUARE : 0) |
          (gable ? BLOCK_GABLE : 0) |
          (near ? BLOCK_NEAR : 0) |
          (b.style.court === 'garden' ? BLOCK_GARDEN : 0),
        district: SET_DISTRICTS.indexOf(b.district),
        wall: SET_WALLS.indexOf(b.style.walls[0]),
        roof: SET_ROOFS.indexOf(b.style.roof),
        h: hs.length ? hs[Math.floor(hs.length / 2)] : 0,
        plots: b.plots.map((p) => ({
          q: p.q,
          eave: p.h,
          rise: p.ridge - p.h,
          roof: p.roof === 'gableS' ? ROOF_RIDGE_S : p.roof === 'gableT' ? ROOF_RIDGE_T : ROOF_FLAT,
          wall: SET_WALLS.indexOf(p.wall),
          roofTex: SET_ROOFS.indexOf(p.roofTex),
          tower: !!p.tower,
        })),
      });
    }
  }
  sliceStart.push(blocks.length);
  return { blocks, sliceStart };
}

/** The blocks under a point, through a grid of BUCKET-metre squares. */
const BUCKET = 64;
export function blockGrid(blocks) {
  const grid = new Map();
  for (const b of blocks) {
    const xs = b.corners.map((c) => c[0]),
      zs = b.corners.map((c) => c[1]);
    for (let bx = Math.floor(Math.min(...xs) / BUCKET); bx <= Math.floor(Math.max(...xs) / BUCKET); bx++)
      for (let bz = Math.floor(Math.min(...zs) / BUCKET); bz <= Math.floor(Math.max(...zs) / BUCKET); bz++) {
        const k = bx * 65536 + bz;
        if (!grid.has(k)) grid.set(k, []);
        grid.get(k).push(b);
      }
  }
  return (x, z) =>
    (grid.get(Math.floor(x / BUCKET) * 65536 + Math.floor(z / BUCKET)) ?? []).find((b) => inQuad(b.corners, x, z)) ??
    null;
}

/** What the streets lay at a point no landmark's tile covers: the fabric's ground code - a park's grass, a square's
 *  stone, a court's garden or yard, a building's footprint or a street - read off the blocks. */
function streetGround(x, z, blockAt) {
  const b = blockAt(x, z);
  if (!b) return hoodAt(x, z)?.kind === 'park' ? GROUND.park : GROUND.street;
  if (b.flags & BLOCK_PARK) return GROUND.park;
  if (b.flags & BLOCK_SQUARE) return GROUND.square;
  if (b.court && inQuad(b.court, x, z)) return GROUND.court;
  return b.plots.length ? GROUND.building : GROUND.street;
}

/** The ground's code at a point: the landmarks' tile law where it speaks, the streets' ground where it does not. */
export function groundCodeAt(wx, wz, blockAt) {
  const t = imperialTile(wx, wz);
  if (t === 0) return GROUND_WATER;
  if (t === 1) return GROUND_SAND;
  if (t === 2) return GROUND_GRASS;
  if (t === 3) return GROUND_STONE;
  if (t === OPEN_TILE) return GROUND_OPEN;
  const g = streetGround(wx, wz, blockAt);
  if (g === GROUND.park || (g === GROUND.court && hoodAt(wx, wz)?.style.court === 'garden')) return GROUND_GRASS;
  return g === GROUND.square ? GROUND_STONE : GROUND_STREET;
}

/** The ground's codes, a row at a time from the plan's north-west corner. */
export function setGround(blocks, N = SET_GROUND_N, span = SET_GROUND_SPAN) {
  const blockAt = blockGrid(blocks),
    out = new Uint8Array(N * N),
    m = span / N;
  for (let y = 0; y < N; y++)
    for (let x = 0; x < N; x++) out[y * N + x] = groundCodeAt((x + 0.5) * m - span / 2, (y + 0.5) * m - span / 2, blockAt);
  return out;
}

/** Whether a tree stands at a tile's centre: the landmarks' lawns' (imperialTree) or the streets' parks' and courts'
 *  (fabricTreeOf). */
export function treeAt(x, z, blockAt) {
  if (x * x + z * z > (IMPERIAL.isle + 20) ** 2) return false;
  const t = imperialTile(x, z);
  if (t === 2) return imperialTree(x, z) >= 0;
  if (t !== -1) return false;
  const g = streetGround(x, z, blockAt);
  if (g === GROUND.court) return fabricTreeOf(GROUND.court, x, z, IMPERIAL_TREES) >= 0;
  if (g === GROUND.park && !fabricParkPath(x, z)) return fabricTreeOf(GROUND.park, x, z, IMPERIAL_TREES) >= 0;
  return false;
}

/** The trees' tile mask, a row at a time from the north-west. */
export function setTrees(blocks, R = SET_TREE_R, tile = SET_TREE_TILE) {
  const blockAt = blockGrid(blocks),
    n = 2 * R,
    out = new Uint8Array(Math.ceil((n * n) / 8));
  for (let j = -R; j < R; j++)
    for (let i = -R; i < R; i++)
      if (treeAt((i + 0.5) * tile, (j + 0.5) * tile, blockAt)) {
        const k = (j + R) * n + (i + R);
        out[k >> 3] |= 1 << (k & 7);
      }
  return out;
}

/** The whole set's source. */
export function bakeSet() {
  const { blocks, sliceStart } = setBlocks();
  return {
    sliceStart,
    blocks,
    groundN: SET_GROUND_N,
    groundSpan: SET_GROUND_SPAN,
    ground: setGround(blocks),
    treeR: SET_TREE_R,
    treeTile: SET_TREE_TILE,
    trees: setTrees(blocks),
    arena: arenaOrigin(),
  };
}

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  const t0 = performance.now();
  const bytes = encodeSet(bakeSet());
  const packed = gzipSync(bytes, { level: 9 });
  if (process.argv.includes('--check')) {
    let same = false;
    try {
      same = Buffer.compare(gunzipSync(readFileSync(SET_FILE)), Buffer.from(bytes)) === 0;
    } catch {
      /* no file */
    }
    console.log(same ? 'the set matches the city' : 'the set is stale: run node tools/introSet.mjs');
    if (!same) process.exitCode = 1;
  } else {
    writeFileSync(SET_FILE, packed);
    console.log(`wrote ${SET_FILE}: ${bytes.length} bytes, ${packed.length} packed`);
  }
  console.log(`${((performance.now() - t0) / 1000).toFixed(1)} s`);
}
