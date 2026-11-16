// @ts-check
// THE BUILDING FORGE'S ROOFS: a building's roofs built from its roof plan (buildingTable.js `roofPlan`): each piece is
// its outline in plan and the planes of its slopes, its top the lowest of them, so a gable, a hip, a swept verge or a
// hooded end stands as measured. Each slope is laid with its picture running down the fall line, a slab's thickness
// under it in the soffit's picture and a fascia round its edge; the walls under a piece rise to meet it.
import { PROP_TEXELS_M } from '../props/propParts.js';

/** A roof's thickness over the street (m): its soffit this far under its top. */
export const ROOF_THICK_M = 0.25;
/** A piece whose lowest edge stands under this over the floor (m) is a ramp or a bevel: laid with no soffit. */
const RAMP_M = 2;
/** A wall rises to a piece over it that stands no more than this under the wall's own top (m). */
const ROOF_REACH_M = 1.2;

/** @typedef {{ a: number, b: number, c: number }} Plane */
/** @typedef {{ outline: number[][], planes: Plane[], look: number[], thick: number, eaves: number }} RoofPiece */

const heightOf = (/** @type {Plane} */ plane, /** @type {number} */ x, /** @type {number} */ z) =>
  plane.c - plane.a * x - plane.b * z;

/** A convex polygon in plan kept where `value` (a linear function of x, z) is no more than zero. */
function clip(points, value) {
  const out = [];
  for (let k = 0; k < points.length; k++) {
    const here = points[k],
      next = points[(k + 1) % points.length];
    const at = value(here),
      then = value(next);
    if (at <= 1e-7) out.push(here);
    if (at <= 1e-7 !== then <= 1e-7) {
      const share = at / (at - then);
      out.push([here[0] + (next[0] - here[0]) * share, here[1] + (next[1] - here[1]) * share]);
    }
  }
  return tidy(out);
}

/** A polygon with no point on another's heels or on a straight run between its neighbours. */
function tidy(points) {
  let list = points.filter((point, k) => {
    const next = points[(k + 1) % points.length];
    return Math.hypot(point[0] - next[0], point[1] - next[1]) > 1e-4;
  });
  for (let changed = true; changed && list.length > 2;) {
    changed = false;
    for (let k = 0; k < list.length; k++) {
      const [before, point, after] = [list[(k + list.length - 1) % list.length], list[k], list[(k + 1) % list.length]];
      const turn = (point[0] - before[0]) * (after[1] - before[1]) - (point[1] - before[1]) * (after[0] - before[0]);
      if (Math.abs(turn) < 1e-6) {
        list = list.filter((_, at) => at !== k);
        changed = true;
        break;
      }
    }
  }
  return list.length > 2 ? list : [];
}

/** The building's roof pieces from its measure, each with its pictures, its thickness and its lowest edge. Pure. */
export function roofPiecesOf(measure) {
  return (measure.roofPlan ?? []).map((/** @type {any} */ piece) => {
    const outline = [];
    for (let k = 0; k < piece.outline.length; k += 2) outline.push([piece.outline[k], piece.outline[k + 1]]);
    // Its planes, and the box's top over them: a peak the planes carry past the box is cut level there.
    const planes = [...piece.planes, [0, 0, measure.max[1]]].map(([alongX, alongZ, rise]) => ({
      a: alongX,
      b: alongZ,
      c: rise,
    }));
    const eaves = Math.min(...outline.map(([x, z]) => Math.min(...planes.map((plane) => heightOf(plane, x, z)))));
    return {
      outline,
      planes,
      look: measure.roofs[piece.look],
      thick: eaves - measure.min[1] < RAMP_M ? 0 : ROOF_THICK_M,
      eaves,
    };
  });
}

/** Whether a point in plan lies within a piece's outline, or on its edge. */
function within(/** @type {RoofPiece} */ piece, x, z) {
  const points = piece.outline;
  for (let k = 0; k < points.length; k++) {
    const [x0, z0] = points[k],
      [x1, z1] = points[(k + 1) % points.length];
    const length = Math.hypot(x1 - x0, z1 - z0) || 1;
    if (((x1 - x0) * (z - z0) - (z1 - z0) * (x - x0)) / length < -1e-3) return false;
  }
  return true;
}

