// @ts-check
// The Bay's inked lines off its grids: the shore, the provinces' borders and names, the roads, the tracks and the high
// ground's carets. Pure and light, so a worker makes them (mapInkWorker.js) while the game goes on. The page reads the
// grids with the game's own laws of water and region (bayGrids.js).
import { boundarySegments, linkSegments, inkChain, borderChains, regionCentroids, pathChains } from './mapLines.js';

/** @typedef {{ x: number, y: number }} Point */
/**
 * The Bay as the line builder reads it, a cell a map pixel: `land` 1 on land, `regions` the region's index or -1 (read
 * on land alone), `roads` and `tracks` the mod's own path bytes or null where none are inked.
 * @typedef {{ width: number, height: number, heightBytes: ArrayLike<number>, land: Uint8Array, regions: Int16Array,
 *   regionCount: number, roads: ?Uint8Array, tracks: ?Uint8Array }} BayGrids
 */

/** The height byte the bare rock begins at, where the high ground's carets begin. */
export const TREELINE_BYTE = 64;
/** The height byte the snow begins at: a caret there is a peak's. */
export const SNOWLINE_BYTE = 104;
/** How many map pixels apart the high ground's carets stand, a band. */
export const CARET_STEP = Object.freeze({ continent: 12, far: 6, mid: 3, near: 2 });

/**
 * The high ground: every land pixel from the treeline up, and whether it is over the snowline.
 * @param {Pick<BayGrids, 'width' | 'height' | 'heightBytes' | 'land'>} grids
 * @returns {{ x: number, y: number, peak: boolean }[]}
 */
export function highGround({ width, height, heightBytes, land }) {
  const out = [];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const byte = heightBytes[y * width + x] ?? 0;
      if (byte < TREELINE_BYTE || !land[y * width + x]) continue;
      out.push({ x, y, peak: byte >= SNOWLINE_BYTE });
    }
  }
  return out;
}

/**
 * The high ground thinned to each band's carets once, not at every paint: a far view would walk a hundred thousand
 * pixels a frame to draw three thousand carets.
 * @param {Pick<BayGrids, 'width' | 'height' | 'heightBytes' | 'land'>} grids
 */
function caretBands(grids) {
  const high = highGround(grids);
  const everyNth = (/** @type {number} */ step) => high.filter(({ x, y }) => x % step === 0 && y % step === 0);
  return Object.fromEntries(Object.entries(CARET_STEP).map(([band, step]) => [band, everyNth(step)]));
}

/**
 * Every line and caret of the Bay's sheet.
 * @param {BayGrids} grids
 */
export function bayChains(grids) {
  const { width, height, land, regions, regionCount } = grids;
  const isLand = (/** @type {number} */ x, /** @type {number} */ y) => land[y * width + x] === 1;
  const regionAt = (/** @type {number} */ x, /** @type {number} */ y) => regions[y * width + x];
  return {
    width,
    height,
    coast: linkSegments(boundarySegments(isLand, width, height)).map((chain) => inkChain(chain)),
    borders: borderChains({ width, height, regionAt, isLand }),
    roads: pathChains(grids.roads, width, height),
    tracks: pathChains(grids.tracks, width, height),
    regions: regionCentroids({ width, height, regionAt, isLand, regionCount }),
    highBands: caretBands(grids),
  };
}

/**
 * Chains as two flat arrays, moved between threads instead of cloned a point at a time.
 * @param {Point[][]} chains
 * @returns {{ points: Float64Array, lengths: Uint32Array }}
 */
export function packChains(chains) {
  const lengths = Uint32Array.from(chains, (chain) => chain.length);
  const points = new Float64Array(2 * lengths.reduce((sum, length) => sum + length, 0));
  let at = 0;
  for (const chain of chains) {
    for (const { x, y } of chain) {
      points[at++] = x;
      points[at++] = y;
    }
  }
  return { points, lengths };
}

/**
 * packChains read back.
 * @param {{ points: Float64Array, lengths: Uint32Array }} packed
 * @returns {Point[][]}
 */
export function unpackChains({ points, lengths }) {
  let at = 0;
  return Array.from(lengths, (length) => {
    const chain = new Array(length);
    for (let i = 0; i < length; i++, at += 2) chain[i] = { x: points[at], y: points[at + 1] };
    return chain;
  });
}

/** The parts of the sheet that are chains. */
const CHAIN_PARTS = /** @type {const} */ (['coast', 'borders', 'roads', 'tracks']);
/** What each caret takes packed: its column, its row, and 1 on a peak. */
const CARET_VALUES = 3;

/**
 * bayChains' answer packed to cross a thread, and the buffers to move with it.
 * @param {ReturnType<typeof bayChains>} chains
 */
export function packBayChains(chains) {
  const packed = Object.fromEntries(CHAIN_PARTS.map((part) => [part, packChains(chains[part])]));
  const carets = Object.fromEntries(
    Object.entries(chains.highBands).map(([band, list]) => [
      band,
      Uint16Array.from(list.flatMap(({ x, y, peak }) => [x, y, peak ? 1 : 0])),
    ]),
  );
  const { width, height, regions } = chains;
  return {
    answer: { width, height, regions, packed, carets },
    transfer: [
      ...Object.values(packed).flatMap(({ points, lengths }) => [points.buffer, lengths.buffer]),
      ...Object.values(carets).map((list) => list.buffer),
    ],
  };
}

/**
 * packBayChains read back: the very answer bayChains gave.
 * @param {ReturnType<typeof packBayChains>['answer']} answer
 * @returns {ReturnType<typeof bayChains>}
 */
export function unpackBayChains({ width, height, regions, packed, carets }) {
  const caretsOf = (/** @type {Uint16Array} */ list) =>
    Array.from({ length: list.length / CARET_VALUES }, (_, i) => ({
      x: list[i * CARET_VALUES],
      y: list[i * CARET_VALUES + 1],
      peak: list[i * CARET_VALUES + 2] === 1,
    }));
  const { coast, borders, roads, tracks } = packed;
  return {
    width,
    height,
    coast: unpackChains(coast),
    borders: unpackChains(borders),
    roads: unpackChains(roads),
    tracks: unpackChains(tracks),
    regions,
    highBands: Object.fromEntries(Object.entries(carets).map(([band, list]) => [band, caretsOf(list)])),
  };
}
