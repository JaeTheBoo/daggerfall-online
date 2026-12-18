// @ts-check
// The provinces of the lore land: border lines in map squares on loreLandData.js's grid, authored from UESP's copy of
// Oblivion's codex map (the borders of 3E 433, so Blackwood is Cyrodiil's), since the heightmap carries no borders.
// A province is the land a seed's flood reaches without crossing a line. An island takes the province nearest it by
// sea if at most ISLE_SEA_SQUARES squares of sea lie between; land on the way is free, so a chain of isles joins its
// province. Farther land belongs to no province, and the trace makes it sea (loreTrace.js).

/** The provinces' ids, as the trace numbers them (tamrielLand.js PROVINCE_OF_ID). */
export const PROVINCE_IDS = Object.freeze({
  HighRock: 1,
  Hammerfell: 2,
  Skyrim: 3,
  Morrowind: 4,
  Sumurset: 5,
  Valenwood: 6,
  Elsweyr: 7,
  BlackMarsh: 8,
  Imperial: 9,
});

/** The most sea (map squares, in all) between an island and a province's land for the island to be the province's. */
export const ISLE_SEA_SQUARES = 12;
/** A border line's half-width, in cells: wide enough that no flood leaks through between two of its cells. */
const LINE_HALF_WIDTH = 1.2;

/** The border lines, each a run of [u, v] map-square points between two provinces. */
export const BORDER_LINES = Object.freeze([
  // east along the Bay's channel, across the land the seam closes it with past the Bay's edge, then north-east: the
  // Wrothgarians run on a little past the Bay
  {
    between: ['HighRock', 'Hammerfell'],
    points: [[112, 90], [126, 95], [129, 97.35], [130.62, 97.4], [131.49, 91.85], [133.43, 85.66], [134.55, 83.22]],
  },
  { between: ['HighRock', 'Skyrim'], points: [[134.8, 59.96], [133.36, 66.19], [130.68, 69.1], [128.44, 72.24], [127.59, 76.61], [130, 79.22], [134.55, 83.22]] },
  { between: ['Skyrim', 'Hammerfell'], points: [[134.55, 83.22], [140.59, 86.99], [147.15, 89.62], [153.09, 96.08]] },
  { between: ['Hammerfell', 'Imperial'], points: [[153.09, 96.08], [146.96, 107.59], [135.06, 121.36], [123.83, 129.34], [120.84, 134.43], [116.28, 136.77]] },
  { between: ['Skyrim', 'Imperial'], points: [[153.09, 96.08], [173.59, 94.46], [183.24, 96.29], [191.47, 97.12]] },
  { between: ['Skyrim', 'Morrowind'], points: [[176.23, 65.64], [181.87, 75.91], [186.36, 86.49], [191.47, 97.12]] },
  { between: ['Imperial', 'Morrowind'], points: [[191.47, 97.12], [193.41, 109.06], [199.08, 126.26], [208.58, 146.16]] },
  { between: ['Morrowind', 'BlackMarsh'], points: [[208.58, 146.16], [221.35, 146.74], [235.15, 145.69], [241.15, 147.74], [248.69, 150.48]] },
  { between: ['Imperial', 'BlackMarsh'], points: [[208.58, 146.16], [196.22, 152.26], [194.03, 166.28], [191.54, 182.84], [190.04, 185.36], [189, 187.1]] },
  { between: ['Imperial', 'Valenwood'], points: [[111.62, 149.42], [119.81, 147.63], [127, 145.2], [130, 146.2], [139.45, 143.67], [156.59, 140.53]] },
  // east to the Niben below Lake Rumare, then down the river to the Topal Bay
  {
    between: ['Imperial', 'Elsweyr'],
    points: [
      [156.59, 140.53], [169, 139.5], [170.94, 140.01], [172.44, 144.4], [174.35, 148.27], [176.14, 151.08], [176.98, 155.78], [176.88, 160.51],
      [176.94, 163.73], [176.49, 166.65], [176.14, 169.4], [177.03, 171.52], [177.6, 173.96], [177.46, 177.6], [179.05, 177.98], [180.03, 178.97],
    ],
  },
  { between: ['Valenwood', 'Elsweyr'], points: [[156.59, 140.53], [151.76, 155.37], [159.23, 176.85], [163.32, 188.65], [164.16, 195.35], [164.75, 201.14], [164.86, 202.07]] },
]);

