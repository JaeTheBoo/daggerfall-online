// @ts-check
// The water of a labelled grid that its border reaches: the open sea, and the harbour water a hull reaches. The lore land
// has five million cells and a player waits for this in play, so it works on runs: a row's stretches of cells, not each.
/**
 * Runs of cells in row order. Run `r` lies on row rowOf[r], from column starts[r] up to, but not including, ends[r].
 * Row y's runs are firstOfRow[y] up to, but not including, firstOfRow[y + 1].
 * @typedef {{ starts: number[], ends: number[], rowOf: number[], firstOfRow: Int32Array }} CellRuns
 */

const HULL_CELLS = 2; // the narrowest water a hull passes, in cells

/**
 * The runs of a grid, gathered a row at a time.
 * @param {number} rows the grid's height
 * @param {(row: number) => number[]} runsOnRow a row's runs, left to right: each one's start and end, in turn
 * @returns {CellRuns}
 */
function gatheredRuns(rows, runsOnRow) {
  /** @type {CellRuns} */
  const runs = { starts: [], ends: [], rowOf: [], firstOfRow: new Int32Array(rows + 1) };
  for (let row = 0; row < rows; row++) {
    const onRow = runsOnRow(row);
    for (let at = 0; at < onRow.length; at += 2) {
      runs.starts.push(onRow[at]);
      runs.ends.push(onRow[at + 1]);
      runs.rowOf.push(row);
    }
    runs.firstOfRow[row + 1] = runs.starts.length;
  }
  return runs;
}

/**
 * The water on a row.
 * @param {Uint8Array} labels 0 on water
 * @param {number} columns the grid's width
 * @param {number} row
 * @returns {number[]} each run's start and end, in turn
 */
function waterOnRow(labels, columns, row) {
  const runs = [];
  const rowStart = row * columns;
  let wetFrom = 0;
  for (let column = 0; column < columns; column++) {
    if (!labels[rowStart + column]) continue;
    if (column > wetFrom) runs.push(wetFrom, column);
    wetFrom = column + 1;
  }
  if (columns > wetFrom) runs.push(wetFrom, columns);
  return runs;
}

/**
 * The columns that the all-water two-by-two blocks on `row` and the row below it cover. Off the grid is water.
 * @param {Uint8Array} labels 0 on water
 * @param {number} columns the grid's width
 * @param {number} rows the grid's height
 * @param {number} row the blocks' upper row, from -1 to the last
 * @returns {number[]} each run's start and end, in turn
 */
function blocksOnRow(labels, columns, rows, row) {
  const runs = [];
  const upper = row * columns;
  const lower = upper + columns;
  const hasUpper = row >= 0;
  const hasLower = row + 1 < rows;
  let wetFrom = -1; // the column left of the grid is water
  for (let column = 0; column < columns; column++) {
    const isWet = !(hasUpper && labels[upper + column]) && !(hasLower && labels[lower + column]);
    if (isWet) continue;
    if (column - wetFrom >= HULL_CELLS) runs.push(Math.max(0, wetFrom), column);
    wetFrom = column + 1;
  }
  const wetTo = columns + 1; // and so is the column right of it
  if (wetTo - wetFrom >= HULL_CELLS) runs.push(Math.max(0, wetFrom), columns);
  return runs;
}

/**
 * Two sorted lists of runs made one. Runs that overlap or touch become one run.
 * @param {number[]} first starts and ends, in turn
 * @param {number[]} second starts and ends, in turn
 * @returns {number[]} starts and ends, in turn
 */
function joinedRuns(first, second) {
  const joined = [];
  let inFirst = 0;
  let inSecond = 0;
  while (inFirst < first.length || inSecond < second.length) {
    const takesFirst = inSecond >= second.length || (inFirst < first.length && first[inFirst] <= second[inSecond]);
    const start = takesFirst ? first[inFirst] : second[inSecond];
    const end = takesFirst ? first[inFirst + 1] : second[inSecond + 1];
    if (takesFirst) inFirst += 2;
    else inSecond += 2;
    const last = joined.length - 1;
    if (last > 0 && start <= joined[last]) joined[last] = Math.max(joined[last], end);
    else joined.push(start, end);
  }
  return joined;
}

