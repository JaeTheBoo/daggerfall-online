// Bakes the lore land: Tamriel's coasts and heights from Transbot9's All Tamriel Heightmap, on the map grid the
// continent is drawn on, at the Bay's own scale.
//
//     ARENA2_PATH=... node tools/loreTamriel/bakeLoreLand.mjs <masterBase>
//
// The grid is the master's own: a map square is MASTER_PX_PER_UNIT master pixels, so the whole master is the frame, and a
// cell is a box of master pixels. A cell's byte is its height in WOODS.WLD's units (0 at sea), by one power curve fitted
// to the Bay's own heights where the lore map draws the Bay. Only the lore land ships: the Bay's data is read for two
// numbers (the curve's), and the seam into the Bay's coasts is made on the player's machine.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { deflateRawSync } from 'node:zlib';
import { isMain } from '../lib/isMain.mjs';
import { readMaster, SEA_LEVEL } from './reduceHeightmap.mjs';
import { gradientFilter } from '../../src/world/tamriel/loreLand.js';

const ROOT = fileURLToPath(new URL('../..', import.meta.url));
export const OUT = 'src/world/tamriel/loreLandData.js';
/** Master pixels a map square, each way: 5120 x 4096 master pixels make a 320 x 256 grid. */
export const MASTER_PX_PER_UNIT = 16;
/** Cells a map square, each way: a cell is 2 x 2 master pixels, about 1.6 km. */
export const CELLS_PER_UNIT = 8;
/** Where registerBay.mjs places the Bay on a master reduced by 4: master pixels a Bay pixel, and the Bay's (0, 0). */
export const BAY_PLACEMENT = Object.freeze({ scale: 1.035, originX: 1042, originY: 1270 });
/** The quantiles of the Bay's land the height curve is pinned to: its middle, and its high ground short of the peaks. */
export const CURVE_QUANTILES = Object.freeze({ low: 0.5, high: 0.99 });
/** The highest byte a cell may hold: the world's ceiling for raised ground. */
export const CEILING_BYTE = 180;
/** Land pieces smaller than this many cells are a master's noise, not islands. */
export const SPECK_CELLS = 3;

/**
 * The value at a quantile of a list of numbers.
 * @param {number[]} values the numbers
 * @param {number} share 0..1
 * @returns {number} the value
 */
export function quantile(values, share) {
  const sorted = Float64Array.from(values).sort();
  return sorted[Math.min(sorted.length - 1, Math.floor(share * sorted.length))];
}

/**
 * The power curve that turns a height above sea level (master units) into a WOODS byte: byte = scale * height ^ power,
 * through the two pinned quantiles of the Bay's land bytes and of the lore map's land within the Bay.
 * @param {number[]} bayBytes the Bay's land bytes
 * @param {number[]} loreHeights the lore map's land heights above sea within the Bay
 * @returns {{ scale: number, power: number }} the curve
 */
export function fitHeightCurve(bayBytes, loreHeights) {
  const byteLow = quantile(bayBytes, CURVE_QUANTILES.low);
  const byteHigh = quantile(bayBytes, CURVE_QUANTILES.high);
  const heightLow = quantile(loreHeights, CURVE_QUANTILES.low);
  const heightHigh = quantile(loreHeights, CURVE_QUANTILES.high);
  const power = Math.log(byteHigh / byteLow) / Math.log(heightHigh / heightLow);
  return { scale: byteHigh / heightHigh ** power, power };
}

/**
 * The lore land's cells: each the mean of its box of master pixels, 0 where that mean is at or under sea level, else its
 * byte by the curve (at least 1); land pieces under SPECK_CELLS cells dropped.
 * @param {{ width: number, height: number, heights: Uint16Array }} master the master
 * @param {{ scale: number, power: number }} curve the height curve
 * @returns {{ width: number, height: number, cells: Uint8Array }} the grid
 */
export function bakeCells(master, curve) {
  const box = MASTER_PX_PER_UNIT / CELLS_PER_UNIT;
  const width = Math.floor(master.width / box);
  const height = Math.floor(master.height / box);
  const cells = new Uint8Array(width * height);
  for (let row = 0; row < height; row++)
    for (let column = 0; column < width; column++) {
      let sum = 0;
      for (let j = 0; j < box; j++)
        for (let i = 0; i < box; i++) sum += master.heights[(row * box + j) * master.width + column * box + i];
      const aboveSea = sum / (box * box) - SEA_LEVEL;
      if (aboveSea > 0) {
        const byte = Math.round(curve.scale * aboveSea ** curve.power);
        cells[row * width + column] = Math.max(1, Math.min(CEILING_BYTE, byte));
      }
    }
  dropSpecks(cells, width, height);
  return { width, height, cells };
}

/**
 * Clears 4-connected land pieces under SPECK_CELLS cells, in place.
 * @param {Uint8Array} cells the grid
 * @param {number} width the grid's width
 * @param {number} height the grid's height
 */
