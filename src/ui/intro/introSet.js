// @ts-check
// THE FILM'S SET: the game's own Imperial City streets, baked once by tools/introSet.mjs into
// src/assets/intro/imperialSet.bin, because laying out twenty kilometres of them takes the fabric seconds and the front
// door has none to spare. The bake keeps every block of the far view (its corners, its court, park or square, its mass),
// the buildings one by one where the camera flies low, the ground's tiles and the trees' tiles. test/ui/intro5_set.test.js
// bakes slices again from the game's laws and holds the file to them. Encode and decode live here together, so the two
// cannot drift. Pure: read by the intro's worker and by node.
import { IMPERIAL_STYLES } from '../../world/imperialFabric.js';

export const SET_MAGIC = 0x534f4644; // 'DFOS', little-endian
export const SET_VERSION = 1;
/** Metres a corner unit (int16: the city's buildings all stand within 8.19 km of its middle). */
export const SET_QUANT = 0.25;
export const HEADER_BYTES = 64;
/** The streets' wall and roof pictures (world/imperialFabric.js IMPERIAL_STYLES), by index. */
export const SET_WALLS = Object.freeze(['facadeOchre', 'facadeBrick', 'facadeWhite', 'facadeStone', 'facadeTimber']);
export const SET_ROOFS = Object.freeze(['terracotta', 'blueSlate', 'roof']);
/** The districts the streets stand in, by index: the styles' own, in their order. */
export const SET_DISTRICTS = Object.freeze(Object.keys(IMPERIAL_STYLES));
/** A block's flags. */
export const BLOCK_COURT = 1,
  BLOCK_PARK = 2,
  BLOCK_SQUARE = 4,
  BLOCK_GABLE = 8,
  BLOCK_NEAR = 16,
  BLOCK_GARDEN = 32;
/** A building's roof kinds: flat, a ridge along its first edge (q0 to q1), a ridge along its second (q1 to q2). */
export const ROOF_FLAT = 0,
  ROOF_RIDGE_S = 1,
  ROOF_RIDGE_T = 2;
/** The ground's codes. */
export const GROUND_WATER = 0,
  GROUND_SAND = 1,
  GROUND_GRASS = 2,
  GROUND_STONE = 3,
  GROUND_OPEN = 4,
  GROUND_STREET = 5;

/**
 * @typedef {{ corners: number[][], court: number[][] | null, flags: number, district: number, wall: number, roof: number,
 *   h: number, plots: Array<{ q: number[][], eave: number, rise: number, roof: number, wall: number, roofTex: number,
 *   tower: boolean }> }} SetBlock
 * @typedef {{ sliceStart: number[], blocks: SetBlock[], groundN: number, groundSpan: number, ground: Uint8Array,
 *   treeR: number, treeTile: number, trees: Uint8Array, arena: number[] }} SetSource
 */

/** One byte value a run, the run's length less one: the ground's rows are long runs of one tile. */
export function encodeRle(codes) {
  const out = [];
  for (let i = 0; i < codes.length; ) {
    let n = 1;
    while (n < 256 && i + n < codes.length && codes[i + n] === codes[i]) n++;
    out.push(codes[i], n - 1);
    i += n;
  }
  return Uint8Array.from(out);
}
/** @param {Uint8Array} bytes @param {number} length */
export function decodeRle(bytes, length) {
  const out = new Uint8Array(length);
  let filled = 0;
  for (let i = 0; i + 1 < bytes.length && filled < length; i += 2) {
    out.fill(bytes[i], filled, Math.min(length, filled + bytes[i + 1] + 1));
    filled += bytes[i + 1] + 1;
  }
  if (filled !== length) throw new Error(`the set's ground runs ${filled} tiles, not ${length}`);
  return out;
}

/** A metre value as corner units. */
const units = (metres) => {
  const k = Math.round(metres / SET_QUANT);
  if (k < -32768 || k > 32767) throw new Error(`a corner at ${metres} m is past the set's reach`);
  return k;
};
const pointUnits = (point) => [units(point[0]), units(point[1])];
const step = (to, from) => [to[0] - from[0], to[1] - from[1]];

/** A writer of little-endian columns; a planar column is int16s zigzagged and laid low bytes first, then high bytes. */
class Columns {
  constructor() {
    this.parts = [];
  }
  /** @param {any} Kind a typed array's constructor @param {ArrayLike<number>} values */
  put(Kind, values) {
    const typed = Kind.from(values);
    this.parts.push(new Uint8Array(typed.buffer, typed.byteOffset, typed.byteLength));
  }
  /** @param {number[]} values int16s */
  planar(values) {
    const n = values.length,
      out = new Uint8Array(n * 2);
    for (let i = 0; i < n; i++) {
      const zig = values[i] >= 0 ? values[i] * 2 : -values[i] * 2 - 1;
      out[i] = zig & 0xff;
      out[n + i] = zig >> 8;
    }
    this.parts.push(out);
  }
  bytes() {
    const out = new Uint8Array(this.parts.reduce((k, part) => k + part.length, 0));
    let at = 0;
    for (const part of this.parts) {
      out.set(part, at);
      at += part.length;
    }
    return out;
  }
}

