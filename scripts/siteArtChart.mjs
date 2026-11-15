// The site's chart of Tamriel, drawn from the continent's relief: the heights the game ships for its own ground, so
// the coast and the ranges are the ones a player walks. The provinces, their borders and the Inner Sea's fill are
// the authored geography on the same grid. Nothing of a player's game files is read.
import { RELIEF_DATA } from '../src/world/tamriel/tamrielReliefData.js';
import { decodeRelief } from '../src/world/tamriel/tamrielRelief.js';
import { PROVINCES, BORDERS, SEAS, pts } from '../src/world/tamriel/tamrielGeography.js';
import { dot, ink, makeSheet, mixInk, patternOn } from './siteArtCanvas.mjs';

/** A cell at or under this height is water. */
export const CHART_SEA_LEVEL = 8.5;
/** Morrowind's inner water this far from its own coast is land on the game's map, in picture units. */
const INNER_SEA_FILL = 1.5;
/** How far from the Inner Sea's name its water is sought, in picture units. */
const INNER_SEA_REACH = 34;

const WIDE = RELIEF_DATA.w;
const TALL = RELIEF_DATA.h;
const SCALE = RELIEF_DATA.scale;

/** Each province's own earth, laid faintly over the heights so a reader tells one land from the next. */
const WASH = Object.freeze({
  HighRock: '#6a8a4a',
  Hammerfell: '#b0703a',
  Skyrim: '#8a9aaa',
  Imperial: '#8a8a4a',
  Morrowind: '#9a4a3a',
  BlackMarsh: '#3a6a4a',
  Elsweyr: '#c0903a',
  Valenwood: '#3a7a3a',
  Sumurset: '#9a9a5a',
});

/** The land's hues from the shore up to the snow. */
const HEIGHT_HUES = ['#3a4a2a', '#4c5a2e', '#66683a', '#807450', '#948a78', '#c8c8c0'].map((hue) => ink(hue));
/** The sea's hues from the surf out to the deep. */
const SEA_HUES = ['#3f6480', '#2a4a68', '#1d3654', '#142842', '#0e1d33'].map((hue) => ink(hue));

/** The cells inside any of `rings`, by rows. @param {number[][][]} rings @returns {Uint8Array} */
function cellsInside(rings) {
  const inside = new Uint8Array(WIDE * TALL);
  for (let row = 0; row < TALL; row++) {
    const mid = row + 0.5;
    const cuts = [];
    for (const ring of rings)
      for (let at = 0; at < ring.length; at++) {
        const from = ring[at];
        const to = ring[(at + 1) % ring.length];
        if (from[1] <= mid === to[1] <= mid) continue;
        cuts.push(from[0] + ((mid - from[1]) / (to[1] - from[1])) * (to[0] - from[0]));
      }
    cuts.sort((left, right) => left - right);
    for (let pair = 0; pair + 1 < cuts.length; pair += 2)
      for (let col = Math.max(0, Math.ceil(cuts[pair] - 0.5)); col <= Math.min(WIDE - 1, Math.floor(cuts[pair + 1] - 0.5)); col++) inside[row * WIDE + col] = 1;
  }
  return inside;
}

/** Each cell's distance, in cells, to the nearest cell that `near` holds. @param {(cell: number) => boolean} near */
function distanceTo(near) {
  const far = new Float32Array(WIDE * TALL).fill(1e9);
  for (let cell = 0; cell < far.length; cell++) if (near(cell)) far[cell] = 0;
  const pass = (from, to, step) => {
    for (let row = from; row !== to; row += step)
      for (let col = step > 0 ? 0 : WIDE - 1; col >= 0 && col < WIDE; col += step) {
        const cell = row * WIDE + col;
        if (col - step >= 0 && col - step < WIDE) far[cell] = Math.min(far[cell], far[cell - step] + 1);
        if (row - step >= 0 && row - step < TALL) {
          far[cell] = Math.min(far[cell], far[cell - step * WIDE] + 1);
          if (col > 0) far[cell] = Math.min(far[cell], far[cell - step * WIDE - 1] + Math.SQRT2);
          if (col < WIDE - 1) far[cell] = Math.min(far[cell], far[cell - step * WIDE + 1] + Math.SQRT2);
        }
      }
  };
  pass(0, TALL, 1);
  pass(TALL - 1, -1, -1);
  return far;
}

const ringCells = (names) => pts(names).map((point) => [point.x * SCALE, point.y * SCALE]);

/**
 * The heights the chart is drawn from. The water round Vvardenfell is land on the game's own map, so it is raised:
 * the fill starts at the Inner Sea's name and spreads through water that lies inside Morrowind and away from its
 * outer coast, and so never reaches the open sea.
 */
