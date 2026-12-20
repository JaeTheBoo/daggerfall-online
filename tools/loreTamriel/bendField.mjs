// @ts-check
// The bend: a smooth displacement field that carries the heightmap's land onto ESO's coasts (esoCoast.mjs) past the
// Bay, and leaves the Bay's rectangle where it stands. A field d is in map squares: the moved land at p is the land's
// at p + d(p). bendLoreLand.mjs makes the fields, and bakeLoreLand.mjs bakes the land through them.
//
// A field is found coarse to fine by demons registration on two coasts' signed distances. Each pass nudges d against
// the difference between them, along the moved land's slope. The nudge is smoothed, and so is d, which keeps the
// interior whole and unfolded. Where the field is held it stays 0.
//
// There are two registrations. ESO draws the Bay's lands apart from Daggerfall's: Glenumbra lies some 14 squares
// farther west. So ESO's land is first moved onto the heightmap's near the Bay, where the heightmap is registered to
// the Bay itself (free to BAY_REACH.free squares out, held past BAY_REACH.held). That is the coast aimed at. Then the
// heightmap is bent onto it, held inside the Bay's rectangle and free RAMP_SQUARES out. Coasts alone would let the
// interior drift, so two landmarks ESO draws inside the land are pinned to its places: the Imperial City's isle and
// Red Mountain.
import { readFileSync, writeFileSync } from 'node:fs';
import { bilinear, doubled, gaussianBlur, signedDistance } from './fieldMath.mjs';

/**
 * The levels, coarse to fine: grid cells a map square, passes, and the field's smoothing (map squares). Smoothing under
 * 4 squares lets the field swirl the interior.
 */
export const BEND_LEVELS = Object.freeze([
  Object.freeze({ perUnit: 1, passes: 400, smoothing: 6 }),
  Object.freeze({ perUnit: 1, passes: 300, smoothing: 4.5 }),
  Object.freeze({ perUnit: 2, passes: 150, smoothing: 4 }),
  Object.freeze({ perUnit: 4, passes: 40, smoothing: 4 }),
]);
/** How far from its coast a signed distance counts, map squares: past it, deep land or deep sea. */
export const DISTANCE_CLAMP = 16;
/** A pass's nudge: its damping on a wide difference, its longest step (squares) and its smoothing (squares). */
export const NUDGE = Object.freeze({ damping: 0.25, longest: 0.5, smoothing: 2 });
/** Map squares past the Bay's rectangle over which the field goes from held to free. */
export const RAMP_SQUARES = 4;
/** Map squares past the Bay's rectangle over which the coast aimed at turns from the heightmap's into ESO's. */
export const COAST_BLEND_SQUARES = 8;
/** How far from the Bay's rectangle ESO's land moves onto the heightmap's, map squares: freely, and not at all. */
export const BAY_REACH = Object.freeze({ free: 24, held: 40 });
/** Places ESO's map draws inside the land, map squares: where ESO sets each, and where the heightmap has it. */
export const LANDMARKS = Object.freeze([
  Object.freeze({ name: "the Imperial City's isle", eso: Object.freeze([167.34, 128.63]), lore: Object.freeze([160.73, 136.72]) }),
  Object.freeze({ name: 'Red Mountain', eso: Object.freeze([220.3, 90.1]), lore: Object.freeze([221.0, 88.25]) }),
]);
/**
 * How the landmarks pull: the reach of each pull (squares), the share of a landmark's miss each pass takes back, and
 * the passes after the last level that settle them exactly. A short reach stretches the land at the landmark itself.
 */
export const LANDMARK_PULL = Object.freeze({ reach: 14, share: 0.5, settlePasses: 30 });

/** @typedef {{ u0: number, v0: number, u1: number, v1: number }} SquareBox - a box in map squares */
/** @typedef {{ perUnit: number, width: number, height: number, du: Float32Array, dv: Float32Array }} BendField */

/**
 * How free the field is at a point: 0 inside the box, rising to 1 at RAMP_SQUARES out.
 * @param {number} u map squares east
 * @param {number} v map squares south
 * @param {SquareBox} box the Bay's rectangle
 * @returns {number} 0..1
 */
