// Finds where Daggerfall's own Bay map stands on the lore heightmap's master, and so the continent's size at the Bay's
// own scale (819.2 m a pixel).
//
//     ARENA2_PATH=... node tools/loreTamriel/registerBay.mjs <masterBase>
//
// The Bay's land (WOODS.WLD and CLIMATE.PAK under the overworld's water law) is matched to the master's land (over
// SEA_LEVEL) by a scale and an offset. The search keeps to a window round the lore map's Iliac Bay: open-ended, the
// Bay's wide sea matched the open sea off Hammerfell instead. Daggerfall drew a wider bay than the lore map, so the
// agreement is partial and the seam needs its own warp; the scale is what this measures.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { isMain } from '../lib/isMain.mjs';
import { readMaster, SEA_LEVEL } from './reduceHeightmap.mjs';

/** The Bay's map, in its own pixels. */
const BAY_WIDTH = 1000;
const BAY_HEIGHT = 500;
/** Where the search looks, for a master reduced by 4: scales (master px a Bay px) and the Bay origin's range. */
export const SEARCH_WINDOW = Object.freeze({ scaleMin: 0.6, scaleMax: 1.3, originX: [900, 1600], originY: [1000, 1800] });

/**
 * The Bay's land on a coarse grid: each cell the majority of four samples.
 * @param {(x: number, y: number) => boolean} bayLand a Bay pixel's land
 * @param {number} step Bay pixels a cell
 * @returns {{ cells: Uint8Array, columns: number, rows: number, step: number }} the mask
 */
export function bayMask(bayLand, step) {
  const columns = Math.floor(BAY_WIDTH / step);
  const rows = Math.floor(BAY_HEIGHT / step);
  const cells = new Uint8Array(columns * rows);
  const samples = [
    [0.25, 0.25],
    [0.75, 0.25],
    [0.25, 0.75],
    [0.75, 0.75],
  ];
  for (let row = 0; row < rows; row++)
    for (let column = 0; column < columns; column++) {
      let land = 0;
      for (const [dx, dy] of samples) if (bayLand(Math.floor((column + dx) * step), Math.floor((row + dy) * step))) land++;
      cells[row * columns + column] = land >= 2 ? 1 : 0;
    }
  return { cells, columns, rows, step };
}

/**
 * How well the Bay's mask agrees with the master's land under a placement: the mean of land's and sea's
 * intersection-over-union, so neither the Bay's land nor its sea outweighs the other.
 * @param {ReturnType<typeof bayMask>} mask the Bay's mask
 * @param {(x: number, y: number) => number} masterLand 1 where the master is land at a master point
 * @param {{ scaleX: number, scaleY: number, originX: number, originY: number }} placement Bay px to master px
 * @returns {number} 0..1
 */
export function placementAgreement(mask, masterLand, placement) {
  let landBoth = 0, landEither = 0, seaBoth = 0, seaEither = 0;
  for (let row = 0; row < mask.rows; row++)
    for (let column = 0; column < mask.columns; column++) {
      const bay = mask.cells[row * mask.columns + column];
      const lore = masterLand(
        placement.originX + (column + 0.5) * mask.step * placement.scaleX,
        placement.originY + (row + 0.5) * mask.step * placement.scaleY,
      );
      if (bay && lore) landBoth++;
      if (bay || lore) landEither++;
      if (!bay && !lore) seaBoth++;
      if (!bay || !lore) seaEither++;
    }
  return (landBoth / Math.max(1, landEither) + seaBoth / Math.max(1, seaEither)) / 2;
}

/**
 * Searches the window on a coarse mask, then climbs on a finer one, one scale for both axes.
 * @param {(x: number, y: number) => boolean} bayLand a Bay pixel's land
 * @param {(x: number, y: number) => number} masterLand the master's land at a master point
 * @param {typeof SEARCH_WINDOW} window where to search
 * @returns {{ scaleX: number, scaleY: number, originX: number, originY: number, agreement: number }} the placement
 */
export function registerBay(bayLand, masterLand, window = SEARCH_WINDOW) {
  const coarse = bayMask(bayLand, 10);
  let best = { scaleX: 0, scaleY: 0, originX: 0, originY: 0, agreement: -1 };
  for (let scale = window.scaleMin; scale <= window.scaleMax; scale += 0.02)
    for (let originX = window.originX[0]; originX < window.originX[1]; originX += 8)
      for (let originY = window.originY[0]; originY < window.originY[1]; originY += 8) {
        const placement = { scaleX: scale, scaleY: scale, originX, originY };
        const agreement = placementAgreement(coarse, masterLand, placement);
        if (agreement > best.agreement) best = { ...placement, agreement };
      }
  const fine = bayMask(bayLand, 4);
  best.agreement = placementAgreement(fine, masterLand, best);
  for (const step of [8, 4, 2, 1, 0.5]) {
    for (let moved = true; moved; ) {
      moved = false;
      const from = best;
      for (const scaleStep of [-0.0025 * step, 0, 0.0025 * step])
        for (const dx of [-step, 0, step])
          for (const dy of [-step, 0, step]) {
            const scale = from.scaleX + scaleStep;
            const placement = { scaleX: scale, scaleY: scale, originX: from.originX + dx, originY: from.originY + dy };
            const agreement = placementAgreement(fine, masterLand, placement);
            if (agreement > best.agreement + 1e-9) {
              best = { ...placement, agreement };
              moved = true;
            }
          }
    }
  }
  return best;
}

if (isMain(import.meta.url)) {
  const [masterBase] = process.argv.slice(2);
  const arena2 = process.env.ARENA2_PATH;
  if (!masterBase || !arena2) {
    console.error('usage: ARENA2_PATH=... node tools/loreTamriel/registerBay.mjs <masterBase>');
    process.exit(1);
  }
  const { WoodsFile } = await import('../../src/formats/woodsFile.js');
  const { MapsFile } = await import('../../src/formats/mapsFile.js');
  const { isWaterPixel } = await import('../../src/ui/overworldModel.js');
  const bytes = (name) => new Uint8Array(readFileSync(join(arena2, name)));
  const woods = new WoodsFile();
  woods.load(bytes('WOODS.WLD'));
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  // BAY-OWN: the Bay's own data is what is being placed on the lore map
  const bayLand = (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), woods.getHeightMapValue(x, y));
  const master = readMaster(masterBase);
  const masterLand = (x, y) => {
    const column = Math.floor(x), row = Math.floor(y);
    if (column < 0 || row < 0 || column >= master.width || row >= master.height) return 0;
    return master.heights[row * master.width + column] > SEA_LEVEL ? 1 : 0;
  };
  const placement = registerBay(bayLand, masterLand);
  const toBay = (x, y) => [(x - placement.originX) / placement.scaleX, (y - placement.originY) / placement.scaleY];
  console.log(JSON.stringify({
    placement,
    kilometresPerMasterPixel: 0.8192 / placement.scaleX,
    masterInBayPixels: [toBay(0, 0), toBay(master.width, master.height)].map((p) => p.map(Math.round)),
  }));
}
