// Bakes the lore land: Tamriel's heights from Transbot9's All Tamriel Heightmap, bent onto the coasts of ESO's 2023 map
// past the Bay, on the map grid the continent is drawn on, at the Bay's own scale.
//
//     ARENA2_PATH=... node tools/loreTamriel/bakeLoreLand.mjs <masterBase>
//
// The grid is the master's own: a map square is MASTER_PX_PER_UNIT master pixels, so the whole master is the frame, and a
// cell is a box of master pixels. A cell's byte is its height in WOODS.WLD's units (0 at sea), by one power curve fitted
// to the Bay's own heights where the lore map draws the Bay. Only the lore land ships: the Bay's data is read for two
// numbers (the curve's), and the seam into the Bay's coasts is made on the player's machine.
//
// The bend lies beside the master: the coast it aims at, `<masterBase>.aim`, and its field, `<masterBase>.bend`
// (bendLoreLand.mjs). Past the Bay's rectangle each cell reads the master at its place in the field. Its coast is the
// aim's, blended into the heightmap's towards the rectangle (bendField.mjs esoShareAt), so the seam sees its own. Lake Rumare
// and the Niben, the one water inside the heightmap's land, go where the field carries them. Other inland water fills,
// and land ESO draws where the bent heightmap has sea gets new ground (newGround.mjs).
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { deflateRawSync } from 'node:zlib';
import { isMain } from '../lib/isMain.mjs';
import { readMaster, SEA_LEVEL } from './reduceHeightmap.mjs';
import { displacementAt, esoShareAt, freedomAt, readField } from './bendField.mjs';
import { readCoast } from './esoCoast.mjs';
import { bilinear, signedDistance } from './fieldMath.mjs';
import { growNewGround } from './newGround.mjs';
import { gradientFilter } from '../../src/world/tamriel/loreLand.js';
import { BAY_H, BAY_W } from '../../src/world/tamriel/tamrielFrame.js';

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
/** The Bay's twins: ESO's map draws Glenumbra and Betnikh (Daggerfall's Betony) some 15 map squares west of the Bay's
 *  own, and the bend keeps them past the Bay's edge as isles. A point on each, map squares: its land piece is sea. */
export const BAY_TWINS = Object.freeze([Object.freeze([58.05, 95.39]), Object.freeze([63.09, 116.38])]);
/** The most cells a twin holds: a flood past it has reached land that is no twin. */
const TWIN_MOST_CELLS = 12000;
/** A point of Lake Rumare on the unbent heightmap, map squares: the lake and the Niben are the water it floods. */
export const LORE_LAKE_SEED = Object.freeze([160.06, 132.06]);
/** How far from its coast each signed distance counts where the two coasts are blended, cells. */
const COAST_BLEND_CLAMP = 64;

/** @typedef {{ width: number, height: number, aboveSea: Float32Array }} CellHeights - master units over sea a cell */
/** @typedef {{ field: import('./bendField.mjs').BendField, aim: { width: number, height: number, land: Uint8Array } }} Bend */

/**
 * The Bay's rectangle on the frame, map squares.
 * @returns {import('./bendField.mjs').SquareBox} the box
 */
export function bayRectangle() {
  const u0 = BAY_PLACEMENT.originX / MASTER_PX_PER_UNIT;
  const v0 = BAY_PLACEMENT.originY / MASTER_PX_PER_UNIT;
  const squaresPerBayPixel = BAY_PLACEMENT.scale / MASTER_PX_PER_UNIT;
  return { u0, v0, u1: u0 + BAY_W * squaresPerBayPixel, v1: v0 + BAY_H * squaresPerBayPixel };
}

/**
 * Reads the bend's inputs beside the master.
 * @param {string} masterBase the master's base path
 * @returns {Bend} the field and the coast it aims at
 */