/**
 * Where each province's flood starts, in map squares: a city of the province, well inside it. An island whose province
 * the lore names, not its distance, has a seed of its own: Solstheim is Skyrim's in the Third Era, and the Tenmar
 * coast, cut off from the rest of Elsweyr by sea, is Elsweyr's.
 */
export const PROVINCE_SEEDS = Object.freeze([
  { province: 'HighRock', at: [95.31, 73.57] },
  { province: 'Hammerfell', at: [117.97, 112.02] },
  { province: 'Skyrim', at: [169.87, 82.7] },
  { province: 'Skyrim', at: [195.4, 64.36] },
  { province: 'Imperial', at: [154.5, 114.62] },
  { province: 'Imperial', at: [189.4, 112.37] },
  { province: 'Morrowind', at: [230.77, 125.34] },
  { province: 'Morrowind', at: [220.34, 90.8] },
  { province: 'BlackMarsh', at: [216.48, 168.97] },
  { province: 'Elsweyr', at: [169.9, 176.22] },
  { province: 'Elsweyr', at: [169.21, 193.93] },
  { province: 'Valenwood', at: [133.79, 164.27] },
  { province: 'Sumurset', at: [65.54, 186.98] },
  { province: 'Sumurset', at: [89.27, 174.56] },
]);

/**
 * Marks the border lines on a grid of cells.
 * @param {number} width the grid's width
 * @param {number} height the grid's height
 * @param {number} cellsPerUnit cells a map square
 * @returns {Uint8Array} 1 on a line
 */
export function borderMask(width, height, cellsPerUnit) {
  const mask = new Uint8Array(width * height);
  const reach = Math.ceil(LINE_HALF_WIDTH);
  for (const line of BORDER_LINES)
    for (let k = 1; k < line.points.length; k++) {
      const [u0, v0] = line.points[k - 1];
      const [u1, v1] = line.points[k];
      const length = Math.hypot(u1 - u0, v1 - v0) * cellsPerUnit;
      for (let step = 0; step <= Math.ceil(length * 2); step++) {
        const t = step / Math.max(1, Math.ceil(length * 2));
        const x = (u0 + (u1 - u0) * t) * cellsPerUnit;
        const y = (v0 + (v1 - v0) * t) * cellsPerUnit;
        for (let dy = -reach; dy <= reach; dy++)
          for (let dx = -reach; dx <= reach; dx++) {
            const column = Math.floor(x + dx);
            const row = Math.floor(y + dy);
            if (column < 0 || row < 0 || column >= width || row >= height) continue;
            if (Math.hypot(column + 0.5 - x, row + 0.5 - y) <= LINE_HALF_WIDTH) mask[row * width + column] = 1;
          }
      }
    }
  return mask;
}

/**
 * Spreads labels breadth first to unlabelled 4-neighbours that `open` admits, at most `limit` steps; in place.
 * @param {Uint8Array} labels the labels (0 none)
 * @param {number} width the grid's width
 * @param {(index: number) => boolean} open whether a cell may take a label
 * @param {number[]} frontier the cells to spread from
 * @param {number} limit the most steps
 */
function spread(labels, width, open, frontier, limit) {
  const offsets = [-1, 1, -width, width];
  let current = frontier;
  for (let step = 0; step < limit && current.length; step++) {
    const next = [];
    for (const index of current) {
      const column = index % width;
      for (const offset of offsets) {
        const neighbour = index + offset;
        if (neighbour < 0 || neighbour >= labels.length || Math.abs((neighbour % width) - column) > 1) continue;
        if (labels[neighbour] || !open(neighbour)) continue;
        labels[neighbour] = labels[index];
        next.push(neighbour);
      }
    }
    current = next;
  }
}