/** A piece's top at a point in plan: the lowest of its planes. */
export const topOf = (/** @type {RoofPiece} */ piece, x, z) =>
  Math.min(...piece.planes.map((plane) => heightOf(plane, x, z)));

/** The roof a wall whose own top is `top` rises to at a point in plan: the highest piece over it standing no more than
 *  ROOF_REACH_M under that top and no higher than `ceiling`, its soffit's height there; null where none is. */
export function roofOver(/** @type {RoofPiece[]} */ pieces, x, z, top, ceiling = Infinity) {
  let best = null;
  for (const piece of pieces) {
    if (!within(piece, x, z)) continue;
    const y = topOf(piece, x, z);
    if (y < top - ROOF_REACH_M || y > ceiling) continue;
    if (best === null || y - piece.thick > best) best = y - piece.thick;
  }
  return best;
}

/** The stretch of a level line (`at(t)` its point in plan) a piece's outline holds, as [t0, t1], or null. */
function heldAlong(/** @type {RoofPiece} */ piece, at) {
  const [x0, z0] = at(0),
    [x1, z1] = at(1);
  let [low, high] = [-Infinity, Infinity];
  const points = piece.outline;
  for (let k = 0; k < points.length; k++) {
    const [fromX, fromZ] = points[k],
      [toX, toZ] = points[(k + 1) % points.length];
    // Inside an edge where (to - from) x (point - from) is no less than zero: linear along the line.
    const start = (toX - fromX) * (z0 - fromZ) - (toZ - fromZ) * (x0 - fromX);
    const rate = (toX - fromX) * (z1 - z0) - (toZ - fromZ) * (x1 - x0);
    if (Math.abs(rate) < 1e-12) {
      if (start < -1e-9) return null;
      continue;
    }
    const cross = -start / rate;
    if (rate > 0) low = Math.max(low, cross);
    else high = Math.min(high, cross);
  }
  return low < high ? [low, high] : null;
}

/** Where along a level line (`at(t)` its point in plan, t from `from` to `to`) the roofs over it may bend: its ends,
 *  where it passes into or out of a piece, and where two planes over it meet. */
export function bendsAlong(/** @type {RoofPiece[]} */ pieces, at, from, to) {
  const [x0, z0] = at(0),
    [x1, z1] = at(1);
  const out = [from, to];
  const held = [];
  for (const piece of pieces) {
    const span = heldAlong(piece, at);
    if (!span || span[1] < from || span[0] > to) continue;
    out.push(...span);
    for (const plane of piece.planes) held.push({ plane, span });
  }
  for (let i = 0; i < held.length; i++)
    for (let j = i + 1; j < held.length; j++) {
      const [first, second] = [held[i].plane, held[j].plane];
      const start = heightOf(first, x0, z0) - heightOf(second, x0, z0);
      const rate = heightOf(first, x1, z1) - heightOf(second, x1, z1) - start;
      if (Math.abs(rate) < 1e-9) continue;
      const meet = -start / rate;
      if (meet >= Math.max(held[i].span[0], held[j].span[0]) && meet <= Math.min(held[i].span[1], held[j].span[1]))
        out.push(meet);
    }
  return [
    ...new Set(out.filter((along) => along >= from && along <= to).map((along) => Math.round(along * 1e4) / 1e4)),
  ].sort((a, b) => a - b);
}

/** A convex polygon (points in 3D, round its edge) laid as quads fanned from its first corner, a last triangle laid
 *  as a quad with a corner at its edge's middle. */
function polygon(add, look, points, normal, uvOf) {
  for (let k = 1; k + 1 < points.length;) {
    const corners =
      k + 2 < points.length
        ? [points[0], points[k], points[k + 1], points[k + 2]]
        : [points[0], points[k], points[k].map((value, axis) => (value + points[k + 1][axis]) / 2), points[k + 1]];
    add.quadUv(look, corners, normal, corners.map(uvOf));
    k += k + 2 < points.length ? 2 : 1;
  }
}

/** A slope's picture along the ridge across it and up its fall line, v rising toward the ridge as up a wall, at
 *  PROP_TEXELS_M a metre; a level top's along x and z. Seen from above u runs as Daggerfall lays it (the normal
 *  crossed with up); a soffit, seen from below, has it run back. */