function dropSpecks(cells, width, height) {
  const seen = new Uint8Array(cells.length);
  for (let start = 0; start < cells.length; start++) {
    if (!cells[start] || seen[start]) continue;
    const piece = [start];
    seen[start] = 1;
    for (let k = 0; k < piece.length; k++) {
      const at = piece[k], column = at % width;
      for (const next of [at - 1, at + 1, at - width, at + width]) {
        if (next < 0 || next >= cells.length || Math.abs((next % width) - column) > 1) continue;
        if (cells[next] && !seen[next]) {
          seen[next] = 1;
          piece.push(next);
        }
      }
    }
    if (piece.length < SPECK_CELLS) for (const at of piece) cells[at] = 0;
  }
}

/**
 * The module's text.
 * @param {{ width: number, height: number, cells: Uint8Array }} grid the cells
 * @param {{ scale: number, power: number }} curve the height curve
 * @returns {string} the module
 */
export function moduleText(grid, curve) {
  const unit = MASTER_PX_PER_UNIT;
  const bayPixelsPerUnit = unit / BAY_PLACEMENT.scale;
  const round = (value) => Math.round(value * 1e6) / 1e6;
  return `// @ts-check
// GENERATED by tools/loreTamriel/bakeLoreLand.mjs from Transbot9's All Tamriel Heightmap; do not edit, re-run the bake.
// A cell's byte is its height in WOODS.WLD's units, 0 at sea; the cells are gradient-filtered, raw deflate, base64.
export const LORE_LAND = Object.freeze({
  pictureWidth: ${grid.width / CELLS_PER_UNIT},
  pictureHeight: ${grid.height / CELLS_PER_UNIT},
  cellsPerUnit: ${CELLS_PER_UNIT},
  bayPixelsPerUnit: ${round(bayPixelsPerUnit)},
  bayOrigin: Object.freeze({ x: ${round(BAY_PLACEMENT.originX / unit)}, y: ${round(BAY_PLACEMENT.originY / unit)} }),
  curve: Object.freeze({ scale: ${round(curve.scale)}, power: ${round(curve.power)} }),
  width: ${grid.width},
  height: ${grid.height},
  cells: '${deflateRawSync(gradientFilter(grid.cells, grid.width), { level: 9 }).toString('base64')}',
});
`;
}

/**
 * Reads the Bay's land bytes and the lore map's land heights over the Bay's placement.
 * @param {string} arena2 the ARENA2 folder
 * @param {{ width: number, heights: Uint16Array }} master the master
 * @returns {Promise<{ bayBytes: number[], loreHeights: number[] }>} the two samples
 */
export async function sampleBay(arena2, master) {
  const { WoodsFile } = await import('../../src/formats/woodsFile.js');
  const { MapsFile } = await import('../../src/formats/mapsFile.js');
  const { isWaterPixel } = await import('../../src/ui/overworldModel.js');
  const bytes = (name) => new Uint8Array(readFileSync(join(arena2, name)));
  const woods = new WoodsFile();
  woods.load(bytes('WOODS.WLD'));
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const bayBytes = [];
  const loreHeights = [];
  // BAY-OWN: the Bay's own map, read whole for the curve's two numbers
  for (let y = 0; y < 500; y++)
    for (let x = 0; x < 1000; x++) {
      const byte = woods.getHeightMapValue(x, y);
      if (!isWaterPixel(maps.getClimateIndex(x, y), byte)) bayBytes.push(byte);
      const masterX = Math.floor(BAY_PLACEMENT.originX + (x + 0.5) * BAY_PLACEMENT.scale);
      const masterY = Math.floor(BAY_PLACEMENT.originY + (y + 0.5) * BAY_PLACEMENT.scale);
      const value = master.heights[masterY * master.width + masterX];
      if (value > SEA_LEVEL) loreHeights.push(value - SEA_LEVEL);
    }
  return { bayBytes, loreHeights };
}

if (isMain(import.meta.url)) {
  const [masterBase] = process.argv.slice(2);
  const arena2 = process.env.ARENA2_PATH;
  if (!masterBase || !arena2) {
    console.error('usage: ARENA2_PATH=... node tools/loreTamriel/bakeLoreLand.mjs <masterBase>');
    process.exit(1);
  }
  const master = readMaster(masterBase);
  const { bayBytes, loreHeights } = await sampleBay(arena2, master);
  const curve = fitHeightCurve(bayBytes, loreHeights);
  const grid = bakeCells(master, curve);
  const text = moduleText(grid, curve);
  writeFileSync(join(ROOT, OUT), text);
  let land = 0;
  let top = 0;
  for (const value of grid.cells) {
    if (!value) continue;
    land++;
    top = Math.max(top, value);
  }
  console.log(
    `lore land ${grid.width} x ${grid.height}: ${land} land cells, highest ${top}; curve ${curve.scale.toFixed(4)} * h^${curve.power.toFixed(4)}; module ${(text.length / 1024).toFixed(0)} KiB`,
  );
}
