// @ts-check
// The land's law on a fine grid of labelled cells: a lore trace's `labels`, `cellsPerUnit` cells to a map square. It
// answers what tamrielLand.js's picture law answers, from signed distances: a field is the distance from a cell's centre
// to the nearest centre on the other side, less half a cell, held to one map square either way. A point reads the four
// cells round it, bilinear, so each cell centre keeps its own label and a line runs straight across a diagonal of cells.
// The fields are made a tile at a time, the first time a read needs one, so a thread pays only for the coasts it asks.

/** Cells a side of a tile of fields. */
export const FINE_TILE = 64;
/** A squared distance that stands for "none in reach". */
const FAR = 1e20;

/**
 * The squared distance from each point of a line to its nearest target: Felzenszwalb and Huttenlocher's envelope.
 * @param {Float64Array} costs the line's entries, 0 at a target and FAR elsewhere
 * @param {number} length the line's length
 * @param {Float64Array} out the squared distances
 * @param {Int32Array} roots the envelope's parabola roots, scratch
 * @param {Float64Array} bounds the envelope's bounds, scratch, one longer than the line
 */
function lineDistances(costs, length, out, roots, bounds) {
  let top = 0;
  roots[0] = 0;
  bounds[0] = -Infinity;
  bounds[1] = Infinity;
  for (let point = 1; point < length; point++) {
    const meet = (root) => (costs[point] + point * point - (costs[root] + root * root)) / (2 * point - 2 * root);
    let crossing = meet(roots[top]);
    while (crossing <= bounds[top]) {
      top--;
      crossing = meet(roots[top]);
    }
    top++;
    roots[top] = point;
    bounds[top] = crossing;
    bounds[top + 1] = Infinity;
  }
  top = 0;
  for (let point = 0; point < length; point++) {
    while (bounds[top + 1] < point) top++;
    const offset = point - roots[top];
    out[point] = offset * offset + costs[roots[top]];
  }
}

/**
 * Each cell's exact squared distance to the nearest target cell, in cells; FAR or more where the grid holds none.
 * @param {Uint8Array} targets 1 on a target
 * @param {number} width the grid's width
 * @param {number} height the grid's height
 * @returns {Float64Array} the squared distances
 */
export function squaredDistances(targets, width, height) {
  const squared = new Float64Array(width * height);
  const size = Math.max(width, height);
  const line = new Float64Array(size);
  const out = new Float64Array(size);
  const roots = new Int32Array(size);
  const bounds = new Float64Array(size + 1);
  for (let column = 0; column < width; column++) {
    for (let row = 0; row < height; row++) line[row] = targets[row * width + column] ? 0 : FAR;
    lineDistances(line, height, out, roots, bounds);
    for (let row = 0; row < height; row++) squared[row * width + column] = out[row];
  }
  for (let row = 0; row < height; row++) {
    for (let column = 0; column < width; column++) line[column] = squared[row * width + column];
    lineDistances(line, width, out, roots, bounds);
    for (let column = 0; column < width; column++) squared[row * width + column] = out[column];
  }
  return squared;
}

/**
 * Whether a label is one of the four round a picture point. The law's labelAt answers the sea or one of those four, so a
 * point this refuses is not the label's, known without a field made.
 * @param {{ w: number, h: number, cellsPerUnit: number, labels: Uint8Array }} trace
 * @param {number} px @param {number} py the picture point
 * @param {number} id the label, a province's
 */
export function isLabelBeside({ w, h, cellsPerUnit, labels }, px, py, id) {
  const width = w * cellsPerUnit;
  const height = h * cellsPerUnit;
  const left = Math.floor(px * cellsPerUnit - 0.5);
  const top = Math.floor(py * cellsPerUnit - 0.5);
  for (let row = Math.max(0, top); row <= top + 1 && row < height; row++)
    for (let column = Math.max(0, left); column <= left + 1 && column < width; column++)
      if (labels[row * width + column] === id) return true;
  return false;
}

/**
 * The law of a fine trace. Its asks match tamrielLand.js's picture law; `mixedAt` tells the map's lines which squares
 * of cell centres hold more than one label, and `scale` how many of those squares a map square spans.
 * @param {{ w: number, h: number, cellsPerUnit: number, labels: Uint8Array }} trace
 */
