// @ts-check
// The lore land: Tamriel past the Bay as Transbot9's All Tamriel Heightmap draws it, bent onto the coasts of ESO's 2023
// map and baked by tools/loreTamriel/bakeLoreLand.mjs into loreLandData.js. A cell is a height in WOODS.WLD's bytes, 0 at sea.
//
// The cells ship gradient-filtered (each the difference from left + above - upper-left, clamped) and raw-deflated: the
// filter turns smooth ground into small numbers deflate packs well. Pure, so the terrain and roads workers can hold it.
import { inflateRaw } from '../../formats/rawDeflate.js';

/**
 * The gradient predictor for a cell: left + above - upper-left, clamped to a byte (0 past the grid's edge).
 * @param {Uint8Array} cells the unfiltered grid
 * @param {number} width the grid's width
 * @param {number} index the cell
 * @returns {number} 0..255
 */
function gradientPrediction(cells, width, index) {
  const column = index % width;
  const left = column ? cells[index - 1] : 0;
  const above = index >= width ? cells[index - width] : 0;
  const upperLeft = column && index >= width ? cells[index - width - 1] : 0;
  return Math.max(0, Math.min(255, left + above - upperLeft));
}

/**
 * Filters a grid for packing: each cell less its gradient prediction, mod 256.
 * @param {Uint8Array} cells the grid
 * @param {number} width the grid's width
 * @returns {Uint8Array} the filtered grid
 */
export function gradientFilter(cells, width) {
  const filtered = new Uint8Array(cells.length);
  for (let index = 0; index < cells.length; index++) filtered[index] = (cells[index] - gradientPrediction(cells, width, index)) & 255;
  return filtered;
}

/**
 * Undoes gradientFilter, in place.
 * @param {Uint8Array} filtered the filtered grid, unfiltered on return
 * @param {number} width the grid's width
 * @returns {Uint8Array} the grid
 */
export function gradientUnfilter(filtered, width) {
  for (let index = 0; index < filtered.length; index++) filtered[index] = (filtered[index] + gradientPrediction(filtered, width, index)) & 255;
  return filtered;
}

/**
 * The lore land's cells from its data module's shape.
 * @param {{ width: number, height: number, cells: string }} data the module's LORE_LAND
 * @returns {Uint8Array} width x height heights, row-major, 0 at sea
 */
export function decodeLoreCells(data) {
  const binary = globalThis.atob(data.cells);
  const packed = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index++) packed[index] = binary.charCodeAt(index);
  const cells = gradientUnfilter(inflateRaw(packed), data.width);
  if (cells.length !== data.width * data.height) throw new Error(`lore land: ${cells.length} cells, not ${data.width} x ${data.height}`);
  return cells;
}