/**
 * Gives unlabelled land the label of the land nearest it by sea, counting only sea cells crossed, at most `limit`; in
 * place. A level is the sea crossed so far.
 * @param {Uint8Array} labels the labels (0 none)
 * @param {Uint8Array} cells the heights (0 at sea)
 * @param {number} width the grid's width
 * @param {number} limit the most sea cells crossed
 */
function claimIslands(labels, cells, width, limit) {
  const owner = Uint8Array.from(labels);
  const crossed = new Int32Array(labels.length).fill(-1);
  // sea steps alternate four and eight neighbours, so a crossing measures near its true length whichever way it runs
  const square = [-1, 1, -width, width];
  const diagonal = [...square, -width - 1, -width + 1, width - 1, width + 1];
  /** @type {(index: number, offsets: number[], visit: (next: number) => void) => void} */
  const eachNeighbour = (index, offsets, visit) => {
    const column = index % width;
    for (const offset of offsets) {
      const next = index + offset;
      if (next >= 0 && next < labels.length && Math.abs((next % width) - column) <= 1) visit(next);
    }
  };
  for (let index = 0; index < labels.length; index++) if (labels[index]) crossed[index] = 0;
  // the fronts start on the labelled land's edge alone: a cell inside it has nowhere new to go
  let level = [];
  for (let index = 0; index < labels.length; index++) {
    if (!labels[index]) continue;
    let edge = false;
    eachNeighbour(index, diagonal, (next) => {
      edge ||= crossed[next] === -1;
    });
    if (edge) level.push(index);
  }
  for (let sea = 0; sea <= limit && level.length; sea++) {
    const next = [];
    for (let k = 0; k < level.length; k++) {
      const index = level[k];
      eachNeighbour(index, sea % 2 ? diagonal : square, (step) => {
        if (crossed[step] !== -1) return;
        if (!cells[step]) {
          if (sea < limit) {
            crossed[step] = sea + 1;
            owner[step] = owner[index];
            next.push(step);
          }
          return;
        }
        // landfall: the whole island is this front's at once, so no island is split between two provinces
        const island = [step];
        crossed[step] = sea;
        owner[step] = owner[index];
        for (let j = 0; j < island.length; j++)
          eachNeighbour(island[j], square, (ground) => {
            if (!cells[ground] || crossed[ground] !== -1) return;
            crossed[ground] = sea;
            owner[ground] = owner[index];
            island.push(ground);
          });
        for (const ground of island) level.push(ground);
      });
    }
    level = next;
  }
  for (let index = 0; index < labels.length; index++) if (cells[index]) labels[index] = owner[index];
}

/**
 * Each land cell's province: seed floods within the lines, the lines' cells from their neighbours, then the islands.
 * @param {Uint8Array} cells the lore land's heights (0 at sea)
 * @param {number} width the grid's width
 * @param {number} height the grid's height
 * @param {number} cellsPerUnit cells a map square
 * @returns {Uint8Array} a province id a cell (PROVINCE_IDS), 0 at sea and on land of no province
 */
export function loreProvinces(cells, width, height, cellsPerUnit) {
  const lines = borderMask(width, height, cellsPerUnit);
  const labels = new Uint8Array(width * height);
  const seeds = [];
  for (const seed of PROVINCE_SEEDS) {
    const index = Math.floor(seed.at[1] * cellsPerUnit) * width + Math.floor(seed.at[0] * cellsPerUnit);
    if (!cells[index] || lines[index]) throw new Error(`lore borders: the seed of ${seed.province} at ${seed.at} is not open land`);
    labels[index] = PROVINCE_IDS[/** @type {keyof typeof PROVINCE_IDS} */ (seed.province)];
    seeds.push(index);
  }
  spread(labels, width, (index) => cells[index] > 0 && !lines[index], seeds, Infinity);
  const labelled = () => {
    const found = [];
    for (let index = 0; index < labels.length; index++) if (labels[index]) found.push(index);
    return found;
  };
  spread(labels, width, (index) => cells[index] > 0, labelled(), Math.ceil(LINE_HALF_WIDTH) + 1);
  claimIslands(labels, cells, width, ISLE_SEA_SQUARES * cellsPerUnit);
  return labels;
}