export function fineLandLaw(trace) {
  const scale = trace.cellsPerUnit;
  const labels = trace.labels;
  const width = trace.w * scale;
  const height = trace.h * scale;
  if (labels.length !== width * height) throw new Error(`fine land law: ${labels.length} labels, not ${width} x ${height}`);
  const hold = scale;
  const margin = hold + 1;
  const tilesAcross = Math.ceil(width / FINE_TILE);
  const tileCount = tilesAcross * Math.ceil(height / FINE_TILE);
  /** @type {Array<Float32Array|undefined>} the land's field, a tile */
  const coastTiles = new Array(tileCount);
  /** @type {Map<number, Array<Float32Array|undefined>>} each province's field, a tile */
  const provinceTiles = new Map();
  let tilesMade = 0;

  const labelAt = (column, row) => (column < 0 || row < 0 || column >= width || row >= height ? 0 : labels[row * width + column]);

  /**
   * One tile of a field: + on the cells `isIn` admits, - off them.
   * @param {number} tile the tile's index
   * @param {(label: number) => boolean} isIn whether a label is the field's side
   */
  const makeTile = (tile, isIn) => {
    tilesMade++;
    const left = (tile % tilesAcross) * FINE_TILE - margin;
    const top = Math.floor(tile / tilesAcross) * FINE_TILE - margin;
    const size = FINE_TILE + 2 * margin;
    const inside = new Uint8Array(size * size);
    const outside = new Uint8Array(size * size);
    let count = 0;
    for (let row = 0; row < size; row++)
      for (let column = 0; column < size; column++) {
        const on = isIn(labelAt(left + column, top + row));
        inside[row * size + column] = on ? 1 : 0;
        outside[row * size + column] = on ? 0 : 1;
        if (on) count++;
      }
    const field = new Float32Array(FINE_TILE * FINE_TILE);
    if (count === 0 || count === size * size) return field.fill(count ? hold : -hold);
    const toOutside = squaredDistances(outside, size, size);
    const toInside = squaredDistances(inside, size, size);
    for (let row = 0; row < FINE_TILE; row++)
      for (let column = 0; column < FINE_TILE; column++) {
        const at = (row + margin) * size + column + margin;
        const distance = Math.sqrt(inside[at] ? toOutside[at] : toInside[at]) - 0.5;
        field[row * FINE_TILE + column] = (inside[at] ? 1 : -1) * Math.min(hold, distance);
      }
    return field;
  };

  /**
   * A field's value at a cell: `province` 0 the land's, else that province's. Off the grid is sea, no province's.
   * @param {number} province 0 the land, else a province's id
   * @param {number} column the cell's column
   * @param {number} row the cell's row
   */
  const valueAt = (province, column, row) => {
    if (column < 0 || row < 0 || column >= width || row >= height) return -hold;
    const tile = Math.floor(row / FINE_TILE) * tilesAcross + Math.floor(column / FINE_TILE);
    let tiles = coastTiles;
    if (province) {
      tiles = provinceTiles.get(province) ?? [];
      if (!provinceTiles.has(province)) provinceTiles.set(province, tiles);
    }
    let field = tiles[tile];
    if (!field) tiles[tile] = field = makeTile(tile, province ? (label) => label === province : (label) => label !== 0);
    return field[(row % FINE_TILE) * FINE_TILE + (column % FINE_TILE)];
  };

  /** A field read at a picture point, bilinear between the four cell centres round it, in cells. */
  const fieldAt = (province, px, py) => {
    const x = px * scale - 0.5;
    const y = py * scale - 0.5;
    const column = Math.floor(x);
    const row = Math.floor(y);
    const across = x - column;
    const down = y - row;
    const upper = valueAt(province, column, row) * (1 - across) + valueAt(province, column + 1, row) * across;
    const lower = valueAt(province, column, row + 1) * (1 - across) + valueAt(province, column + 1, row + 1) * across;
    return upper * (1 - down) + lower * down;
  };

  /** The four labels round a picture point: its square of cell centres. */
  const cornersAt = (px, py) => {
    const column = Math.floor(px * scale - 0.5);
    const row = Math.floor(py * scale - 0.5);
    return [labelAt(column, row), labelAt(column + 1, row), labelAt(column, row + 1), labelAt(column + 1, row + 1)];
  };
  const onGrid = (px, py) => px >= 0 && py >= 0 && px < trace.w && py < trace.h;

  return {
    fine: true,
    scale,
    w: trace.w,
    h: trace.h,
    columns: width,
    rows: height,
    tilesMade: () => tilesMade,
    /** Whether the square of cell centres from (column, row) to (column + 1, row + 1) holds more than one label. */
    mixedAt: (column, row) => {
      const label = labelAt(column, row);
      return labelAt(column + 1, row) !== label || labelAt(column, row + 1) !== label || labelAt(column + 1, row + 1) !== label;
    },
    /** The label at a picture point: 0 the sea, else a province's id. */
    labelAt: (px, py) => {
      if (!onGrid(px, py)) return 0;
      const corners = cornersAt(px, py);
      if (corners.every((label) => label === corners[0])) return corners[0];
      if (!(fieldAt(0, px, py) > 0)) return 0;
      const provinces = new Set(corners.filter((label) => label !== 0));
      if (provinces.size === 1) return [...provinces][0];
      let best = 0;
      let bestValue = -Infinity;
      for (const id of provinces) {
        const value = fieldAt(id, px, py);
        if (value > bestValue || (value === bestValue && id < best)) {
          bestValue = value;
          best = id;
        }
      }
      return best;
    },
    /** Whether a picture point is on the land's side of the coast. */
    landSideAt: (px, py) => {
      if (!onGrid(px, py)) return false;
      const corners = cornersAt(px, py);
      if (corners.every((label) => label === corners[0])) return corners[0] !== 0;
      return fieldAt(0, px, py) > 0;
    },
    /** Whether province p's field stands over province q's at a picture point. */
    leadAt: (px, py, p, q) => {
      const ofP = fieldAt(p, px, py);
      const ofQ = fieldAt(q, px, py);
      return ofP > ofQ || (ofP === ofQ && p < q);
    },
    /** How far inside the coast a picture point stands, map squares, held to one either way. */
    coastDepthAt: (px, py) => (onGrid(px, py) ? fieldAt(0, px, py) / scale : -1),
  };
}
