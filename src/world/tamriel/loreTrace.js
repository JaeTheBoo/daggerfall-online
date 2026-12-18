// @ts-check
// The lore trace: Tamriel as the game reads it, made on the player's machine from the lore land (loreLandData.js) and
// the player's own Bay. The Niben is carved to sea (loreNiben.js), the Imperial City's causeway is raised
// (loreCauseway.js), the lore's missing isles are raised (loreIsles.js), the Bay is seamed in (loreSeam.js), the
// provinces flood between the border lines (loreBorders.js),
// and inside the Bay's rectangle each land cell takes its own region's province. Land no province reaches is sea. The
// trace keeps a coarse cell a map square for the readers that walk that grid, and the fine cells for the land law and
// the ground.
import { decodeLoreCells } from './loreLand.js';
import { carveLoreNiben, loreNibenSquares } from './loreNiben.js';
import { raiseLoreCauseway } from './loreCauseway.js';
import { raiseLoreIsles } from './loreIsles.js';
import { seamLoreToBay, seamProvinces } from './loreSeam.js';
import { loreProvinces } from './loreBorders.js';
import { NO_PROVINCE } from './tamrielLand.js';
import { BAY_W, BAY_H } from './tamrielFrame.js';
import { REGION_RACES } from '../../formats/mapsTables.js';

/**
 * @typedef {{ pictureWidth: number, pictureHeight: number, width: number, height: number, cellsPerUnit: number,
 *   bayPixelsPerUnit: number, bayOrigin: { x: number, y: number }, cells: string }} LoreLand - loreLandData.js's shape
 */
/** @typedef {{ width: number, height: number, landAt: (x: number, y: number) => boolean, heightAt: (x: number, y: number) => number, provinceAt: (x: number, y: number) => number }} BayMap */
/** The province a Bay region stands in, by its people (mapsTables.js REGION_RACES): Bretons High Rock, Redguards Hammerfell. */
export const BAY_PROVINCE_OF_RACE = Object.freeze([1, 2]);

/**
 * The Bay's own map as buildLoreTrace reads it, from the game's reads by pixel. Every thread passes the files as they
 * came, so the page and the game server make the same trace.
 * @param {{ landAt: (x: number, y: number) => boolean, heightAt: (x: number, y: number) => number, regionAt: (x: number, y: number) => number }} reads
 * @returns {BayMap} the Bay's land, WOODS.WLD heights and province ids, by pixel
 */
export function bayOfReads({ landAt, heightAt, regionAt }) {
  const provinceAt = (x, y) => BAY_PROVINCE_OF_RACE[REGION_RACES[regionAt(x, y)]] ?? BAY_PROVINCE_OF_RACE[0];
  return { width: BAY_W, height: BAY_H, landAt, heightAt, provinceAt };
}

/**
 * Where the Bay stands on the lore land's frame, as tamrielFrame.js setTamrielFit takes it.
 * @param {LoreLand} lore the lore land
 * @returns {{ ox: number, oy: number, ppu: number }} the Bay's (0, 0) in Bay pixels from the frame's corner, and the scale
 */
export function loreFit(lore) {
  const ppu = lore.bayPixelsPerUnit;
  return { ox: lore.bayOrigin.x * ppu, oy: lore.bayOrigin.y * ppu, ppu };
}

/**
 * The lore trace over the player's Bay. A coarse square is land where most of its cells are, and takes the province most
 * of its land holds. Land no province reaches is sea. A square the Niben runs through is sea.
 * @param {LoreLand} lore the lore land
 * @param {BayMap} bay the Bay's own map by pixel: land, WOODS.WLD heights, province ids
 */
export function buildLoreTrace(lore, bay) {
  const { width, height, cellsPerUnit } = lore;
  const relief = seamLoreToBay(loreCells(lore), lore, bay);
  const labels = loreProvinces(relief, width, height, cellsPerUnit);
  seamProvinces(labels, relief, lore, bay);
  return traceOfCells(lore, relief, labels);
}

/**
 * The lore trace with no Bay seamed in: the lore land's own coasts everywhere, for a page that draws only the land past
 * the Bay (the staff's map). @param {LoreLand} lore the lore land
 */
export function loreTraceAlone(lore) {
  const relief = loreCells(lore);
  return traceOfCells(lore, relief, loreProvinces(relief, lore.width, lore.height, lore.cellsPerUnit));
}

/**
 * The lore land's fine cells as both traces take them: the Niben carved to sea, then the causeway and the isles raised.
 * @param {LoreLand} lore the lore land @returns {Uint8Array} the fine cells' heights, 0 for sea
 */
export const loreCells = (lore) =>
  raiseLoreIsles(raiseLoreCauseway(carveLoreNiben(decodeLoreCells(lore), lore), lore), lore);

/**
 * The trace of the fine cells and their provinces, with a coarse square a map square.
 * @param {LoreLand} lore @param {Uint8Array} relief the fine cells' heights, 0 for sea @param {Uint8Array} labels their provinces
 */
function traceOfCells(lore, relief, labels) {
  const { width, cellsPerUnit } = lore;
  // The heightmap draws isles past the nine provinces. They are sea, so the map, the ground and the lanes agree.
  for (let index = 0; index < labels.length; index++) if (!labels[index]) relief[index] = 0;

  const w = lore.pictureWidth;
  const h = lore.pictureHeight;
  const land = new Uint8Array(w * h);
  const province = new Uint8Array(w * h);
  const counts = new Uint32Array(NO_PROVINCE);   // the provinces' ids run below NO_PROVINCE
  const squareCells = cellsPerUnit * cellsPerUnit;
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      counts.fill(0);
      for (let row = y * cellsPerUnit; row < (y + 1) * cellsPerUnit; row++)
        for (let column = x * cellsPerUnit; column < (x + 1) * cellsPerUnit; column++) counts[labels[row * width + column]]++;
      if (2 * (squareCells - counts[0]) <= squareCells) continue;
      let most = 1;
      for (let id = 2; id < NO_PROVINCE; id++) if (counts[id] > counts[most]) most = id;
      land[y * w + x] = 1;
      province[y * w + x] = most;
    }
  for (const [x, y] of loreNibenSquares()) {
    land[y * w + x] = 0;
    province[y * w + x] = 0;
  }
  return { w, h, land, province, relief, cellsPerUnit, labels };
}

/**
 * The lore trace over the player's Bay, and its fit. The lore land's data loads as a chunk of its own. With IndexedDB the
 * trace is kept (loreTraceCache.js), and a returning boot over the same inputs takes it. The roads' kept answers stand
 * beside it (tamrielBootCache.js keptLandRegions), so the trace carries its key as `cacheKey`.
 * @param {BayMap} bay the Bay's own map (bayOfReads)
 * @param {{ store?: any }} [options] the store to keep it in (loreTraceCache.js loreStore); none on the game server
 */
export async function preloadLoreTrace(bay, options = {}) {
  const { LORE_LAND } = await import('./loreLandData.js');
  const fit = loreFit(LORE_LAND);
  const cache = await import('./loreTraceCache.js');
  const store = 'store' in options ? options.store : cache.loreStore();
  if (!store) return { trace: buildLoreTrace(LORE_LAND, bay), fit };
  const key = cache.loreKey(LORE_LAND, bay);
  const kept = await cache.keptLoreTrace(store, key);
  const trace = kept ?? buildLoreTrace(LORE_LAND, bay);
  if (!kept) await cache.keepLoreTrace(store, key, trace);
  await (await import('./tamrielBootCache.js')).loadKeptLands(store, key);
  return { trace: Object.assign(trace, { cacheKey: key }), fit };
}
