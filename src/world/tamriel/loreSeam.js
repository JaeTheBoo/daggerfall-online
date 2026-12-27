// @ts-check
// The seam between the lore land and Daggerfall's own Bay. Inside the Bay's rectangle the lore grid takes the Bay's own
// land and heights. In a band SEAM_BAND squares wide round it, the lore land is corrected to meet the Bay at its edge:
// the difference at the edge (in the coast's signed distance, and in height) is spread over the band as a membrane, a
// harmonic field that is the edge's difference at the rectangle and nothing at the band's outer edge. A small mismatch
// fades within a few cells and a wide one bends over a distance of its own size. Made on the player's machine from
// their own ARENA2, so no Bay-derived coast ships.
import { seaDistanceField } from './tamrielLand.js';

/** The band's width, map squares: the widest mismatch between the two coasts at the Bay's edge is some 7.5. */
export const SEAM_BAND = 8;
/** How far from its coast each map's distance counts, map squares: past it, deep land or deep sea, so the two agree. */
export const SEAM_REACH = 2;
/** The membrane's relaxation: passes over the band, and the over-relaxation factor that speeds them. */
export const SEAM_RELAX = Object.freeze({ passes: 200, over: 1.93 });

/**
 * A mask's signed distance to its edge, in the mask's pixels: positive on the mask, negative off it, 0 between the two.
 * @param {Uint8Array} mask 1 on the mask
 * @param {number} width the mask's width
 * @param {number} height the mask's height
 * @returns {Float32Array} the signed distance
 */
export function signedDistance(mask, width, height) {
  const inside = seaDistanceField(mask, width, height);
  const outside = seaDistanceField(
    mask.map((on) => (on ? 0 : 1)),
    width,
    height,
  );
  // seaDistanceField answers 0 where no edge is in the grid at all: that is as deep as can be, not on the edge
  const field = new Float32Array(mask.length);
  for (let index = 0; index < mask.length; index++)
    field[index] = mask[index] ? (inside[index] || Infinity) - 0.5 : 0.5 - (outside[index] || Infinity);
  return field;
}

/**
 * Relaxes fields towards harmonic over some of their cells (each the mean of its four neighbours), in place.
 * @param {Float32Array[]} fields the fields, each width wide
 * @param {number} width the fields' width
 * @param {Int32Array} free the cells that move; every other cell holds its value
 * @param {{ passes: number, over: number }} [relax] the relaxation
 */
export function relaxMembrane(fields, width, free, relax = SEAM_RELAX) {
  const { passes, over } = relax;
  for (let pass = 0; pass < passes; pass++)
    for (let k = 0; k < free.length; k++) {
      const index = free[k];
      for (const field of fields) {
        const mean = (field[index - 1] + field[index + 1] + field[index - width] + field[index + width]) / 4;
        field[index] += over * (mean - field[index]);
      }
    }
}

/**
 * The lore cells with the Bay seamed in: the Bay's own cells inside its rectangle, the band corrected to meet them.
 * @param {Uint8Array} cells the lore land's heights (0 at sea), width x height
 * @param {{ width: number, height: number, cellsPerUnit: number, bayPixelsPerUnit: number, bayOrigin: { x: number, y: number } }} frame the lore land's grid (LORE_LAND)
 * @param {{ width: number, height: number, landAt: (x: number, y: number) => boolean, heightAt: (x: number, y: number) => number }} bay the Bay's own map in its pixels: land by the game's one water law, heights in WOODS.WLD's bytes
 * @param {{ passes: number, over: number }} [relax] the membrane's relaxation
 * @returns {Uint8Array} the seamed cells
 */