export function freedomAt(u, v, box) {
  return Math.min(1, outsideBox(u, v, box) / RAMP_SQUARES);
}

/**
 * How far a point lies outside a box, map squares: 0 inside it.
 * @param {number} u map squares east
 * @param {number} v map squares south
 * @param {SquareBox} box the box
 * @returns {number} the distance
 */
export function outsideBox(u, v, box) {
  return Math.hypot(Math.max(0, box.u0 - u, u - box.u1), Math.max(0, box.v0 - v, v - box.v1));
}

/**
 * How much of ESO's coast the bend aims at, at a point: 0 inside the box, rising to 1 at COAST_BLEND_SQUARES out.
 * @param {number} u map squares east
 * @param {number} v map squares south
 * @param {SquareBox} box the Bay's rectangle
 * @returns {number} 0..1
 */
export function esoShareAt(u, v, box) {
  return Math.min(1, outsideBox(u, v, box) / COAST_BLEND_SQUARES);
}

/**
 * How free ESO's own move is at a point: 1 inside the box and to BAY_REACH.free squares out, 0 past BAY_REACH.held.
 * @param {number} u map squares east
 * @param {number} v map squares south
 * @param {SquareBox} box the Bay's rectangle
 * @returns {number} 0..1
 */
export function nearBayFreedom(u, v, box) {
  const t = Math.max(0, Math.min(1, (outsideBox(u, v, box) - BAY_REACH.free) / (BAY_REACH.held - BAY_REACH.free)));
  return 1 - t * t * (3 - 2 * t);
}

/**
 * The field's displacement at a point, bilinear between its cells.
 * @param {BendField} field the field
 * @param {number} u map squares east
 * @param {number} v map squares south
 * @returns {[number, number]} the displacement, map squares
 */
export function displacementAt(field, u, v) {
  const x = u * field.perUnit - 0.5;
  const y = v * field.perUnit - 0.5;
  return [
    bilinear(field.du, field.width, field.height, x, y),
    bilinear(field.dv, field.width, field.height, x, y),
  ];
}

/**
 * Where a point of the heightmap stands after the bend: the q with q + d(q) = p, found by damped fixed-point steps.
 * @param {BendField} field the field
 * @param {readonly number[]} point the heightmap's point, map squares
 * @returns {[number, number]} the bent point, map squares
 */
export function bentPoint(field, point) {
  const [pu, pv] = point;
  let qu = pu;
  let qv = pv;
  for (let step = 0; step < 200; step++) {
    const [du, dv] = displacementAt(field, qu, qv);
    qu += 0.5 * (pu - du - qu);
    qv += 0.5 * (pv - dv - qv);
  }
  return [qu, qv];
}

/**
 * Pulls the field towards each landmark: the landmark's miss, spread as a Gaussian bump about where ESO sets it.
 * @param {Float32Array} du the field's east displacements
 * @param {Float32Array} dv the field's south displacements
 * @param {number} width the field's width
 * @param {number} height the field's height
 * @param {number} perUnit the field's cells a map square
 * @param {readonly { eso: readonly number[], lore: readonly number[] }[]} landmarks the landmarks
 * @param {number} share the share of each miss taken back
 * @param {(u: number, v: number) => number} freedomOf how free the field is at a point, 0..1
 */
function pullLandmarks(du, dv, width, height, perUnit, landmarks, share, freedomOf) {
  const field = { perUnit, width, height, du, dv };
  const reach = LANDMARK_PULL.reach;
  for (const { eso, lore } of landmarks) {
    const [mu, mv] = displacementAt(field, eso[0], eso[1]);
    const missU = lore[0] - (eso[0] + mu);
    const missV = lore[1] - (eso[1] + mv);
    const span = Math.ceil(reach * 3 * perUnit);
    const cx = Math.floor(eso[0] * perUnit);
    const cy = Math.floor(eso[1] * perUnit);
    for (let y = Math.max(0, cy - span); y < Math.min(height, cy + span); y++)
      for (let x = Math.max(0, cx - span); x < Math.min(width, cx + span); x++) {
        const u = (x + 0.5) / perUnit;
        const v = (y + 0.5) / perUnit;
        const bump = share * Math.exp(-((u - eso[0]) ** 2 + (v - eso[1]) ** 2) / (2 * reach * reach)) * freedomOf(u, v);
        du[y * width + x] += missU * bump;
        dv[y * width + x] += missV * bump;
      }
  }
}

