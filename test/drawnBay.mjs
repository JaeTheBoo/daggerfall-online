// @ts-check
// A Bay drawn from the lore land itself, for the tests that build the lore trace with no ARENA2: the lore land's own
// coasts and heights, its west half Breton and its east half Redguard.
import { LORE_LAND } from '../src/world/tamriel/loreLandData.js';
import { decodeLoreCells } from '../src/world/tamriel/loreLand.js';

const { width, cellsPerUnit, bayOrigin, bayPixelsPerUnit } = LORE_LAND;
const cellsPerBayPixel = cellsPerUnit / bayPixelsPerUnit;
const cells = decodeLoreCells(LORE_LAND);

/** The fine cell under a Bay pixel's centre. @param {number} x @param {number} y */
const cellOf = (x, y) =>
  Math.floor(bayOrigin.y * cellsPerUnit + (y + 0.5) * cellsPerBayPixel) * width +
  Math.floor(bayOrigin.x * cellsPerUnit + (x + 0.5) * cellsPerBayPixel);

/** @type {import('../src/world/tamriel/loreTrace.js').BayMap} */
export const drawnBay = Object.freeze({
  width: 1000,
  height: 500,
  landAt: (/** @type {number} */ x, /** @type {number} */ y) => cells[cellOf(x, y)] > 0,
  heightAt: (/** @type {number} */ x, /** @type {number} */ y) => cells[cellOf(x, y)],
  provinceAt: (/** @type {number} */ x) => (x < 500 ? 1 : 2),
});