/**
 * The set's bytes (uncompressed). A header, the slices' first blocks, then the blocks and the buildings column by column
 * - each corner a small step from the one before it (a block's from its last, a court's from its block's, a building's
 * round its quad and on from the building before), laid planar - then the ground's runs and the trees' mask. It packs
 * to a third of its places'.
 * @param {SetSource} source
 */
export function encodeSet(source) {
  const blocks = source.blocks,
    near = blocks.filter((block) => block.flags & BLOCK_NEAR);
  const buildings = near.flatMap((block) => block.plots);
  const cols = new Columns();
  cols.put(Uint32Array, source.sliceStart);
  cols.put(Uint8Array, blocks.map((block) => block.flags));
  cols.put(Uint8Array, blocks.map((block) => block.district));
  cols.put(Uint8Array, blocks.map((block) => block.wall));
  cols.put(Uint8Array, blocks.map((block) => block.roof));
  cols.put(Uint16Array, blocks.map((block) => Math.round(block.h * 10)));
  cols.put(Uint16Array, blocks.map((block) => (block.flags & BLOCK_NEAR ? block.plots.length : 0)));
  cols.planar(blocks.flatMap((block) => pointUnits(block.corners[0])));
  cols.planar(
    blocks.flatMap((block) => [1, 2, 3].flatMap((k) => step(pointUnits(block.corners[k]), pointUnits(block.corners[k - 1])))),
  );
  cols.planar(
    blocks.flatMap((block) =>
      [0, 1, 2, 3].flatMap((k) => (block.court ? step(pointUnits(block.court[k]), pointUnits(block.corners[k])) : [0, 0])),
    ),
  );
  const plotSteps = [];
  for (const block of near) {
    let prev = pointUnits(block.corners[0]);
    for (const plot of block.plots) {
      const quad = plot.q.map(pointUnits);
      plotSteps.push(...step(quad[0], prev), ...step(quad[1], quad[0]), ...step(quad[2], quad[1]), ...step(quad[3], quad[2]));
      prev = quad[0];
    }
  }
  cols.planar(plotSteps);
  cols.put(Uint16Array, buildings.map((plot) => Math.round(plot.eave * 10)));
  cols.put(Uint8Array, buildings.map((plot) => Math.min(255, Math.round(plot.rise * 10))));
  cols.put(Uint8Array, buildings.map((plot) => plot.roof | (plot.wall << 2) | (plot.roofTex << 5) | (plot.tower ? 128 : 0)));
  const rle = encodeRle(source.ground);
  cols.parts.push(rle, source.trees);
  const body = cols.bytes();
  const out = new Uint8Array(HEADER_BYTES + body.length),
    view = new DataView(out.buffer);
  view.setUint32(0, SET_MAGIC, true);
  view.setUint16(4, SET_VERSION, true);
  view.setUint16(6, source.sliceStart.length, true);
  view.setFloat32(8, SET_QUANT, true);
  view.setUint32(12, blocks.length, true);
  view.setUint32(16, buildings.length, true);
  view.setUint16(20, source.groundN, true);
  view.setFloat32(24, source.groundSpan, true);
  view.setFloat32(28, source.treeTile, true);
  view.setUint16(32, source.treeR, true);
  source.arena.forEach((metres, i) => view.setFloat32(36 + i * 4, metres, true));
  view.setUint32(48, rle.length, true);
  view.setUint32(52, source.trees.length, true);
  out.set(body, HEADER_BYTES);
  return out;
}

/**
 * The set, read: its blocks and buildings as flat arrays (corners in metres, x east and z south, four [x, z] each), the
 * slices' first blocks, the ground's codes and the trees' tile mask.
 * @param {Uint8Array} bytes the uncompressed set
 */