function slopeUv(/** @type {Plane} */ plane, look, below = false) {
  const fall = Math.hypot(plane.a, plane.b);
  const stretch = Math.sqrt(1 + fall * fall);
  const [downX, downZ] = fall > 1e-6 ? [plane.a / fall, plane.b / fall] : [0, 1];
  const turn = below ? -1 : 1;
  const [acrossX, acrossZ] = [-downZ * turn, downX * turn];
  return (/** @type {number[]} */ point) => [
    ((point[0] * acrossX + point[2] * acrossZ) * PROP_TEXELS_M) / look[2],
    (-(point[0] * downX + point[2] * downZ) * stretch * PROP_TEXELS_M) / look[3],
  ];
}

/** A piece's slopes: each plane's share of its outline, where it is the lowest, and that share's corners on it - the
 *  corners of the measured roof. */
export function slopesOf(/** @type {RoofPiece} */ piece) {
  const slopes = [];
  piece.planes.forEach((plane, index) => {
    let share = piece.outline;
    piece.planes.forEach((other, at) => {
      if (at === index || share.length < 3) return;
      share = clip(share, ([x, z]) => heightOf(plane, x, z) - heightOf(other, x, z));
    });
    if (share.length >= 3) slopes.push({ plane, share, top: share.map(([x, z]) => [x, heightOf(plane, x, z), z]) });
  });
  return slopes;
}

/** A roof piece built: each plane's share of its outline, its slope up in its picture and, unless the piece is a ramp,
 *  its soffit under it in `under` and a fascia along each stretch of the outline it holds where no other of `pieces`
 *  carries the roof on past it (a dome's next facet). */
export function buildRoofPiece(add, /** @type {RoofPiece} */ piece, under, /** @type {RoofPiece[]} */ pieces = []) {
  for (const { plane, share, top } of slopesOf(piece)) {
    const length = Math.hypot(plane.a, 1, plane.b);
    const up = [plane.a / length, 1 / length, plane.b / length];
    polygon(add, piece.look, top, up, slopeUv(plane, piece.look));
    if (!piece.thick) continue;
    const low = top.map(([x, y, z]) => [x, y - piece.thick, z]);
    polygon(
      add,
      under,
      low,
      up.map((value) => -value),
      slopeUv(plane, under, true),
    );
    share.forEach(([x, z], k) => {
      const [nextX, nextZ] = share[(k + 1) % share.length];
      const onEdge = piece.outline.some(([fromX, fromZ], at) => {
        const [toX, toZ] = piece.outline[(at + 1) % piece.outline.length];
        const length = Math.hypot(toX - fromX, toZ - fromZ) || 1;
        const off = (pointX, pointZ) =>
          Math.abs((toX - fromX) * (pointZ - fromZ) - (toZ - fromZ) * (pointX - fromX)) / length;
        return off(x, z) < 1e-4 && off(nextX, nextZ) < 1e-4;
      });
      if (!onEdge) return;
      const out = [nextZ - z, 0, x - nextX];
      const reach = Math.hypot(out[0], out[2]) || 1;
      const [from, to] = [top[k], top[(k + 1) % top.length]];
      const [pastX, pastZ] = [(x + nextX) / 2 + (out[0] / reach) * 0.05, (z + nextZ) / 2 + (out[2] / reach) * 0.05];
      const edge = (from[1] + to[1]) / 2;
      const carried = pieces.some(
        (other) => other !== piece && within(other, pastX, pastZ) && Math.abs(topOf(other, pastX, pastZ) - edge) < 0.3,
      );
      if (carried) return;
      add.quad(
        under,
        [from, to, low[(k + 1) % low.length], low[k]],
        out.map((value) => value / reach),
      );
    });
  }
}

/** A piece's own walls under its outline, from `low` up to its soffit along each edge, bending where its planes
 *  cross over the edge (a merlon's pitched cap closed at its ends), each looking out of it. */
