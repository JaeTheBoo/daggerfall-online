// @ts-check
// The Niben carved into the lore land as sea. The heightmap draws the river thinner than a cell, so below the Niben
// Bay its water breaks into pools and no ship could sail from the Topal Bay up to Lake Rumare and the Imperial City.
// The course runs through the centres of the map squares that hold the river: the sea lanes cross the land a square
// at a time and read a square by its centre, so each square the river runs through is sea to them as well.

/** The Niben's course in map squares, one run a reach: from the lake below the Imperial City to the Niben Bay, and
 *  from the bay's tail down to the Topal Bay. */
export const LORE_NIBEN = Object.freeze(
  [
    [
      [169.5, 131.5],
      [169.5, 134.5],
      [170.5, 135.5],
      [170.5, 138.5],
    ],
    [
      [176.5, 152.5],
      [177.5, 153.5],
      [177.5, 158.5],
      [176.5, 158.5],
      [176.5, 159.5],
      [177.5, 160.5],
      [177.5, 167.5],
      [178.5, 168.5],
      [178.5, 175.5],
      [179.5, 176.5],
      [179.5, 177.5],
      [180.5, 178.5],
    ],
  ].map((run) => Object.freeze(run.map((p) => Object.freeze(p)))),
);
/** The Waterfront's arm, carved with the river: from under the Imperial City's south edge down its middle column, then
 *  east to the river. The carve round its first leg takes in the Waterfront canal's three columns, so the canal meets it
 *  a few rows past the city. Its last leg crosses the centre of the square under the city, so that square is sea to the
 *  lanes and the city's harbour moors there. */
export const LORE_WATERFRONT_ARM = Object.freeze(
  [
    [168.125, 132.375],
    [168.125, 132.5],
    [169.5, 132.5],
  ].map((p) => Object.freeze(p)),
);
/** The runs carved: the river's and the arm. */
const RUNS = [...LORE_NIBEN, LORE_WATERFRONT_ARM];
/** Every point carved, its runs in turn. */
const POINTS = RUNS.flat();
/** How near the course, in fine cells, a cell's centre lies to be carved: a channel four cells wide, about the size of a
 *  voyage's coarse cell (systems/travel/travelRoute.js LANE_CELL). Narrower, a voyage's grid loses the river between
 *  its two ends, and no ship sails from the Topal Bay to the Imperial City. */
export const LORE_NIBEN_HALF = 2;

/** Distance from (x, y) to the segment from a to b. @param {number} x @param {number} y @param {number} ax @param {number} ay @param {number} bx @param {number} by */
export function toSegment(x, y, ax, ay, bx, by) {
  const dx = bx - ax, dy = by - ay;
  const t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)));
  return Math.hypot(x - (ax + t * dx), y - (ay + t * dy));
}

/** Distance from (u, v) to the course, both in one unit: `scale` of them a map square. */
function toCourse(u, v, scale) {
  let near = Infinity;
  for (const run of RUNS)
    for (let k = 1; k < run.length; k++) {
      const [ax, ay] = run[k - 1], [bx, by] = run[k];
      near = Math.min(near, toSegment(u, v, ax * scale, ay * scale, bx * scale, by * scale));
    }
  return near;
}

/**
 * The fine cells with the Niben carved to sea (height 0). Changes `cells` in place and answers it.
 * @param {Uint8Array} cells the fine cells' heights, 0 for sea
 * @param {{ width: number, height: number, cellsPerUnit: number }} lore the lore land's grid
 */
export function carveLoreNiben(cells, { width, height, cellsPerUnit }) {
  const xs = POINTS.map((p) => p[0] * cellsPerUnit), ys = POINTS.map((p) => p[1] * cellsPerUnit);
  const x0 = Math.max(0, Math.floor(Math.min(...xs) - LORE_NIBEN_HALF - 1)), x1 = Math.min(width - 1, Math.ceil(Math.max(...xs) + LORE_NIBEN_HALF + 1));
  const y0 = Math.max(0, Math.floor(Math.min(...ys) - LORE_NIBEN_HALF - 1)), y1 = Math.min(height - 1, Math.ceil(Math.max(...ys) + LORE_NIBEN_HALF + 1));
  for (let y = y0; y <= y1; y++)
    for (let x = x0; x <= x1; x++) if (toCourse(x + 0.5, y + 0.5, cellsPerUnit) <= LORE_NIBEN_HALF) cells[y * width + x] = 0;
  return cells;
}

/** The map squares the Niben and the Waterfront's arm run through, [x, y] each: the ones whose centre lies on them. */
export function loreNibenSquares() {
  const xs = POINTS.map((p) => p[0]), ys = POINTS.map((p) => p[1]), out = [];
  for (let y = Math.floor(Math.min(...ys)); y <= Math.floor(Math.max(...ys)); y++)
    for (let x = Math.floor(Math.min(...xs)); x <= Math.floor(Math.max(...xs)); x++) if (toCourse(x + 0.5, y + 0.5, 1) < 1e-9) out.push([x, y]);
  return out;
}
