// @ts-check
// The provinces of the lore land: border lines in map squares on loreLandData.js's grid, since the heightmap carries
// no borders. They follow Lady Nerevar's map of Tamriel's nations, fitted to these coasts and eased to meet the cities
// (tamrielGeography.js), and Oblivion's codex map where the Third Era differs.
// A province is the land a seed's flood reaches without crossing a line. An island takes the province nearest it by
// sea if at most ISLE_SEA_SQUARES squares of sea lie between; land on the way is free, so a chain of isles joins its
// province. Farther land belongs to no province, and the trace makes it sea (loreTrace.js).
import { LORE_ISLES } from './loreIsles.js';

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
    points: [
      [112, 90], [126, 95], [129, 97.35], [130.62, 97.4], [131.49, 91.85], [133.43, 85.66], [134.55, 83.22],
    ],
  },
  {
    between: ['HighRock', 'Skyrim'],
    points: [
      [134.8, 59.96], [133.36, 66.19], [130.68, 69.1], [128.44, 72.24], [127.59, 76.61], [130, 79.22],
      [134.55, 83.22],
    ],
  },
  {
    between: ['Skyrim', 'Hammerfell'],
    points: [
      [134.55, 83.22], [136.05, 84.43], [137.92, 84.67], [141.22, 83.47], [144.19, 82.9], [145.93, 84],
      [147.36, 87.02], [149.24, 90.12], [150.84, 94.01], [151.4, 96.54],
    ],
  },
  // down to the Brena, then along it to the sea south of Rihad
  {
    between: ['Hammerfell', 'Imperial'],
    points: [
      [151.4, 96.54], [150.78, 99.04], [149.28, 100.48], [147.58, 101.02], [146.23, 103.05], [143.65, 107.49],
      [142.18, 110.28], [141.22, 113.97], [139.64, 118.7], [137.75, 122.75], [135.9, 124.82], [134.32, 126.09],
      [133.5, 130.68], [132.28, 131.8], [130.51, 132.72], [126.63, 132.84], [125.19, 134.22], [124.78, 134.11],
      [121.68, 136.87], [121.15, 137.01], [121.26, 136.22], [120.69, 135.81], [120.3, 135.5],
    ],
  },
  {
    between: ['Skyrim', 'Imperial'],
    points: [
      [151.4, 96.54], [153.67, 99.32], [156.18, 102.35], [157.95, 102.48], [160.47, 102.9], [163.48, 102.3],
      [167.46, 100.17], [171.46, 98.17], [174.33, 98.37], [177.1, 98.28], [180.57, 97.45], [184.1, 97.4],
      [187.4, 97.9], [189.95, 98.6], [191.59, 98.93],
    ],
  },
  {
    between: ['Skyrim', 'Morrowind'],
    points: [
      [183.51, 75.22], [184.52, 77.26], [185.81, 80.24], [187.05, 82.81], [188.27, 85.22], [189.75, 87.59],
      [191.36, 90.13], [191.96, 92.83], [191.96, 95.27], [191.59, 98.93],
    ],
  },
  {
    between: ['Imperial', 'Morrowind'],
    points: [
      [191.59, 98.93], [195.06, 102.03], [197.46, 105.94], [197.26, 109.79], [196.69, 115.31], [196.5, 119.8],
      [198.73, 124.42], [201.04, 128.89], [202.31, 133.31], [203.45, 137.04],
    ],
  },
  // east, then south into the inlet between Thorn and Tear's peninsula
  {
    between: ['Morrowind', 'BlackMarsh'],
    points: [
      [203.45, 137.04], [209.67, 138.2], [215.27, 138.4], [217.9, 139.3], [221.9, 140.9], [225.5, 143],
      [229.2, 144.6], [232.9, 145.4], [235, 146.7], [236, 148.3], [236.3, 150.4], [235.9, 152.3],
    ],
  },
  {
    between: ['Imperial', 'BlackMarsh'],
    points: [
      [203.45, 137.04], [204.6, 141.45], [205.52, 145.37], [205.72, 147.56], [205.07, 148.96], [204.57, 151.74],
      [204.58, 154.4], [204.15, 157.55], [202.77, 159.54], [200.9, 161.28], [198.91, 163.38], [196.59, 164.59],
      [193.95, 166.69], [191.58, 168.87], [189, 171], [187.2, 173.4], [186.5, 176.5], [186.62, 178.72],
      [185.81, 181.64], [185.12, 184.28], [184.5, 184.8],
    ],
  },
  // up the Strid from its mouth to its source, then east to where Elsweyr begins
  {
    between: ['Imperial', 'Valenwood'],
    points: [
      [128.68, 152.41], [129.06, 152.42], [130.07, 152.31], [131.08, 152.32], [132.1, 152.1], [133.13, 152.12],
      [134.16, 151.89], [135.2, 151.67], [136.23, 151.57], [137.26, 151.21], [138.3, 150.75], [139.39, 150.05],
      [140.37, 149.55], [142.33, 148.06], [142.82, 144.99], [152.53, 146.73],
    ],
  },
  // east above Dune and Rimmen, then south two or three squares west of the Niben to the Topal Bay
  {
    between: ['Imperial', 'Elsweyr'],
    points: [
      [152.53, 146.73], [155.71, 147.32], [158.66, 148.39], [161.6, 149.58], [164.54, 151.02], [167.38, 152.58],
      [170.37, 154.14], [172.48, 155.96], [173.93, 157.96], [174.26, 161.06], [174.2, 164.37], [174.32, 169.8],
      [174.51, 173.97], [174.15, 177.9], [174, 180.64], [173.9, 183.47], [174.2, 184.8],
    ],
  },
  {
    between: ['Valenwood', 'Elsweyr'],
    points: [
      [152.53, 146.73], [150.21, 151], [148.65, 154.11], [146.23, 157.45], [142.72, 162.25], [140.28, 167.01],
      [139.27, 170.57], [140.15, 177.35], [142.31, 181.91], [144.87, 185.21], [147.13, 187.58], [148.23, 189.89],
      [148.61, 192.86], [148.8, 194.04], [148.82, 196.35], [148.6, 196.7],
    ],
  },
]);

/**
 * Where each province's flood starts, in map squares: a point well inside the province. An island whose province
 * the lore names, not its distance, has a seed of its own: Solstheim is Skyrim's in the Third Era, the Tenmar
 * coast, cut off from the rest of Elsweyr by sea, is Elsweyr's, and each isle loreIsles.js raises is its own province's.
 * An isle's seed floods only where its isle is raised: the rings' bake reads the land without them.
 * @type {ReadonlyArray<{ province: string, at: number[], isle?: boolean }>}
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
  ...LORE_ISLES.map((isle) => ({ province: isle.province, at: [...isle.at], isle: true })),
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
    if (seed.isle && !cells[index]) continue;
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