/**
 * A registration's field.
 * @param {object} inputs what the field is found from
 * @param {Uint8Array} inputs.land the land to move, a byte a cell (nonzero on land)
 * @param {number} inputs.cellsPerUnit the land's cells a map square
 * @param {number} inputs.squaresWide the frame's width, map squares
 * @param {number} inputs.squaresHigh the frame's height, map squares
 * @param {(u: number, v: number) => boolean} inputs.targetAt whether the coast to move onto has land at a point
 * @param {(u: number, v: number) => number} inputs.freedomOf how free the field is at a point, 0 (held) to 1
 * @param {(u: number, v: number) => number} [inputs.targetShare] how much of the target the coast aimed at is, 0..1;
 *   the rest is the moving land's own
 * @param {readonly { perUnit: number, passes: number, smoothing: number }[]} [inputs.levels] the levels
 * @param {readonly { eso: readonly number[], lore: readonly number[] }[]} [inputs.landmarks] the landmarks
 * @param {(line: string) => void} [inputs.log] progress lines
 * @returns {BendField} the field at the last level's resolution
 */
export function bendField({
  land,
  cellsPerUnit,
  squaresWide,
  squaresHigh,
  targetAt,
  freedomOf,
  targetShare = () => 1,
  levels = BEND_LEVELS,
  landmarks = LANDMARKS,
  log = () => {},
}) {
  const cellsWide = squaresWide * cellsPerUnit;
  /** @type {Float32Array | null} */
  let du = null;
  /** @type {Float32Array | null} */
  let dv = null;
  let lastPerUnit = 0;
  let width = 0;
  let height = 0;
  for (const level of levels) {
    const perUnit = level.perUnit;
    width = squaresWide * perUnit;
    height = squaresHigh * perUnit;
    const size = width * height;
    const span = cellsPerUnit / perUnit;
    const ownLand = new Uint8Array(size);
    const target = new Uint8Array(size);
    const freedom = new Float32Array(size);
    const share = new Float32Array(size);
    for (let y = 0; y < height; y++)
      for (let x = 0; x < width; x++) {
        let landCells = 0;
        for (let j = 0; j < span; j++)
          for (let i = 0; i < span; i++) if (land[(y * span + j) * cellsWide + x * span + i]) landCells++;
        const at = y * width + x;
        const u = (x + 0.5) / perUnit;
        const v = (y + 0.5) / perUnit;
        ownLand[at] = 2 * landCells > span * span ? 1 : 0;
        freedom[at] = freedomOf(u, v);
        share[at] = targetShare(u, v);
        target[at] = targetAt(u, v) ? 1 : 0;
      }
    const clamp = DISTANCE_CLAMP * perUnit;
    const moving = signedDistance(ownLand, width, height, clamp).map((value) => value / perUnit);
    const targetSigned = signedDistance(target, width, height, clamp);
    const fixed = moving.map((own, at) => (1 - share[at]) * own + (share[at] * targetSigned[at]) / perUnit);
    if (!du || !dv) {
      du = new Float32Array(size);
      dv = new Float32Array(size);
    } else if (perUnit !== lastPerUnit) {
      du = doubled(du, width / 2, height / 2);
      dv = doubled(dv, width / 2, height / 2);
    }
    lastPerUnit = perUnit;
    for (let pass = 0; pass < level.passes; pass++) {
      const warped = new Float32Array(size);
      for (let y = 0; y < height; y++)
        for (let x = 0; x < width; x++) {
          const at = y * width + x;
          warped[at] = bilinear(moving, width, height, x + du[at] * perUnit, y + dv[at] * perUnit);
        }
      let nudgeU = new Float32Array(size);
      let nudgeV = new Float32Array(size);
      let squaredMiss = 0;
      for (let y = 1; y < height - 1; y++)
        for (let x = 1; x < width - 1; x++) {
          const at = y * width + x;
          const slopeU = ((warped[at + 1] - warped[at - 1]) * perUnit) / 2;
          const slopeV = ((warped[at + width] - warped[at - width]) * perUnit) / 2;
          const miss = warped[at] - fixed[at];
          const scale = slopeU * slopeU + slopeV * slopeV + NUDGE.damping * NUDGE.damping * miss * miss;
          squaredMiss += miss * miss;
          if (scale <= 1e-6) continue;
          let stepU = (-miss * slopeU) / scale;
          let stepV = (-miss * slopeV) / scale;
          const length = Math.hypot(stepU, stepV);
          if (length > NUDGE.longest) {
            stepU *= NUDGE.longest / length;
            stepV *= NUDGE.longest / length;
          }
          nudgeU[at] = stepU;
          nudgeV[at] = stepV;
        }
      nudgeU = gaussianBlur(nudgeU, width, height, NUDGE.smoothing * perUnit);
      nudgeV = gaussianBlur(nudgeV, width, height, NUDGE.smoothing * perUnit);
      for (let at = 0; at < size; at++) {
        du[at] += nudgeU[at];
        dv[at] += nudgeV[at];
      }
      du = gaussianBlur(du, width, height, level.smoothing * perUnit);
      dv = gaussianBlur(dv, width, height, level.smoothing * perUnit);
      pullLandmarks(du, dv, width, height, perUnit, landmarks, LANDMARK_PULL.share, freedomOf);
      for (let at = 0; at < size; at++) {
        du[at] *= freedom[at];
        dv[at] *= freedom[at];
      }
      if (pass % 50 === 0 || pass === level.passes - 1)
        log(`level ${perUnit}/square pass ${pass}: coasts ${Math.sqrt(squaredMiss / size).toFixed(3)} squares apart`);
    }
  }
  if (!du || !dv) throw new Error('the bend needs a level');
  for (let pass = 0; pass < LANDMARK_PULL.settlePasses; pass++)
    pullLandmarks(du, dv, width, height, lastPerUnit, landmarks, 1, freedomOf);
  return { perUnit: lastPerUnit, width, height, du, dv };
}