/**
 * The cells the grid's border reaches, from a run to one that shares a column on the row beside it, or touches a corner.
 * @param {CellRuns} runs
 * @param {number} columns the grid's width
 * @param {number} rows the grid's height
 * @param {boolean} atCorners whether a corner is enough
 * @returns {Uint8Array} 1 on a cell the border reaches
 */
function reachedCells({ starts, ends, rowOf, firstOfRow }, columns, rows, atCorners) {
  const past = atCorners ? 1 : 0; // how far past its own ends a run reaches, in columns
  const reached = new Uint8Array(starts.length);
  const mask = new Uint8Array(columns * rows);
  const waiting = [];
  const reach = (run) => {
    if (reached[run]) return;
    reached[run] = 1;
    waiting.push(run);
  };
  for (let run = 0; run < starts.length; run++) if (rowOf[run] === 0 || rowOf[run] === rows - 1 || starts[run] === 0 || ends[run] === columns) reach(run);
  while (waiting.length) {
    const from = /** @type {number} */ (waiting.pop());
    const row = rowOf[from];
    mask.fill(1, row * columns + starts[from], row * columns + ends[from]);
    for (const beside of [row - 1, row + 1]) {
      if (beside < 0 || beside >= rows) continue;
      for (let run = firstOfRow[beside]; run < firstOfRow[beside + 1] && starts[run] < ends[from] + past; run++) if (ends[run] + past > starts[from]) reach(run);
    }
  }
  return mask;
}

/**
 * Whether a cell or one of the eight round it is marked.
 * @param {Uint8Array} mask
 * @param {number} columns the grid's width
 * @param {number} rows the grid's height
 * @param {number} cell the cell's index
 */
function touchesMarked(mask, columns, rows, cell) {
  const column = cell % columns;
  const row = (cell - column) / columns;
  for (let y = Math.max(0, row - 1); y <= Math.min(rows - 1, row + 1); y++)
    for (let x = Math.max(0, column - 1); x <= Math.min(columns - 1, column + 1); x++) if (mask[y * columns + x]) return true;
  return false;
}

/**
 * The open sea: the water that water joins to the grid's border, eight ways round.
 * @param {Uint8Array} labels the grid, row by row: 0 on water, any other label on land
 * @param {number} columns the grid's width
 * @param {number} rows the grid's height
 * @returns {Uint8Array} 1 on the open sea, a cell each
 */
export function openSeaCells(labels, columns, rows) {
  const water = gatheredRuns(rows, (row) => waterOnRow(labels, columns, row));
  return reachedCells(water, columns, rows, true);
}

/**
 * The water a ship reaches from the grid's border, through channels two cells wide, and the water that touches it.
 * @param {Uint8Array} labels the grid, row by row: 0 on water, any other label on land
 * @param {number} columns the grid's width
 * @param {number} rows the grid's height
 * @returns {Uint8Array} 1 on harbour water, a cell each
 */
export function harbourWaterCells(labels, columns, rows) {
  let above = blocksOnRow(labels, columns, rows, -1);
  const roomy = gatheredRuns(rows, (row) => {
    const below = blocksOnRow(labels, columns, rows, row);
    const onRow = joinedRuns(above, below);
    above = below;
    return onRow;
  });
  const mask = reachedCells(roomy, columns, rows, false);
  // found first and marked after, so water that only touches is not itself reached from
  const touching = [];
  for (let cell = 0; cell < mask.length; cell++) if (!mask[cell] && !labels[cell] && touchesMarked(mask, columns, rows, cell)) touching.push(cell);
  for (const cell of touching) mask[cell] = 1;
  return mask;
}
