// @ts-check
// The Imperial City's causeway, raised in the lore land. Talos Bridge (imperialCity.js bridgeLine) crosses the city's
// own lake due west and lands at the span's edge. Past the span the heightmap draws more of Lake Rumare: a narrow
// channel, an islet and the lake's west arm, so no road reached the city overland. The causeway carries the bridge's
// line on west over them to the lake's west shore, at the shore's own height.
import { toSegment } from './loreNiben.js';

/** The causeway's course in map squares: from inside the city's span, on its centre's row, due west to the west shore. */
export const LORE_CAUSEWAY = Object.freeze([Object.freeze([167.61, 131.1573]), Object.freeze([163.9, 131.1573])]);
/** How near the course, in fine cells, a cell's centre lies to be raised: a causeway two cells wide. */
export const LORE_CAUSEWAY_HALF = 1;
/** The height a raised cell takes: the land's lowest, a shore's. */
export const LORE_CAUSEWAY_BYTE = 1;

/**
 * The fine cells with the causeway raised: each water cell near its course takes LORE_CAUSEWAY_BYTE, and land keeps its
 * own height. Changes `cells` in place and answers it.
 * @param {Uint8Array} cells the fine cells' heights, 0 for sea
 * @param {{ width: number, height: number, cellsPerUnit: number }} lore the lore land's grid
 */
export function raiseLoreCauseway(cells, { width, height, cellsPerUnit }) {
  const [[ax, ay], [bx, by]] = LORE_CAUSEWAY.map(([u, v]) => [u * cellsPerUnit, v * cellsPerUnit]);
  const x0 = Math.max(0, Math.floor(Math.min(ax, bx) - LORE_CAUSEWAY_HALF)),
    x1 = Math.min(width - 1, Math.ceil(Math.max(ax, bx) + LORE_CAUSEWAY_HALF));
  const y0 = Math.max(0, Math.floor(Math.min(ay, by) - LORE_CAUSEWAY_HALF)),
    y1 = Math.min(height - 1, Math.ceil(Math.max(ay, by) + LORE_CAUSEWAY_HALF));
  for (let y = y0; y <= y1; y++)
    for (let x = x0; x <= x1; x++) {
      const index = y * width + x;
      if (!cells[index] && toSegment(x + 0.5, y + 0.5, ax, ay, bx, by) <= LORE_CAUSEWAY_HALF)
        cells[index] = LORE_CAUSEWAY_BYTE;
    }
  return cells;
}