export function readBend(masterBase) {
  return { field: readField(`${masterBase}.bend`), aim: readCoast(`${masterBase}.aim`) };
}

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
 * The lore land's cells: the master's heights bent onto ESO's coasts (bendHeights), each 0 at sea, else its byte by
 * the curve (at least 1); the bend's new land given its ground; the Bay's twins and land pieces under SPECK_CELLS
 * cells dropped.
 * @param {{ width: number, height: number, heights: Uint16Array }} master the master
 * @param {{ scale: number, power: number }} curve the height curve
 * @param {Bend} bend the field and the coast it aims at
 * @returns {{ width: number, height: number, cells: Uint8Array }} the grid
 */
export function bakeCells(master, curve, bend) {
  const unbent = cellHeights(master);
  const { width, height } = unbent;
  const { aboveSea, isNew } = bendHeights(unbent, bend);
  const cells = new Uint8Array(width * height);
  for (let at = 0; at < cells.length; at++)
    if (aboveSea[at] > 0 && !isNew[at]) {
      const byte = Math.round(curve.scale * aboveSea[at] ** curve.power);
      cells[at] = Math.max(1, Math.min(CEILING_BYTE, byte));
    }
  growNewGround(cells, isNew, width, height, CEILING_BYTE);
  dropBayTwins(cells, width);
  dropSpecks(cells, width, height);
  return { width, height, cells };
}

/**
 * Each cell's height over sea level: the mean of its box of master pixels.
 * @param {{ width: number, height: number, heights: Uint16Array }} master the master
 * @returns {CellHeights} the heights, master units, at or under 0 at sea
 */
export function cellHeights(master) {
  const box = MASTER_PX_PER_UNIT / CELLS_PER_UNIT;
  const width = Math.floor(master.width / box);
  const height = Math.floor(master.height / box);
  const aboveSea = new Float32Array(width * height);
  for (let row = 0; row < height; row++)
    for (let column = 0; column < width; column++) {
      let sum = 0;
      for (let j = 0; j < box; j++)
        for (let i = 0; i < box; i++) sum += master.heights[(row * box + j) * master.width + column * box + i];
      aboveSea[row * width + column] = sum / (box * box) - SEA_LEVEL;
    }
  return { width, height, aboveSea };
}

/**
 * The heights bent onto ESO's coasts past the Bay's rectangle, and the land the bend adds.
 * @param {CellHeights} unbent the heightmap's heights
 * @param {Bend} bend the field and the coast it aims at
 * @returns {{ aboveSea: Float32Array, isNew: Uint8Array }} the bent heights (over 0 on the heightmap's land), and 1 on
 *   new land
 */
