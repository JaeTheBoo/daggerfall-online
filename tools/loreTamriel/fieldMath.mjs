// @ts-check
// Grid maths for the bend (bendLoreLand.mjs) and its new ground (newGround.mjs): exact Euclidean distance, signed
// distance to a mask's edge, Gaussian blur, bilinear sampling and doubling a grid. A grid is a flat array, row by row.

/**
 * The squared distance transform of one row or column (Felzenszwalb and Huttenlocher's lower envelope of parabolas).
 * @param {Float64Array} costs each sample's cost: 0 on a feature, a huge number elsewhere
 * @param {number} length how many samples
 * @param {Float64Array} out each sample's least cost plus squared distance
 * @param {Int32Array} roots scratch: the parabolas' roots
 * @param {Float64Array} bounds scratch: where each parabola takes over
 */
function distanceLine(costs, length, out, roots, bounds) {
  const crossingOf = (/** @type {number} */ q, /** @type {number} */ root) =>
    (costs[q] + q * q - (costs[root] + root * root)) / (2 * q - 2 * root);
  let top = 0;
  roots[0] = 0;
  bounds[0] = -Infinity;
  bounds[1] = Infinity;
  for (let q = 1; q < length; q++) {
    let crossing = crossingOf(q, roots[top]);
    // the first bound is minus infinity, so this stops at the first parabola at the latest
    while (crossing <= bounds[top]) crossing = crossingOf(q, roots[--top]);
    top++;
    roots[top] = q;
    bounds[top] = crossing;
    bounds[top + 1] = Infinity;
  }
  let at = 0;
  for (let q = 0; q < length; q++) {
    while (bounds[at + 1] < q) at++;
    const root = roots[at];
    out[q] = (q - root) * (q - root) + costs[root];
  }
}

/**
 * Each cell's squared distance to the nearest cell of a mask, in cells.
 * @param {ArrayLike<number>} mask nonzero on the cells measured to
 * @param {number} width the grid's width
 * @param {number} height the grid's height
 * @returns {Float64Array} the squared distances; huge where the mask is empty
 */
export function squaredDistance(mask, width, height) {
  const FAR = 1e20;
  const grid = new Float64Array(width * height);
  const longest = Math.max(width, height);
  const costs = new Float64Array(longest);
  const out = new Float64Array(longest);
  const roots = new Int32Array(longest);
  const bounds = new Float64Array(longest + 1);
  for (let x = 0; x < width; x++) {
    for (let y = 0; y < height; y++) costs[y] = mask[y * width + x] ? 0 : FAR;
    distanceLine(costs, height, out, roots, bounds);
    for (let y = 0; y < height; y++) grid[y * width + x] = out[y];
  }
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) costs[x] = grid[y * width + x];
    distanceLine(costs, width, out, roots, bounds);
    for (let x = 0; x < width; x++) grid[y * width + x] = out[x];
  }
  return grid;
}

/**
 * Each cell's distance to the nearest cell of a mask, in cells.
 * @param {ArrayLike<number>} mask nonzero on the cells measured to
 * @param {number} width the grid's width
 * @param {number} height the grid's height
 * @returns {Float32Array} the distances
 */
export function distanceTo(mask, width, height) {
  return Float32Array.from(squaredDistance(mask, width, height), Math.sqrt);
}

/**
 * The signed distance to a mask's edge, in cells: positive on the mask, negative off it, held within plus or minus
 * `clamp`. A cell's centre is half a cell from the edge it sits on.
 * @param {Uint8Array} mask 1 on the mask
 * @param {number} width the grid's width
 * @param {number} height the grid's height
 * @param {number} clamp the most the distance counts, cells
 * @returns {Float32Array} the signed distance
 */
export function signedDistance(mask, width, height, clamp) {
  const toOff = distanceTo(
    mask.map((on) => (on ? 0 : 1)),
    width,
    height,
  );
  const toOn = distanceTo(mask, width, height);
  const out = new Float32Array(mask.length);
  for (let at = 0; at < mask.length; at++) {
    const signed = mask[at] ? toOff[at] - 0.5 : 0.5 - toOn[at];
    out[at] = Math.max(-clamp, Math.min(clamp, signed));
  }
  return out;
}

/**
 * A grid blurred by a Gaussian, one axis then the other; the grid's edge cells stand in for cells past it.
 * @param {ArrayLike<number>} grid the grid
 * @param {number} width its width
 * @param {number} height its height
 * @param {number} sigma the Gaussian's spread, cells; 0 or less gives the grid back as it is
 * @returns {Float32Array} the blurred grid
 */
export function gaussianBlur(grid, width, height, sigma) {
  if (sigma <= 0) return Float32Array.from(grid);
  const reach = Math.ceil(sigma * 3);
  const kernel = new Float32Array(2 * reach + 1);
  let total = 0;
  for (let offset = -reach; offset <= reach; offset++) {
    kernel[offset + reach] = Math.exp(-(offset * offset) / (2 * sigma * sigma));
    total += kernel[offset + reach];
  }
  for (let index = 0; index < kernel.length; index++) kernel[index] /= total;
  const across = new Float32Array(width * height);
  const out = new Float32Array(width * height);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      let sum = 0;
      for (let offset = -reach; offset <= reach; offset++) {
        const column = Math.min(width - 1, Math.max(0, x + offset));
        sum += grid[y * width + column] * kernel[offset + reach];
      }
      across[y * width + x] = sum;
    }
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      let sum = 0;
      for (let offset = -reach; offset <= reach; offset++) {
        const row = Math.min(height - 1, Math.max(0, y + offset));
        sum += across[row * width + x] * kernel[offset + reach];
      }
      out[y * width + x] = sum;
    }
  return out;
}

/**
 * A grid's value between its cells, bilinear, at (x, y) in cell indices; held inside the grid.
 * @param {ArrayLike<number>} grid the grid
 * @param {number} width its width
 * @param {number} height its height
 * @param {number} x the column, fractional
 * @param {number} y the row, fractional
 * @returns {number} the value
 */
export function bilinear(grid, width, height, x, y) {
  const cx = Math.max(0, Math.min(width - 1.001, x));
  const cy = Math.max(0, Math.min(height - 1.001, y));
  const x0 = Math.floor(cx);
  const y0 = Math.floor(cy);
  const fx = cx - x0;
  const fy = cy - y0;
  const at = y0 * width + x0;
  return (
    grid[at] * (1 - fx) * (1 - fy) +
    grid[at + 1] * fx * (1 - fy) +
    grid[at + width] * (1 - fx) * fy +
    grid[at + width + 1] * fx * fy
  );
}

/**
 * A grid at twice the resolution each way, bilinear between the old cells' centres.
 * @param {ArrayLike<number>} grid the grid
 * @param {number} width its width
 * @param {number} height its height
 * @returns {Float32Array} the grid, 2 * width by 2 * height
 */
export function doubled(grid, width, height) {
  const out = new Float32Array(4 * width * height);
  for (let y = 0; y < 2 * height; y++)
    for (let x = 0; x < 2 * width; x++)
      out[y * 2 * width + x] = bilinear(grid, width, height, (x + 0.5) / 2 - 0.5, (y + 0.5) / 2 - 0.5);
  return out;
}