export function decodeSet(bytes) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  if (view.getUint32(0, true) !== SET_MAGIC) throw new Error('not a film set');
  if (view.getUint16(4, true) !== SET_VERSION) throw new Error(`a film set of version ${view.getUint16(4, true)}`);
  const slices = view.getUint16(6, true),
    quant = view.getFloat32(8, true),
    blockCount = view.getUint32(12, true),
    plotCount = view.getUint32(16, true),
    groundN = view.getUint16(20, true),
    groundSpan = view.getFloat32(24, true),
    treeTile = view.getFloat32(28, true),
    treeR = view.getUint16(32, true),
    arena = [view.getFloat32(36, true), view.getFloat32(40, true), view.getFloat32(44, true)],
    rleBytes = view.getUint32(48, true),
    treeBytes = view.getUint32(52, true);
  let at = HEADER_BYTES;
  /** The next column: `n` values of a typed array kind, copied out (the columns need not be aligned). */
  const take = (Kind, n) => {
    const len = n * Kind.BYTES_PER_ELEMENT,
      column = new Kind(bytes.slice(at, at + len).buffer);
    at += len;
    return column;
  };
  const planar = (n) => {
    const out = new Int32Array(n);
    for (let i = 0; i < n; i++) {
      const zig = bytes[at + i] | (bytes[at + n + i] << 8);
      out[i] = zig & 1 ? -((zig + 1) >> 1) : zig >> 1;
    }
    at += n * 2;
    return out;
  };
  const sliceStart = take(Uint32Array, slices);
  const flags = take(Uint8Array, blockCount),
    district = take(Uint8Array, blockCount),
    wall = take(Uint8Array, blockCount),
    roof = take(Uint8Array, blockCount),
    height10 = take(Uint16Array, blockCount),
    plots = take(Uint16Array, blockCount);
  const first = planar(blockCount * 2),
    chain = planar(blockCount * 6),
    courtSteps = planar(blockCount * 8),
    plotSteps = planar(plotCount * 8);
  const corners = new Float32Array(blockCount * 8),
    court = new Float32Array(blockCount * 8),
    height = new Float32Array(blockCount),
    plotStart = new Uint32Array(blockCount),
    plotCorners = new Float32Array(plotCount * 8);
  let next = 0;
  for (let i = 0; i < blockCount; i++) {
    const quad = new Int32Array(8);
    quad[0] = first[i * 2];
    quad[1] = first[i * 2 + 1];
    for (let j = 2; j < 8; j++) quad[j] = quad[j - 2] + chain[i * 6 + j - 2];
    for (let j = 0; j < 8; j++) {
      corners[i * 8 + j] = quad[j] * quant;
      if (flags[i] & BLOCK_COURT) court[i * 8 + j] = (quad[j] + courtSteps[i * 8 + j]) * quant;
    }
    height[i] = height10[i] / 10;
    plotStart[i] = next;
    let lastX = quad[0],
      lastZ = quad[1];
    for (let k = next; k < next + plots[i]; k++) {
      const base = k * 8;
      let x = lastX + plotSteps[base],
        z = lastZ + plotSteps[base + 1];
      lastX = x;
      lastZ = z;
      for (let j = 0; j < 4; j++) {
        if (j > 0) {
          x += plotSteps[base + j * 2];
          z += plotSteps[base + j * 2 + 1];
        }
        plotCorners[base + j * 2] = x * quant;
        plotCorners[base + j * 2 + 1] = z * quant;
      }
    }
    next += plots[i];
  }
  if (next !== plotCount) throw new Error(`the set's blocks hold ${next} buildings, not ${plotCount}`);
  const eave10 = take(Uint16Array, plotCount),
    rise10 = take(Uint8Array, plotCount),
    plotFlags = take(Uint8Array, plotCount);
  const buildings = {
    count: plotCount,
    corners: plotCorners,
    eave: new Float32Array(plotCount),
    rise: new Float32Array(plotCount),
    roof: new Uint8Array(plotCount),
    wall: new Uint8Array(plotCount),
    roofTex: new Uint8Array(plotCount),
    tower: new Uint8Array(plotCount),
  };
  for (let j = 0; j < plotCount; j++) {
    buildings.eave[j] = eave10[j] / 10;
    buildings.rise[j] = rise10[j] / 10;
    buildings.roof[j] = plotFlags[j] & 3;
    buildings.wall[j] = (plotFlags[j] >> 2) & 7;
    buildings.roofTex[j] = (plotFlags[j] >> 5) & 3;
    buildings.tower[j] = plotFlags[j] >> 7;
  }
  const ground = decodeRle(bytes.subarray(at, at + rleBytes), groundN * groundN);
  at += rleBytes;
  const trees = bytes.slice(at, at + treeBytes);
  if (trees.length * 8 < 4 * treeR * treeR) throw new Error('the set’s tree mask is short');
  const blocks = { count: blockCount, flags, district, wall, roof, h: height, plots, plotStart, corners, court };
  return { sliceStart, blocks, plots: buildings, groundN, groundSpan, ground, treeR, treeTile, trees, arena };
}

/** Whether the tree mask holds a tree on tile (i, j) - tile centres at ((i + 0.5) * treeTile, (j + 0.5) * treeTile), i
 *  and j in [-treeR, treeR). */
export function setTreeAt(set, i, j) {
  const n = 2 * set.treeR,
    k = (j + set.treeR) * n + (i + set.treeR);
  return (set.trees[k >> 3] >> (k & 7)) & 1;
}

/** The set's bytes as served: gzip (its two magic bytes first) or already plain - a host that unpacks it on the way
 *  hands over the set itself. @param {Uint8Array} bytes */
export async function unpackSet(bytes) {
  if (bytes[0] !== 0x1f || bytes[1] !== 0x8b) return decodeSet(bytes);
  const stream = new Blob([new Uint8Array(bytes)]).stream().pipeThrough(new DecompressionStream('gzip'));
  return decodeSet(new Uint8Array(await new Response(stream).arrayBuffer()));
}