export function seamLoreToBay(cells, frame, bay, relax = SEAM_RELAX) {
  const { width, cellsPerUnit } = frame;
  const cellsPerBayPixel = cellsPerUnit / frame.bayPixelsPerUnit;
  const left = frame.bayOrigin.x * cellsPerUnit;
  const top = frame.bayOrigin.y * cellsPerUnit;
  const right = left + bay.width * cellsPerBayPixel;
  const bottom = top + bay.height * cellsPerBayPixel;
  const band = SEAM_BAND * cellsPerUnit;
  const reach = SEAM_REACH * cellsPerUnit;
  const held = (value) => Math.max(-reach, Math.min(reach, value));

  const bayMask = new Uint8Array(bay.width * bay.height);
  for (let y = 0; y < bay.height; y++) for (let x = 0; x < bay.width; x++) bayMask[y * bay.width + x] = bay.landAt(x, y) ? 1 : 0;
  const bayDistance = signedDistance(bayMask, bay.width, bay.height);

  // a window of the rectangle, the band and the reach beyond it, so the lore's distance is whole within the band
  const margin = band + reach + 2;
  const windowLeft = Math.max(0, Math.floor(left - margin));
  const windowTop = Math.max(0, Math.floor(top - margin));
  const windowWidth = Math.min(width, Math.ceil(right + margin)) - windowLeft;
  const windowHeight = Math.min(frame.height, Math.ceil(bottom + margin)) - windowTop;
  const gridIndex = (local) => (Math.floor(local / windowWidth) + windowTop) * width + (local % windowWidth) + windowLeft;
  const loreMask = new Uint8Array(windowWidth * windowHeight);
  for (let local = 0; local < loreMask.length; local++) loreMask[local] = cells[gridIndex(local)] ? 1 : 0;
  const loreDistance = signedDistance(loreMask, windowWidth, windowHeight);

  const seamed = Uint8Array.from(cells);
  const coast = new Float32Array(loreMask.length);
  const relief = new Float32Array(loreMask.length);
  const free = [];
  const freeOut = [];
  for (let local = 0; local < loreMask.length; local++) {
    const column = (local % windowWidth) + windowLeft + 0.5;
    const row = Math.floor(local / windowWidth) + windowTop + 0.5;
    const outX = Math.max(left - column, 0, column - right);
    const outY = Math.max(top - row, 0, row - bottom);
    const out = Math.sqrt(outX * outX + outY * outY);
    if (out >= band) continue;
    if (out > 0) {
      free.push(local);
      freeOut.push(out);
      continue;
    }
    const x = Math.min(bay.width - 1, Math.floor((column - left) / cellsPerBayPixel));
    const y = Math.min(bay.height - 1, Math.floor((row - top) / cellsPerBayPixel));
    const bayHeight = bayMask[y * bay.width + x] ? Math.max(1, bay.heightAt(x, y)) : 0;
    coast[local] = held(bayDistance[y * bay.width + x] * cellsPerBayPixel) - held(loreDistance[local]);
    relief[local] = bayHeight - cells[gridIndex(local)];
    seamed[gridIndex(local)] = bayHeight;
  }
  // the relaxation starts from the edge's nearest value fading straight across the band, the membrane's shape along a
  // straight edge, so the passes are left only the corners and the bends
  const firstColumn = Math.ceil(left - 0.5) - windowLeft;
  const lastColumn = Math.floor(right - 0.5) - windowLeft;
  const firstRow = Math.ceil(top - 0.5) - windowTop;
  const lastRow = Math.floor(bottom - 0.5) - windowTop;
  free.forEach((local, k) => {
    const column = Math.min(lastColumn, Math.max(firstColumn, local % windowWidth));
    const row = Math.min(lastRow, Math.max(firstRow, Math.floor(local / windowWidth)));
    const edge = row * windowWidth + column;
    const fade = 1 - freeOut[k] / band;
    coast[local] = coast[edge] * fade;
    relief[local] = relief[edge] * fade;
  });
  const bandCells = Int32Array.from(free);
  relaxMembrane([coast, relief], windowWidth, bandCells, relax);
  for (const local of bandCells) {
    const index = gridIndex(local);
    const land = held(loreDistance[local]) + coast[local] > 0;
    seamed[index] = land ? Math.max(1, Math.min(255, Math.round(cells[index] + relief[local]))) : 0;
  }
  return seamed;
}

/**
 * The provinces with the Bay's own inside its rectangle, in place: each land cell there takes its Bay pixel's province.
 * @param {Uint8Array} provinces a province id a cell (loreBorders.js loreProvinces, over the seamed cells)
 * @param {Uint8Array} seamed the seamed cells (seamLoreToBay)
 * @param {{ width: number, cellsPerUnit: number, bayPixelsPerUnit: number, bayOrigin: { x: number, y: number } }} frame the lore land's grid
 * @param {{ width: number, height: number, provinceAt: (x: number, y: number) => number }} bay the Bay's own provinces, by pixel
 * @returns {Uint8Array} the provinces
 */
export function seamProvinces(provinces, seamed, frame, bay) {
  const cellsPerBayPixel = frame.cellsPerUnit / frame.bayPixelsPerUnit;
  const left = frame.bayOrigin.x * frame.cellsPerUnit;
  const top = frame.bayOrigin.y * frame.cellsPerUnit;
  for (let row = Math.ceil(top - 0.5); row + 0.5 <= top + bay.height * cellsPerBayPixel; row++)
    for (let column = Math.ceil(left - 0.5); column + 0.5 <= left + bay.width * cellsPerBayPixel; column++) {
      const index = row * frame.width + column;
      const x = Math.min(bay.width - 1, Math.floor((column + 0.5 - left) / cellsPerBayPixel));
      const y = Math.min(bay.height - 1, Math.floor((row + 0.5 - top) / cellsPerBayPixel));
      provinces[index] = seamed[index] ? bay.provinceAt(x, y) : 0;
    }
  return provinces;
}
