// @ts-check
// The Bay read into the grids its lines are made off (bayChains.js): the one law of water over the climate and the
// height byte, the region's index, and the mod's roads. The reads are the game's own, so they are the page's work; a
// row at a time, so a warm-up spreads them over idle moments.
import { CLIMATES } from '../../formats/mapsFile.js';
import { isWaterPixel } from '../overworldModel.js';
import { drain } from '../../world/tamriel/tamrielLines.js';

/** What the Bay is read through. `climateAt` and `regionAt` may answer -1 (the data's edge, a nameless pixel).
 * @typedef {{ width: number, height: number, heightBytes: ArrayLike<number>, climateAt?: (x: number, y: number) => number,
 *   regionAt?: (x: number, y: number) => number, regionCount?: number, roads?: any }} BaySource */

/**
 * Whether a pixel is land. The data's edge (-1) is not water, it is the edge.
 * @param {Pick<BaySource, 'width' | 'heightBytes' | 'climateAt'>} source @returns {(x: number, y: number) => boolean}
 */
export function landAt({ heightBytes, width, climateAt }) {
  return (x, y) => {
    const byte = heightBytes[y * width + x] ?? 0;
    const climate = climateAt?.(x, y) ?? CLIMATES.Woodlands;
    return !isWaterPixel(climate, byte);
  };
}

/** The politic map's own numbers start past this: a region's index is its byte less it. */
const POLITIC_BASE = 128;
/**
 * The region a pixel's border is drawn for, off the maps file's own read where it has one: that read carries the
 * fixups (the High Rock sea coast, one bad byte in the Wrothgarian Mountains) without which a pixel is nameless and its
 * neighbour's border is lost too. -1 where a pixel has no region.
 * @param {any} maps the maps file
 * @returns {(x: number, y: number) => number}
 */
function bayRegionAt(maps) {
  const regionCount = maps?.regionCount ?? 0;
  const read =
    typeof maps?.getRegionIndexAt === 'function'
      ? (/** @type {number} */ x, /** @type {number} */ y) => maps.getRegionIndexAt(x, y)
      : (/** @type {number} */ x, /** @type {number} */ y) => (maps?.getPoliticIndex?.(x, y) ?? -1) - POLITIC_BASE;
  return (x, y) => {
    const region = read(x, y);
    // BAY-OWN: MAPS.BSA's own regions, on its own map
    return region >= 0 && region < regionCount ? region : -1;
  };
}

/**
 * A world's Bay as its lines read it: one source for the map and for the warm-up before it, so both name one set.
 * @param {{ width: number, height: number, heightBytes: ArrayLike<number>, climateAt: BaySource['climateAt'], maps: any,
 *   roads: any }} world `maps` the maps file, `roads` the host's network or null
 * @returns {BaySource}
 */
export const baySourceOf = ({ maps, ...world }) => ({
  ...world,
  regionAt: bayRegionAt(maps),
  regionCount: maps?.regionCount ?? 0,
});

/**
 * The roads and tracks the Bay's sheet inks: the mod's own arrays alone, which carry `source: 'basic-roads'`. The
 * port's generated network on the Bay carries no such word and is never drawn on a map.
 * @param {any} net the host's network, or null
 * @returns {{ roads: ?Uint8Array, tracks: ?Uint8Array }}
 */
export function inkedPaths(net) {
  if (net?.source !== 'basic-roads') return { roads: null, tracks: null };
  return { roads: net.roads ?? null, tracks: net.tracks ?? null };
}

/**
 * The Bay's grids, a step a row.
 * @param {BaySource} source
 * @returns {Generator<undefined, import('./bayChains.js').BayGrids, unknown>}
 */
export function* bayGridSteps(source) {
  const { width, height, heightBytes, regionCount = 0, regionAt = () => -1 } = source;
  const isLand = landAt(source);
  const land = new Uint8Array(width * height),
    regions = new Int16Array(width * height).fill(-1);
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      if (!isLand(x, y)) continue;
      land[y * width + x] = 1;
      regions[y * width + x] = regionAt(x, y);
    }
    yield;
  }
  return { width, height, heightBytes, land, regions, regionCount, ...inkedPaths(source.roads) };
}

/**
 * The Bay's grids at once.
 * @param {BaySource} source
 */
export const bayGrids = (source) => drain(bayGridSteps(source));