/**
 * Writes a field: its width, height and cells a map square as three little-endian u32, then the east displacements
 * and the south ones as float32.
 * @param {string} path the file
 * @param {BendField} field the field
 */
export function writeField(path, field) {
  const size = field.width * field.height;
  const bytes = Buffer.alloc(12 + size * 8);
  bytes.writeUInt32LE(field.width, 0);
  bytes.writeUInt32LE(field.height, 4);
  bytes.writeUInt32LE(field.perUnit, 8);
  Buffer.from(field.du.buffer, field.du.byteOffset, size * 4).copy(bytes, 12);
  Buffer.from(field.dv.buffer, field.dv.byteOffset, size * 4).copy(bytes, 12 + size * 4);
  writeFileSync(path, bytes);
}

/**
 * Reads a field writeField wrote.
 * @param {string} path the file
 * @returns {BendField} the field
 */
export function readField(path) {
  const bytes = readFileSync(path);
  const width = bytes.readUInt32LE(0);
  const height = bytes.readUInt32LE(4);
  const perUnit = bytes.readUInt32LE(8);
  const size = width * height;
  const floats = new Float32Array(bytes.buffer.slice(bytes.byteOffset + 12, bytes.byteOffset + 12 + size * 8));
  return { perUnit, width, height, du: floats.slice(0, size), dv: floats.slice(size) };
}

/**
 * The field's least Jacobian determinant: under 0 it folds the land over itself, near 0 it crushes it.
 * @param {BendField} field the field
 * @returns {number} the least determinant
 */
export function leastJacobian(field) {
  const { width, height, perUnit, du, dv } = field;
  let least = Infinity;
  for (let y = 1; y < height - 1; y++)
    for (let x = 1; x < width - 1; x++) {
      const at = y * width + x;
      const uu = 1 + ((du[at + 1] - du[at - 1]) * perUnit) / 2;
      const uv = ((du[at + width] - du[at - width]) * perUnit) / 2;
      const vu = ((dv[at + 1] - dv[at - 1]) * perUnit) / 2;
      const vv = 1 + ((dv[at + width] - dv[at - width]) * perUnit) / 2;
      least = Math.min(least, uu * vv - uv * vu);
    }
  return least;
}