export function pieceFoot(add, /** @type {RoofPiece} */ piece, look, low) {
  const points = piece.outline;
  points.forEach(([x, z], k) => {
    const [nextX, nextZ] = points[(k + 1) % points.length];
    // the edge's ends and where two of the piece's planes meet over it, in order along it
    const along = [0, 1];
    piece.planes.forEach((first, i) =>
      piece.planes.slice(i + 1).forEach((second) => {
        const start = heightOf(first, x, z) - heightOf(second, x, z);
        const rate = heightOf(first, nextX, nextZ) - heightOf(second, nextX, nextZ) - start;
        if (Math.abs(rate) > 1e-9 && -start / rate > 1e-4 && -start / rate < 1 - 1e-4) along.push(-start / rate);
      }),
    );
    along.sort((a, b) => a - b);
    const at = (/** @type {number} */ share) => [x + (nextX - x) * share, z + (nextZ - z) * share];
    const out = [nextZ - z, 0, x - nextX];
    const reach = Math.hypot(out[0], out[2]) || 1;
    const normal = out.map((value) => value / reach);
    for (let step = 0; step + 1 < along.length; step++) {
      const [from, to] = [at(along[step]), at(along[step + 1])];
      if (Math.hypot(to[0] - from[0], to[1] - from[1]) < 1e-3) continue;
      const [high, nextHigh] = [from, to].map(([pointX, pointZ]) => topOf(piece, pointX, pointZ) - piece.thick);
      const [rises, risesNext] = [high > low + 0.01, nextHigh > low + 0.01];
      if (!rises && !risesNext) continue;
      const [foot, footNext] = [
        [from[0], low, from[1]],
        [to[0], low, to[1]],
      ];
      if (rises && risesNext)
        add.quad(look, [foot, [from[0], high, from[1]], [to[0], nextHigh, to[1]], footNext], normal);
      else add.tri(look, [foot, rises ? [from[0], high, from[1]] : [to[0], nextHigh, to[1]], footNext], normal);
    }
  });
}

/** A dormer's gable: under each edge of a piece that peaks along it (a gable's foot, not an eave) and stands wholly
 *  over another piece's slope, a wall from that slope up to the piece's soffit, looking out of it, in `look`. */
export function dormerGables(add, /** @type {RoofPiece} */ piece, /** @type {RoofPiece[]} */ pieces, look) {
  const points = piece.outline;
  points.forEach(([x, z], k) => {
    const [nextX, nextZ] = points[(k + 1) % points.length];
    const length = Math.hypot(nextX - x, nextZ - z);
    if (length < 0.2) return;
    const steps = Math.max(2, Math.ceil(length / GABLE_STEP_M));
    const at = (/** @type {number} */ share) => [x + (nextX - x) * share, z + (nextZ - z) * share];
    // the slope under a point a hand out of the edge, the highest of the other pieces' there
    const out = [(nextZ - z) / length, (x - nextX) / length];
    const below = (/** @type {number[]} */ [pointX, pointZ]) => {
      const [pastX, pastZ] = [pointX + out[0] * 0.05, pointZ + out[1] * 0.05];
      const under = pieces
        .filter((other) => other !== piece && within(other, pastX, pastZ))
        .map((other) => topOf(other, pointX, pointZ));
      return under.length ? Math.max(...under) : null;
    };
    const samples = Array.from({ length: steps + 1 }, (_, step) => {
      const point = at(step / steps);
      return { point, high: topOf(piece, point[0], point[1]) - piece.thick, low: below(point) };
    });
    if (samples.some((sample) => sample.low === null)) return;
    const [first, last] = [samples[0].high, samples[steps].high];
    if (Math.max(...samples.map((sample) => sample.high)) < Math.max(first, last) + GABLE_PEAK_M) return;
    const normal = [out[0], 0, out[1]];
    for (let step = 0; step < steps; step++) {
      const [a, b] = [samples[step], samples[step + 1]];
      if (a.high <= a.low + 0.01 && b.high <= b.low + 0.01) continue;
      const corner = (/** @type {any} */ sample, /** @type {number} */ y) => [sample.point[0], y, sample.point[1]];
      const [rises, risesNext] = [a.high > a.low + 0.01, b.high > b.low + 0.01];
      if (rises && risesNext)
        add.quad(look, [corner(a, a.low), corner(b, b.low), corner(b, b.high), corner(a, a.high)], normal);
      else add.tri(look, [corner(a, a.low), corner(b, b.low), rises ? corner(a, a.high) : corner(b, b.high)], normal);
    }
  });
}
/** A gable is built in stretches no longer than this (m), and peaks this much (m) over its edge's ends. */
const GABLE_STEP_M = 0.4;
const GABLE_PEAK_M = 0.3;