export function chartHeights() {
  const cells = decodeRelief(RELIEF_DATA);
  const heights = Float32Array.from(cells);
  const morrowind = PROVINCES.find((province) => province.key === 'Morrowind');
  const named = SEAS.find((sea) => sea.name === 'Inner Sea');
  if (!morrowind || !named) return heights;
  const inside = cellsInside(morrowind.rings.map(ringCells));
  const fromEdge = distanceTo((cell) => !inside[cell]);
  const [midX, midY] = [named.at[0] * SCALE, named.at[1] * SCALE];
  const reach = (cell) => Math.hypot((cell % WIDE) - midX, Math.floor(cell / WIDE) - midY);
  const open = (cell) => inside[cell] && fromEdge[cell] > INNER_SEA_FILL * SCALE && heights[cell] <= CHART_SEA_LEVEL && reach(cell) <= INNER_SEA_REACH * SCALE;
  let edge = [];
  const seen = new Uint8Array(heights.length);
  for (let cell = 0; cell < heights.length; cell++)
    if (open(cell) && reach(cell) <= 12 * SCALE) {
      edge.push(cell);
      seen[cell] = 1;
    }
  while (edge.length) {
    const next = [];
    for (const cell of edge) {
      heights[cell] = 14;
      for (const beside of [cell - 1, cell + 1, cell - WIDE, cell + WIDE])
        if (beside >= 0 && beside < heights.length && !seen[beside] && open(beside)) {
          seen[beside] = 1;
          next.push(beside);
        }
    }
    edge = next;
  }
  return heights;
}

/** The chart as a sheet, one cell of the relief a cell of the picture. */
export function tamrielChartSheet() {
  const heights = chartHeights();
  const sheet = makeSheet(WIDE, TALL);
  const land = (cell) => heights[cell] > CHART_SEA_LEVEL;
  const toLand = distanceTo(land);
  const province = new Int8Array(WIDE * TALL).fill(-1);
  PROVINCES.forEach((each, at) => {
    const inside = cellsInside(each.rings.map(ringCells));
    for (let cell = 0; cell < inside.length; cell++) if (inside[cell]) province[cell] = at;
  });
  const washes = PROVINCES.map((each) => ink(WASH[each.key] ?? '#808060'));
  let top = 0;
  for (const height of heights) top = Math.max(top, height);
  for (let row = 0; row < TALL; row++)
    for (let col = 0; col < WIDE; col++) {
      const cell = row * WIDE + col;
      if (!land(cell)) {
        const out = Math.min(SEA_HUES.length - 1.001, Math.sqrt(toLand[cell]) / 1.6);
        const band = Math.floor(out);
        dot(sheet, col, row, patternOn(col, row, out - band) ? SEA_HUES[band + 1] : SEA_HUES[band]);
        continue;
      }
      const rise = Math.min(0.999, ((heights[cell] - CHART_SEA_LEVEL) / (top - CHART_SEA_LEVEL)) ** 0.62) * (HEIGHT_HUES.length - 1);
      const step = Math.floor(rise);
      let hue = patternOn(col, row, rise - step) ? HEIGHT_HUES[step + 1] : HEIGHT_HUES[step];
      if (province[cell] >= 0 && step < 4) hue = mixInk(hue, washes[province[cell]], 0.3);
      // lit from the north-west: a slope that faces it is lighter, one that faces away darker
      const up = heights[Math.max(0, row - 1) * WIDE + Math.max(0, col - 1)];
      const down = heights[Math.min(TALL - 1, row + 1) * WIDE + Math.min(WIDE - 1, col + 1)];
      const slope = (down - up) / 14;
      if (slope > 0.12 && patternOn(col, row, Math.min(1, slope))) hue = mixInk(hue, ink('#0a0f08'), 0.45);
      else if (slope < -0.12 && patternOn(col, row, Math.min(1, -slope))) hue = mixInk(hue, ink('#f4ecc8'), 0.3);
      const shore = [cell - 1, cell + 1, cell - WIDE, cell + WIDE].some((beside) => beside >= 0 && beside < heights.length && !land(beside));
      dot(sheet, col, row, shore ? ink('#141c10') : hue);
    }
  const brass = ink('#e3b657');
  for (const border of Object.values(BORDERS)) {
    const run = ringCells(border.run);
    let along = 0;
    for (let at = 0; at + 1 < run.length; at++) {
      const [fromX, fromY] = run[at];
      const [toX, toY] = run[at + 1];
      const steps = Math.max(1, Math.round(Math.hypot(toX - fromX, toY - fromY)));
      for (let step = 0; step < steps; step++, along++) {
        const x = Math.round(fromX + ((toX - fromX) * step) / steps);
        const y = Math.round(fromY + ((toY - fromY) * step) / steps);
        if (along % 5 < 3 && x >= 0 && y >= 0 && x < WIDE && y < TALL && land(y * WIDE + x)) dot(sheet, x, y, brass);
      }
    }
  }
  return sheet;
}
