// @ts-check
// Isles the lore names and the heightmap leaves as sea, raised in the lore land: Bleakrock, Artaeum, Tempest and
// Horseshoe. Each is a low dome on an ellipse whose shore wanders a little, as tall as the heightmap's small isles, on
// sea cells alone. Horseshoe's middle is left to the sea, so the isle is the shape its name says.

/** The isles in map squares: `at` the centre, `r` the half-axes east and south, `peak` the dome's height in land bytes,
 *  `bite` a circle left as sea, and `province` the one each belongs to (loreBorders.js seeds it there).
 *  @type {ReadonlyArray<Readonly<{ name: string, province: string, at: readonly number[], r: readonly number[],
 *    peak: number, bite?: Readonly<{ at: readonly number[], r: number }> }>>} */
export const LORE_ISLES = Object.freeze(
  [
    { name: 'Bleakrock Isle', province: 'Skyrim', at: [184, 72.4], r: [0.9, 0.7], peak: 14 },
    { name: 'Artaeum', province: 'Sumurset', at: [89, 199], r: [1, 0.7], peak: 16 },
    { name: 'Tempest Island', province: 'Valenwood', at: [111, 157.1], r: [0.6, 0.42], peak: 10 },
    {
      name: 'Horseshoe Island',
      province: 'Valenwood',
      at: [115, 156.8],
      r: [0.7, 0.65],
      peak: 8,
      bite: { at: [115, 156.4], r: 0.32 },
    },
  ].map((isle) => Object.freeze(isle)),
);
/** How far an isle's shore wanders from its ellipse, as a share of the radius: two lobes and three. */
export const LORE_ISLE_WANDER = Object.freeze([0.08, 0.12]);
/** The least height a raised cell takes: a shore's. */
export const LORE_ISLE_SHORE = 1;

/**
 * An isle's height at a point, in land bytes: 0 off the isle or in its bite. Square roots only, so every engine
 * raises the same cells.
 * @param {(typeof LORE_ISLES)[number]} isle @param {number} u @param {number} v the point, map squares
 */
export function loreIsleHeight(isle, u, v) {
  if (isle.bite) {
    const bu = u - isle.bite.at[0],
      bv = v - isle.bite.at[1];
    if (bu * bu + bv * bv < isle.bite.r * isle.bite.r) return 0;
  }
  const eu = (u - isle.at[0]) / isle.r[0],
    ev = (v - isle.at[1]) / isle.r[1];
  const e = Math.sqrt(eu * eu + ev * ev);
  if (e === 0) return isle.peak;
  const c = eu / e,
    s = ev / e;
  const shore = 1 + LORE_ISLE_WANDER[0] * (2 * s * c) + LORE_ISLE_WANDER[1] * (4 * c * c * c - 3 * c);
  const t = e / shore;
  if (t >= 1) return 0;
  return Math.max(LORE_ISLE_SHORE, Math.round(isle.peak * (1 - t * t)));
}

/**
 * The fine cells with the isles raised: each sea cell whose centre an isle covers takes the isle's height there. Changes
 * `cells` in place and answers it.
 * @param {Uint8Array} cells the fine cells' heights, 0 for sea
 * @param {{ width: number, height: number, cellsPerUnit: number }} lore the lore land's grid
 */
export function raiseLoreIsles(cells, { width, height, cellsPerUnit }) {
  for (const isle of LORE_ISLES) {
    const x0 = Math.max(0, Math.floor((isle.at[0] - 2 * isle.r[0]) * cellsPerUnit)),
      x1 = Math.min(width - 1, Math.ceil((isle.at[0] + 2 * isle.r[0]) * cellsPerUnit));
    const y0 = Math.max(0, Math.floor((isle.at[1] - 2 * isle.r[1]) * cellsPerUnit)),
      y1 = Math.min(height - 1, Math.ceil((isle.at[1] + 2 * isle.r[1]) * cellsPerUnit));
    for (let y = y0; y <= y1; y++)
      for (let x = x0; x <= x1; x++) {
        const index = y * width + x;
        if (cells[index]) continue;
        const raised = loreIsleHeight(isle, (x + 0.5) / cellsPerUnit, (y + 0.5) / cellsPerUnit);
        if (raised) cells[index] = raised;
      }
  }
  return cells;
}
