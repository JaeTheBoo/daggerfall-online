// @ts-check
// Where a new number stands: the nearest free place to the one it wants, so that no two numbers ever cover each other.
//
// Every number rises at one speed, so two that do not touch when the later one starts never touch after. A place only
// has to be free at the moment a number starts.

/** @typedef {{ left: number, right: number, top: number, bottom: number }} Box */
/** @typedef {{ x: number, y: number }} Place the middle of a number's top edge */

/** The space kept between two numbers side by side, in pixels: wide enough that they never read as one. */
export const NUMBER_GAP = 12;
/** The space kept between a number and the one under it, in pixels. */
export const LINE_GAP = 4;
/** How far each row a search tries is from the last, in pixels: fine enough to slip between numbers already rising. */
const ROW_STEP = 8;
/** A place above or below counts as this much further than one beside: a crowd reads better in rows than in a column. */
const ROW_COST = 2;

/**
 * The middle nearest `wanted` that lies in none of `blocked`, each a stretch of middles already spoken for.
 * @param {number} wanted
 * @param {[number, number][]} blocked
 * @param {number} least @param {number} most the ends the middle may not pass
 * @returns {number | null} null when nothing between them is free
 */
export function nearestFreeMiddle(wanted, blocked, least, most) {
  if (least > most) return null;
  const start = Math.min(most, Math.max(least, wanted));
  let right = start,
    left = start;
  for (const [from, to] of [...blocked].sort((a, b) => a[0] - b[0])) if (from < right && right < to) right = to;
  for (const [from, to] of [...blocked].sort((a, b) => b[1] - a[1])) if (from < left && left < to) left = from;
  const reaches = [left, right].filter((middle) => middle >= least && middle <= most);
  if (!reaches.length) return null;
  return reaches.reduce((best, middle) => (Math.abs(middle - wanted) < Math.abs(best - wanted) ? middle : best));
}

/**
 * The free place nearest the `wanted` one for a number of this size: the wanted row first, then rows further off the way
 * it spreads. `bounds` is the part of the screen a number may start in, `taken` where those already up stand now.
 * @param {{ width: number, height: number, wanted: Place, spread: 'up' | 'down', bounds: Box, taken: Box[] }} ask
 * @returns {Place | null} null when there is no room at all
 */
export function findNumberPlace({ width, height, wanted, spread, bounds, taken }) {
  const half = width / 2;
  const step = spread === 'up' ? -ROW_STEP : ROW_STEP;
  /** @type {Place | null} */
  let best = null;
  let bestCost = Infinity;
  for (let row = 0; ; row++) {
    const y = wanted.y + row * step;
    const rowCost = Math.abs(row * step) * ROW_COST;
    // the wanted row is always tried: a number that has already risen past the bounds may keep its place
    if (rowCost >= bestCost || (row > 0 && (y < bounds.top || y + height > bounds.bottom))) break;
    /** @type {[number, number][]} */
    const blocked = taken
      .filter((box) => box.top < y + height + LINE_GAP && y < box.bottom + LINE_GAP)
      .map((box) => [box.left - half - NUMBER_GAP, box.right + half + NUMBER_GAP]);
    const x = nearestFreeMiddle(wanted.x, blocked, bounds.left + half, bounds.right - half);
    if (x === null) continue;
    const cost = Math.hypot(x - wanted.x, rowCost);
    if (cost < bestCost) {
      best = { x, y };
      bestCost = cost;
    }
  }
  return best;
}
