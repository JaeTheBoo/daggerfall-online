// @ts-check
// Heights for the land the bend adds: cells ESO's coast calls land where the bent heightmap has sea (bakeLoreLand.mjs).
// A new cell's height is the sum of three parts:
//   the trend: the heightmap's median height at the same distance from the sea, so new land rises inland as land does;
//   the offset: the heightmap's own offset from that trend at the new land's edge, relaxed across it, nothing at sea;
//   the grain: the heightmap's height less its local mean, copied from land a fixed offset away. Each piece of new land
//   takes up to DONORS offsets, each where the land it reads is well inland and of like height.
import { distanceTo, gaussianBlur } from './fieldMath.mjs';

/** The grain's scale, cells: the local mean it is measured from is a Gaussian this wide. */
export const GRAIN_SIGMA = 6;
/** The donor offsets tried, cells: a grid this fine, out to this reach, none nearer than the least. */
export const DONOR_GRID = Object.freeze({ step: 12, reach: 360, least: 32 });
/** The most offsets a piece of new land takes its grain from. */
export const DONORS = 3;
/** A donor cell counts in full this many cells inland of sea or new land, and not at all under `from`. */
export const DONOR_INLAND = Object.freeze({ from: 4, full: 12 });
/** Passes and over-relaxation of the offset's relaxation. */
export const OFFSET_RELAX = Object.freeze({ passes: 2500, over: 1.95 });
/** The grain fades in over this many cells from the heightmap's own land, which has its own. */
export const GRAIN_FADE = 4;
/** Pieces of new land under this many cells try every other donor offset only. */
const SMALL_PIECE = 200;
/** The trend's longest distance from the sea, cells: past it the trend holds. */
const TREND_REACH = 400;

/**
 * 0 below a, 1 above b, smooth between.
 * @param {number} a the low edge
 * @param {number} b the high edge
 * @param {number} x the value
 * @returns {number} 0..1
 */