export function bendHeights(unbent, { field, aim }) {
  const { width, height } = unbent;
  const size = width * height;
  const box = bayRectangle();
  const lake = lakeCells(unbent);
  const aboveSea = new Float32Array(size);
  const bentLand = new Uint8Array(size);
  const aimLand = new Uint8Array(size);
  const keptLake = new Uint8Array(size);
  for (let row = 0; row < height; row++)
    for (let column = 0; column < width; column++) {
      const at = row * width + column;
      const u = (column + 0.5) / CELLS_PER_UNIT;
      const v = (row + 0.5) / CELLS_PER_UNIT;
      if (!freedomAt(u, v, box)) {
        aboveSea[at] = unbent.aboveSea[at];
      } else {
        const [du, dv] = displacementAt(field, u, v);
        const sourceColumn = column + du * CELLS_PER_UNIT;
        const sourceRow = row + dv * CELLS_PER_UNIT;
        aboveSea[at] = bilinear(unbent.aboveSea, width, height, sourceColumn, sourceRow);
        const nearest =
          Math.max(0, Math.min(height - 1, Math.round(sourceRow))) * width +
          Math.max(0, Math.min(width - 1, Math.round(sourceColumn)));
        keptLake[at] = lake[nearest];
      }
      bentLand[at] = aboveSea[at] > 0 ? 1 : 0;
      aimLand[at] = aim.land[at];
    }
  const bentSigned = signedDistance(bentLand, width, height, COAST_BLEND_CLAMP);
  const aimSigned = signedDistance(aimLand, width, height, COAST_BLEND_CLAMP);
  const isNew = new Uint8Array(size);
  const isSea = new Uint8Array(size);
  for (let at = 0; at < size; at++) {
    const u = ((at % width) + 0.5) / CELLS_PER_UNIT;
    const v = (Math.floor(at / width) + 0.5) / CELLS_PER_UNIT;
    if (!freedomAt(u, v, box)) {
      isSea[at] = bentLand[at] ? 0 : 1;
      continue;
    }
    const esoShare = esoShareAt(u, v, box);
    const land = (1 - esoShare) * bentSigned[at] + esoShare * aimSigned[at] > 0;
    if (keptLake[at] || !land) isSea[at] = 1;
    else if (!bentLand[at]) isNew[at] = 1;
  }
  // water past the rectangle that reaches neither the frame's edge nor the lake is land
  const open = new Uint8Array(size);
  const stack = [];
  for (let at = 0; at < size; at++) {
    const column = at % width;
    const row = (at - column) / width;
    const onEdge = column === 0 || row === 0 || column === width - 1 || row === height - 1;
    if (isSea[at] && (onEdge || keptLake[at])) {
      open[at] = 1;
      stack.push(at);
    }
  }
  while (stack.length) {
    const at = /** @type {number} */ (stack.pop());
    const column = at % width;
    for (const near of [column > 0 ? at - 1 : -1, column < width - 1 ? at + 1 : -1, at - width, at + width])
      if (near >= 0 && near < size && isSea[near] && !open[near]) {
        open[near] = 1;
        stack.push(near);
      }
  }
  for (let at = 0; at < size; at++) {
    if (!isSea[at] || open[at]) continue;
    const u = ((at % width) + 0.5) / CELLS_PER_UNIT;
    const v = (Math.floor(at / width) + 0.5) / CELLS_PER_UNIT;
    if (freedomAt(u, v, box)) isNew[at] = 1;
  }
  for (let at = 0; at < size; at++) if (isSea[at] && !isNew[at]) aboveSea[at] = Math.min(aboveSea[at], 0);
  return { aboveSea, isNew };
}

/**
 * The unbent heightmap's Lake Rumare and Niben: the sea cells the lake's seed floods, 4-connected.
 * @param {CellHeights} unbent the heightmap's heights
 * @returns {Uint8Array} 1 on the lake
 */
function lakeCells({ width, height, aboveSea }) {
  const lake = new Uint8Array(width * height);
  const seed = Math.floor(LORE_LAKE_SEED[1] * CELLS_PER_UNIT) * width + Math.floor(LORE_LAKE_SEED[0] * CELLS_PER_UNIT);
  const stack = [seed];
  lake[seed] = 1;
  while (stack.length) {
    const at = /** @type {number} */ (stack.pop());
    const column = at % width;
    for (const near of [column > 0 ? at - 1 : -1, column < width - 1 ? at + 1 : -1, at - width, at + width])
      if (near >= 0 && near < lake.length && aboveSea[near] <= 0 && !lake[near]) {
        lake[near] = 1;
        stack.push(near);
      }
  }
  return lake;
}

/**
 * Clears the land piece, 4-connected, that holds each of BAY_TWINS' points, in place.
 * @param {Uint8Array} cells the grid
 * @param {number} width the grid's width
 */
function dropBayTwins(cells, width) {
  for (const [u, v] of BAY_TWINS) {
    const start = Math.floor(v * CELLS_PER_UNIT) * width + Math.floor(u * CELLS_PER_UNIT);
    if (!cells[start]) throw new Error(`the Bay's twin at ${u}, ${v} is not land`);
    const piece = [start];
    const seen = new Set(piece);
    for (let k = 0; k < piece.length; k++) {
      const at = piece[k], column = at % width;
      for (const next of [at - 1, at + 1, at - width, at + width]) {
        if (next < 0 || next >= cells.length || Math.abs((next % width) - column) > 1) continue;
        if (cells[next] && !seen.has(next)) {
          seen.add(next);
          piece.push(next);
        }
      }
      if (piece.length > TWIN_MOST_CELLS) throw new Error(`the Bay's twin at ${u}, ${v} runs past ${TWIN_MOST_CELLS} cells`);
    }
    for (const at of piece) cells[at] = 0;
  }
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
  const grid = bakeCells(master, curve, readBend(masterBase));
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