function smoothstep(a, b, x) {
  const t = Math.max(0, Math.min(1, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
}

/**
 * The heightmap's median height by distance from the sea, smoothed over 7 cells.
 * @param {Uint8Array} cells heights, 0 at sea
 * @param {Uint8Array} isNew 1 on new land
 * @param {Float32Array} seaDistance each cell's distance from the sea, cells
 * @returns {Float32Array} the trend, a value a cell of distance
 */
function heightTrend(cells, isNew, seaDistance) {
  /** @type {number[][]} */
  const byDistance = Array.from({ length: TREND_REACH + 1 }, () => []);
  for (let at = 0; at < cells.length; at++) {
    if (!cells[at] || isNew[at]) continue;
    const bucket = byDistance[Math.min(TREND_REACH, Math.round(seaDistance[at]))];
    if (bucket.length < 20000) bucket.push(cells[at]);
  }
  const medians = byDistance.map((heights) => (heights.length ? heights.sort((a, b) => a - b)[heights.length >> 1] : NaN));
  for (let distance = 1; distance <= TREND_REACH; distance++)
    if (Number.isNaN(medians[distance])) medians[distance] = medians[distance - 1];
  const trend = new Float32Array(TREND_REACH + 1);
  for (let distance = 0; distance <= TREND_REACH; distance++) {
    let sum = 0;
    let count = 0;
    for (let near = Math.max(1, distance - 3); near <= Math.min(TREND_REACH, distance + 3); near++) {
      sum += medians[near];
      count++;
    }
    trend[distance] = sum / count;
  }
  return trend;
}

/**
 * Gives the new land its heights, in place.
 * @param {Uint8Array} cells heights, 0 at sea; new cells' values are ignored and replaced
 * @param {Uint8Array} isNew 1 on new land
 * @param {number} width the grid's width
 * @param {number} height the grid's height
 * @param {number} ceiling the highest height a cell may take
 * @returns {{ newCells: number, pieces: number }} how much new land there was
 */
export function growNewGround(cells, isNew, width, height, ceiling) {
  const size = width * height;
  const isOwn = (/** @type {number} */ at) => cells[at] > 0 && !isNew[at];
  const seaDistance = distanceTo(
    Uint8Array.from(cells, (value, at) => (value || isNew[at] ? 0 : 1)),
    width,
    height,
  );
  const edgeDistance = distanceTo(
    Uint8Array.from(cells, (value, at) => (isOwn(at) ? 0 : 1)),
    width,
    height,
  );
  const ownDistance = distanceTo(
    Uint8Array.from(cells, (_, at) => (isOwn(at) ? 1 : 0)),
    width,
    height,
  );
  const trend = heightTrend(cells, isNew, seaDistance);
  const trendAt = (/** @type {number} */ at) => {
    const distance = Math.min(TREND_REACH, seaDistance[at]);
    const below = Math.floor(distance);
    const share = distance - below;
    return trend[below] * (1 - share) + trend[Math.min(TREND_REACH, below + 1)] * share;
  };

  const newCells = [];
  for (let at = 0; at < size; at++) if (isNew[at]) newCells.push(at);
  const offset = new Float32Array(size);
  for (let at = 0; at < size; at++) if (isOwn(at)) offset[at] = cells[at] - trendAt(at);
  for (let pass = 0; pass < OFFSET_RELAX.passes; pass++)
    for (const at of newCells) {
      const x = at % width;
      let sum = 0;
      for (const near of [x > 0 ? at - 1 : at, x < width - 1 ? at + 1 : at, at >= width ? at - width : at, at < size - width ? at + width : at])
        sum += cells[near] || isNew[near] ? offset[near] : 0;
      offset[at] += OFFSET_RELAX.over * (sum / 4 - offset[at]);
    }
  const base = new Float32Array(size);
  for (const at of newCells) base[at] = Math.max(1, trendAt(at) + offset[at]);

  // the heightmap's grain and local mean, and how far inland each of its cells lies
  const own = new Float32Array(size);
  const ownShare = new Float32Array(size);
  for (let at = 0; at < size; at++)
    if (isOwn(at)) {
      own[at] = cells[at];
      ownShare[at] = 1;
    }
  const blurred = gaussianBlur(own, width, height, GRAIN_SIGMA);
  const blurredShare = gaussianBlur(ownShare, width, height, GRAIN_SIGMA);
  const mean = new Float32Array(size);
  const grain = new Float32Array(size);
  const inland = new Float32Array(size);
  for (let at = 0; at < size; at++)
    if (isOwn(at)) {
      mean[at] = blurred[at] / Math.max(1e-3, blurredShare[at]);
      grain[at] = cells[at] - mean[at];
      inland[at] = smoothstep(DONOR_INLAND.from, DONOR_INLAND.full, edgeDistance[at]);
    }

  // the new land's pieces, 8-connected, and each piece's donor offsets
  const pieceOf = new Int32Array(size).fill(-1);
  /** @type {number[][]} */
  const pieces = [];
  for (const start of newCells) {
    if (pieceOf[start] >= 0) continue;
    const id = pieces.length;
    const members = [start];
    pieceOf[start] = id;
    for (let index = 0; index < members.length; index++) {
      const at = members[index];
      const x = at % width;
      const y = (at - x) / width;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const nx = x + dx;
          const ny = y + dy;
          if (nx < 0 || ny < 0 || nx >= width || ny >= height) continue;
          const near = ny * width + nx;
          if (isNew[near] && pieceOf[near] < 0) {
            pieceOf[near] = id;
            members.push(near);
          }
        }
    }
    pieces.push(members);
  }
  /** @type {[number, number][]} */
  const offsets = [];
  const { step, reach, least } = DONOR_GRID;
  for (let dy = -reach; dy <= reach; dy += step)
    for (let dx = -reach; dx <= reach; dx += step) if (Math.hypot(dx, dy) >= least) offsets.push([dx, dy]);
  const coarseOffsets = offsets.filter(([dx, dy]) => dx % (2 * step) === 0 && dy % (2 * step) === 0);
  const donorOf = (/** @type {number} */ at, /** @type {number} */ dx, /** @type {number} */ dy) => {
    const x = (at % width) + dx;
    const y = Math.floor(at / width) + dy;
    return x < 0 || y < 0 || x >= width || y >= height ? -1 : y * width + x;
  };
  const donorsOfPiece = pieces.map((members) => {
    const small = members.length < SMALL_PIECE;
    const stride = Math.max(1, Math.floor(members.length / (small ? 40 : 300)));
    const sample = members.filter((_, index) => index % stride === 0);
    const need = sample.map(() => 1);
    /** @type {[number, number][]} */
    const chosen = [];
    for (let round = 0; round < DONORS; round++) {
      /** @type {[number, number] | null} */
      let best = null;
      let bestScore = 0;
      for (const [dx, dy] of small ? coarseOffsets : offsets) {
        let score = 0;
        for (let index = 0; index < sample.length; index++) {
          const donor = donorOf(sample[index], dx, dy);
          if (donor < 0 || !inland[donor]) continue;
          const wanted = base[sample[index]];
          const unlike = (wanted - mean[donor]) / (6 + 0.4 * wanted);
          score += need[index] * inland[donor] * Math.exp(-unlike * unlike);
        }
        if (score > bestScore) {
          bestScore = score;
          best = [dx, dy];
        }
      }
      if (!best) break;
      chosen.push(best);
      for (let index = 0; index < sample.length; index++) {
        const donor = donorOf(sample[index], best[0], best[1]);
        if (donor >= 0) need[index] *= 1 - inland[donor];
      }
    }
    return chosen;
  });

  pieces.forEach((members, id) => {
    for (const at of members) {
      let left = 1;
      let detail = 0;
      for (const [dx, dy] of donorsOfPiece[id]) {
        const donor = donorOf(at, dx, dy);
        if (donor < 0 || !inland[donor]) continue;
        const scale = Math.max(0.35, Math.min(1.3, (base[at] + 3) / (mean[donor] + 3)));
        detail += left * inland[donor] * grain[donor] * scale;
        left *= 1 - inland[donor];
      }
      const fade = smoothstep(0, GRAIN_FADE, ownDistance[at]);
      cells[at] = Math.max(1, Math.min(ceiling, Math.round(base[at] + detail * fade)));
    }
  });
  return { newCells: newCells.length, pieces: pieces.length };
}
