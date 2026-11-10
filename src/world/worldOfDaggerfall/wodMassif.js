// @ts-check
// World of Daggerfall's Mountains layouts stand 8 to 36 ARCH3D pebbles stretched into spires up to 1.4 km tall; this
// builds one rock massif in their place. Its footprint is the pebbles' union
// over the site's level, a signed distance on a lattice; its summit stands where the spires stood tallest, no taller
// than the landforms' own peaks or a third of its width; spurs, crags, strata ledges and talus are hash noise on it.
// A restricted quadtree meshes it near, coarsened for collision and for the far view; the foot is sunk into the
// ground it stands on and a skirt hangs under it. Sums, products, quotients and Math.sqrt alone, so every client
// stands the same rock. Pure: the pieces, the ground and a seed in, the models out.
import { LANDFORM_DIALS } from '../landforms.js';
import { STREAMING_TERRAIN_SCALE } from '../terrain/terrainSampler.js';
import { capShare, CAP_NONE } from '../peaks/snowcap.js';
import { clampExact, lerpExact, noise2, smoothExact } from '../gen2/exact.js';
import { hash32 } from '../blockHash.js';

/** The landforms' tallest mountain over its hills (a mountain land's sharp peaks: 320 kernel units), in metres. */
export const WOD_MASSIF_TOP_M = LANDFORM_DIALS.lands.mountain.peaks.high * STREAMING_TERRAIN_SCALE;

/** THE DIALS, metres unless named. */
export const WOD_MASSIF = Object.freeze({
  top: WOD_MASSIF_TOP_M, // the tallest summit over its ground at most
  widthShare: 1 / 3, // and at most this share of the footprint's narrowest width
  hugeScale: 1e5, // a piece stretched past this on an axis is left out (01r1's object 2, never seen)
  lattice: 8, // the finest step
  fieldStep: 2, // the outline's grid, in lattice steps; the skyline's is twice it
  groundStep: 8, // the ground's grid deep inside, in lattice steps
  maxLeaf: 128, // the widest leaf
  maxSpan: 12000, // a footprint wider than this is no layout's (theirs are under 5 km): none stands
  roundSteps: 3, // the outline grid's steps the depth is blurred over deep inside: no crease on the medial axis
  sink: 3, // how far under the ground the foot stands
  sinkRun: 24, // past the outline, over which the foot eases down to its sink - no crease for the mesh to chase
  skirt: 40, // how far the skirt hangs under the foot (the terrain's own crack skirt's depth)
  footBand: 32, // inside the outline this far the ground is read at every vertex
  near: Object.freeze({ tris: 9000, tol: 0.5, foot: 64 }), // the drawn form: its budget, the departure it stops at, its foot's leaf
  collide: Object.freeze({ tris: 4500, tol: 1.5, foot: 128 }), // the near form coarsened to `tris`, no merge past `tol` off it
  far: Object.freeze({ tris: 2600, tol: 10, foot: 128 }), // the same, for the far view
  tile: 6.4, // one texture repeat: the terrain's ground tile, 64 texels on 6.4 m
  lodPerM: 515, // a metre's error under two pixels past 515 m (1080 rows over a 60 degree view)
  lodMin: 900, // the far form's distance past the massif's reach, held between these
  lodMax: 2600,
  macro: 0.86, // the share of the cap the smooth shape stands to; the detail stands on it
});

/** The rock: TEXTURE.302's stone (DFU's ground set, base record 3), which the pixel's climate table swaps by ApplyClimate
 *  to its own set and season. The snow: a winter set's ground (record 2). */
export const WOD_MASSIF_ROCK = Object.freeze([302, 3]);
export const WOD_MASSIF_SNOW_RECORD = 2;

// ── deterministic noise: the exact kit's (world/gen2/exact.js), and its three-dimensional twin on the same hash ──

const fade = (value) => value * value * value * (value * (value * 6 - 15) + 10);
const ROOT_HALF = Math.SQRT1_2;
/** The twelve edge directions of a cube, three numbers each. */
const GRAD3 = Float64Array.of(
  1,
  1,
  0,
  -1,
  1,
  0,
  1,
  -1,
  0,
  -1,
  -1,
  0,
  1,
  0,
  1,
  -1,
  0,
  1,
  1,
  0,
  -1,
  -1,
  0,
  -1,
  0,
  1,
  1,
  0,
  -1,
  1,
  0,
  1,
  -1,
  0,
  -1,
  -1,
);
const grad3 = (seed, cellX, cellY, cellZ, dx, dy, dz) => {
  const k = (hash32(seed, cellX, cellY, cellZ) % 12) * 3;
  return GRAD3[k] * dx + GRAD3[k + 1] * dy + GRAD3[k + 2] * dz;
};

/** Seeded gradient noise in three dimensions, about -1..1 - exact.js noise2's law with a third axis. */
export function massifNoise3(seed, x, y, z) {
  const cellX = Math.floor(x),
    cellY = Math.floor(y),
    cellZ = Math.floor(z);
  const fracX = x - cellX,
    fracY = y - cellY,
    fracZ = z - cellZ;
  const corner = (i, j, k) => grad3(seed, cellX + i, cellY + j, cellZ + k, fracX - i, fracY - j, fracZ - k);
  const fadeX = fade(fracX),
    fadeY = fade(fracY),
    fadeZ = fade(fracZ);
  const near = lerpExact(
    lerpExact(corner(0, 0, 0), corner(1, 0, 0), fadeX),
    lerpExact(corner(0, 1, 0), corner(1, 1, 0), fadeX),
    fadeY,
  );
  const far = lerpExact(
    lerpExact(corner(0, 0, 1), corner(1, 0, 1), fadeX),
    lerpExact(corner(0, 1, 1), corner(1, 1, 1), fadeX),
    fadeY,
  );
  return lerpExact(near, far, fadeZ);
}

const clamp01 = (value) => clampExact(value, 0, 1);
const smooth = smoothExact;
/** The larger of two heights, rounded over `round` metres where they meet (a polynomial smooth maximum): no crease. */
const smoothMax = (a, b, round) => {
  const near = Math.max(round - Math.abs(a - b), 0) / round;
  return Math.max(a, b) + near * near * round * 0.25;
};
/** A crest: 1 where the noise crosses zero, rounded over `round` of it - a ridge the mesh can follow, never a crease. */
const crest = (n, round) => 1 - Math.sqrt(n * n + round * round) + round;

// ── the pieces ────────────────────────────────────────────────────────

/**
 * A piece's matrix, column-major T * R(q) * S - wodLocationObjects.js objectMatrix's law, its quaternion normalised by
 * Math.sqrt, so every client stands the same footprint.
 * @param {ArrayLike<number>} pos @param {{x:number,y:number,z:number,w:number}} rot @param {{x:number,y:number,z:number}} scale
 */
export function massifPieceMatrix(pos, rot, scale) {
  let { x, y, z, w } = rot;
  const n = Math.sqrt(x * x + y * y + z * z + w * w);
  if (n > 0) {
    x /= n;
    y /= n;
    z /= n;
    w /= n;
  } else {
    x = 0;
    y = 0;
    z = 0;
    w = 1;
  }
  const qxx = x * x,
    qyy = y * y,
    qzz = z * z,
    qxy = x * y,
    qxz = x * z,
    qyz = y * z,
    qwx = w * x,
    qwy = w * y,
    qwz = w * z;
  const scaleX = scale.x,
    scaleY = scale.y,
    scaleZ = scale.z;
  // prettier-ignore
  return [
    (1 - 2 * (qyy + qzz)) * scaleX, 2 * (qxy + qwz) * scaleX, 2 * (qxz - qwy) * scaleX, 0,
    2 * (qxy - qwz) * scaleY, (1 - 2 * (qxx + qzz)) * scaleY, 2 * (qyz + qwx) * scaleY, 0,
    2 * (qxz + qwy) * scaleZ, 2 * (qyz - qwx) * scaleZ, (1 - 2 * (qxx + qyy)) * scaleZ, 0,
    pos[0], pos[1], pos[2], 1,
  ];
}

/** Whether a piece's matrix stretches past `hugeScale` on an axis - the layout's lost object. */
export function hugePiece(matrix, huge = WOD_MASSIF.hugeScale) {
  const column = (k) => matrix[k] * matrix[k] + matrix[k + 1] * matrix[k + 1] + matrix[k + 2] * matrix[k + 2];
  return Math.max(column(0), column(4), column(8)) > huge * huge;
}

/** The convex hull of 2-D points (x, z pairs), counter-clockwise from above (+y), by the monotone chain. */
export function convexHull(pts) {
  const sorted = pts.slice().sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  if (sorted.length < 3) return sorted;
  const cross = (origin, a, b) => (a[0] - origin[0]) * (b[1] - origin[1]) - (a[1] - origin[1]) * (b[0] - origin[0]);
  const lower = [],
    upper = [];
  for (const point of sorted) {
    while (lower.length >= 2 && cross(lower[lower.length - 2], lower[lower.length - 1], point) <= 0) lower.pop();
    lower.push(point);
  }
  for (let i = sorted.length - 1; i >= 0; i--) {
    const point = sorted[i];
    while (upper.length >= 2 && cross(upper[upper.length - 2], upper[upper.length - 1], point) <= 0) upper.pop();
    upper.push(point);
  }
  upper.pop();
  lower.pop();
  return lower.concat(upper);
}

/**
 * Each piece's part over the site's level `base`: its outline seen from above (a convex hull of the vertices over the
 * level and the edges' crossings of it), its triangles in the layout's frame and its top. A piece wholly under the
 * level, or stretched past `hugeScale`, gives none.
 * @param {Array<{positions: ArrayLike<number>, indices: ArrayLike<number>, matrix: ArrayLike<number>}>} pieces
 * @param {number} base
 */
export function massifOutlines(pieces, base) {
  const out = [];
  for (const piece of pieces) {
    const matrix = piece.matrix;
    if (hugePiece(matrix)) continue;
    const verts = piece.positions,
      n = Math.floor(verts.length / 3);
    const w = new Float64Array(n * 3);
    for (let i = 0; i < n; i++) {
      const x = verts[i * 3],
        y = verts[i * 3 + 1],
        z = verts[i * 3 + 2];
      w[i * 3] = matrix[0] * x + matrix[4] * y + matrix[8] * z + matrix[12];
      w[i * 3 + 1] = matrix[1] * x + matrix[5] * y + matrix[9] * z + matrix[13];
      w[i * 3 + 2] = matrix[2] * x + matrix[6] * y + matrix[10] * z + matrix[14];
    }
    const pts = [];
    let top = -Infinity;
    for (let i = 0; i < n; i++) {
      if (w[i * 3 + 1] < base) continue;
      pts.push([w[i * 3], w[i * 3 + 2]]);
      if (w[i * 3 + 1] > top) top = w[i * 3 + 1];
    }
    const tris = piece.indices;
    for (let tri = 0; tri + 2 < tris.length; tri += 3) {
      for (let e = 0; e < 3; e++) {
        const a = tris[tri + e],
          b = tris[tri + ((e + 1) % 3)];
        const aboveA = w[a * 3 + 1] - base,
          aboveB = w[b * 3 + 1] - base;
        if (aboveA >= 0 === aboveB >= 0) continue;
        const share = aboveA / (aboveA - aboveB);
        pts.push([w[a * 3] + (w[b * 3] - w[a * 3]) * share, w[a * 3 + 2] + (w[b * 3 + 2] - w[a * 3 + 2]) * share]);
      }
    }
    if (pts.length < 3) continue;
    const hull = convexHull(pts);
    if (hull.length < 3) continue;
    out.push({ hull, top: top - base, world: w, indices: tris });
  }
  return out;
}

// ── the fields ────────────────────────────────────────────────────────

/** Felzenszwalb's exact squared distance transform of one line (`f` +Infinity where far), into `d`. */
function edt1(cost, n, out, vertices, z) {
  let k = -1;
  for (let cell = 0; cell < n; cell++) {
    if (cost[cell] === Infinity) continue;
    if (k < 0) {
      k = 0;
      vertices[0] = cell;
      z[0] = -Infinity;
      z[1] = Infinity;
      continue;
    }
    let meet =
      (cost[cell] + cell * cell - (cost[vertices[k]] + vertices[k] * vertices[k])) / (2 * cell - 2 * vertices[k]);
    while (meet <= z[k]) {
      k--;
      meet =
        (cost[cell] + cell * cell - (cost[vertices[k]] + vertices[k] * vertices[k])) / (2 * cell - 2 * vertices[k]);
    }
    k++;
    vertices[k] = cell;
    z[k] = meet;
    z[k + 1] = Infinity;
  }
  if (k < 0) {
    for (let cell = 0; cell < n; cell++) out[cell] = Infinity;
    return;
  }
  k = 0;
  for (let cell = 0; cell < n; cell++) {
    while (z[k + 1] < cell) k++;
    out[cell] = (cell - vertices[k]) * (cell - vertices[k]) + cost[vertices[k]];
  }
}

/** The squared distance (in nodes) from every node of an nx x nz grid to the nearest node where `seed` is set. */
function edt2(seed, cols, rows) {
  const out = new Float64Array(cols * rows);
  const len = Math.max(cols, rows);
  const cost = new Float64Array(len),
    line = new Float64Array(len),
    vertices = new Int32Array(len),
    z = new Float64Array(len + 1);
  for (let j = 0; j < rows; j++) {
    for (let i = 0; i < cols; i++) cost[i] = seed[j * cols + i] ? 0 : Infinity;
    edt1(cost, cols, line, vertices, z);
    for (let i = 0; i < cols; i++) out[j * cols + i] = line[i];
  }
  for (let i = 0; i < cols; i++) {
    for (let j = 0; j < rows; j++) cost[j] = out[j * cols + i];
    edt1(cost, rows, line, vertices, z);
    for (let j = 0; j < rows; j++) out[j * cols + i] = line[j];
  }
  return out;
}

/** A field on a grid of `step` metres from (x0, z0), read bilinearly; `outside` past its edge. */
function gridField(values, cols, rows, x0, z0, step, outside) {
  return (x, z) => {
    const gridX = (x - x0) / step,
      gridZ = (z - z0) / step;
    if (!(gridX >= 0 && gridZ >= 0 && gridX <= cols - 1 && gridZ <= rows - 1)) return outside;
    const i = Math.min(cols - 2, Math.floor(gridX)),
      j = Math.min(rows - 2, Math.floor(gridZ));
    const fracX = gridX - i,
      fracZ = gridZ - j,
      cell = j * cols + i;
    const a = values[cell],
      b = values[cell + 1],
      cornerC = values[cell + cols],
      cornerD = values[cell + cols + 1];
    return a + fracX * (b - a) + fracZ * (cornerC - a) + fracX * fracZ * (a - b - cornerC + cornerD);
  };
}

/** Whether (x, z) lies in a counter-clockwise convex polygon. */
function inHull(hull, x, z) {
  for (let k = 0; k < hull.length; k++) {
    const a = hull[k],
      b = hull[(k + 1) % hull.length];
    if ((b[0] - a[0]) * (z - a[1]) - (b[1] - a[1]) * (x - a[0]) < 0) return false;
  }
  return true;
}

/** A separable box blur of radius `r` over an nx x nz grid, in place. */
function blur(a, cols, rows, radius) {
  const tmp = new Float64Array(Math.max(cols, rows));
  const n = 2 * radius + 1;
  for (let j = 0; j < rows; j++) {
    let sum = 0;
    for (let i = -radius; i <= radius; i++) sum += a[j * cols + Math.max(0, Math.min(cols - 1, i))];
    for (let i = 0; i < cols; i++) {
      tmp[i] = sum / n;
      sum += a[j * cols + Math.min(cols - 1, i + radius + 1)] - a[j * cols + Math.max(0, i - radius)];
    }
    for (let i = 0; i < cols; i++) a[j * cols + i] = tmp[i];
  }
  for (let i = 0; i < cols; i++) {
    let sum = 0;
    for (let j = -radius; j <= radius; j++) sum += a[Math.max(0, Math.min(rows - 1, j)) * cols + i];
    for (let j = 0; j < rows; j++) {
      tmp[j] = sum / n;
      sum += a[Math.min(rows - 1, j + radius + 1) * cols + i] - a[Math.max(0, j - radius) * cols + i];
    }
    for (let j = 0; j < rows; j++) a[j * cols + i] = tmp[j];
  }
}

/**
 * The massif as steps: a generator that yields between its parts (the host breathes there) and returns the massif, or
 * null where no piece stands over the level.
 * @param {MassifJob} job
 */
export function* massifSteps(job) {
  const dials = WOD_MASSIF,
    step = dials.lattice;
  const outlines = massifOutlines(job.pieces, job.base);
  if (!outlines.length) return null;
  yield;
  // the footprint's box, with room for the foot and the quadtree's leaves round it; its narrowest width of four ways
  let bx0 = Infinity,
    bz0 = Infinity,
    bx1 = -Infinity,
    bz1 = -Infinity;
  let diagLo = Infinity,
    diagHi = -Infinity,
    antiLo = Infinity,
    antiHi = -Infinity;
  for (const outline of outlines) {
    for (const [x, z] of outline.hull) {
      if (x < bx0) bx0 = x;
      if (x > bx1) bx1 = x;
      if (z < bz0) bz0 = z;
      if (z > bz1) bz1 = z;
      const a = (x + z) * ROOT_HALF,
        b = (x - z) * ROOT_HALF;
      if (a < diagLo) diagLo = a;
      if (a > diagHi) diagHi = a;
      if (b < antiLo) antiLo = b;
      if (b > antiHi) antiHi = b;
    }
  }
  const widthM = Math.min(bx1 - bx0, bz1 - bz0, diagHi - diagLo, antiHi - antiLo);
  const capM = Math.min(dials.top, widthM * dials.widthShare);
  const pad = 2 * dials.maxLeaf;
  const x0 = Math.floor((bx0 - pad) / dials.maxLeaf) * dials.maxLeaf,
    z0 = Math.floor((bz0 - pad) / dials.maxLeaf) * dials.maxLeaf;
  const span = Math.max(bx1 + pad - x0, bz1 + pad - z0);
  if (!(span <= dials.maxSpan)) return null;
  let levels = 0;
  while (step * (1 << levels) < span) levels++;
  const cells = 1 << levels,
    side1 = cells + 1;

  // THE OUTLINE: inside where a piece's outline holds the node, a signed distance either way (negative inside)
  const fieldM = dials.fieldStep * step,
    cols = Math.ceil((bx1 + pad - x0) / fieldM) + 1,
    rows = Math.ceil((bz1 + pad - z0) / fieldM) + 1;
  const inside = new Uint8Array(cols * rows);
  for (const outline of outlines) {
    let hx0 = Infinity,
      hz0 = Infinity,
      hx1 = -Infinity,
      hz1 = -Infinity;
    for (const [x, z] of outline.hull) {
      if (x < hx0) hx0 = x;
      if (x > hx1) hx1 = x;
      if (z < hz0) hz0 = z;
      if (z > hz1) hz1 = z;
    }
    const fromI = Math.max(0, Math.ceil((hx0 - x0) / fieldM)),
      toI = Math.min(cols - 1, Math.floor((hx1 - x0) / fieldM));
    const fromJ = Math.max(0, Math.ceil((hz0 - z0) / fieldM)),
      toJ = Math.min(rows - 1, Math.floor((hz1 - z0) / fieldM));
    for (let j = fromJ; j <= toJ; j++)
      for (let i = fromI; i <= toI; i++)
        if (!inside[j * cols + i] && inHull(outline.hull, x0 + i * fieldM, z0 + j * fieldM)) inside[j * cols + i] = 1;
  }
  const outside = new Uint8Array(cols * rows);
  for (let k = 0; k < outside.length; k++) outside[k] = inside[k] ? 0 : 1;
  const toIn = edt2(inside, cols, rows);
  yield;
  const toOut = edt2(outside, cols, rows);
  const dist = new Float64Array(cols * rows);
  let dmax = 0;
  for (let k = 0; k < dist.length; k++) {
    dist[k] = inside[k] ? -(Math.sqrt(toOut[k]) - 0.5) * fieldM : (Math.sqrt(toIn[k]) - 0.5) * fieldM;
    if (-dist[k] > dmax) dmax = -dist[k];
  }
  if (!(dmax > fieldM)) return null;
  // deep inside, the distance blurred: the medial axis's creases rounded, the outline left exact
  const blurred = Float64Array.from(dist);
  yield;
  blur(blurred, cols, rows, dials.roundSteps);
  blur(blurred, cols, rows, dials.roundSteps);
  for (let k = 0; k < dist.length; k++)
    if (dist[k] < 0) dist[k] += smooth(-2 * fieldM, -6 * fieldM, dist[k]) * (blurred[k] - dist[k]);
  const Fat = gridField(dist, cols, rows, x0, z0, fieldM, 1e6);
  yield;

  // THE LAYOUT'S SKYLINE: the pieces' tops over the level on a coarser grid, blurred - where the spires stood tallest
  const skyM = 2 * fieldM,
    lnx = Math.ceil((cols - 1) / 2) + 1,
    lnz = Math.ceil((rows - 1) / 2) + 1;
  const sky = new Float64Array(lnx * lnz);
  for (const outline of outlines) {
    const w = outline.world,
      tris = outline.indices;
    for (let tri = 0; tri + 2 < tris.length; tri += 3) {
      const a = tris[tri] * 3,
        b = tris[tri + 1] * 3,
        triC = tris[tri + 2] * 3;
      const triAx = w[a],
        triAz = w[a + 2],
        triBx = w[b],
        triBz = w[b + 2],
        triCx = w[triC],
        triCz = w[triC + 2];
      const det = (triBx - triAx) * (triCz - triAz) - (triCx - triAx) * (triBz - triAz);
      if (!(Math.abs(det) > 1e-6)) continue;
      const fromI = Math.max(0, Math.ceil((Math.min(triAx, triBx, triCx) - x0) / skyM)),
        toI = Math.min(lnx - 1, Math.floor((Math.max(triAx, triBx, triCx) - x0) / skyM));
      const fromJ = Math.max(0, Math.ceil((Math.min(triAz, triBz, triCz) - z0) / skyM)),
        toJ = Math.min(lnz - 1, Math.floor((Math.max(triAz, triBz, triCz) - z0) / skyM));
      for (let j = fromJ; j <= toJ; j++) {
        const nodeZ = z0 + j * skyM;
        for (let i = fromI; i <= toI; i++) {
          const px = x0 + i * skyM;
          const bary1 = ((triBx - px) * (triCz - nodeZ) - (triCx - px) * (triBz - nodeZ)) / det,
            bary2 = ((triCx - px) * (triAz - nodeZ) - (triAx - px) * (triCz - nodeZ)) / det,
            bary3 = 1 - bary1 - bary2;
          if (bary1 < 0 || bary2 < 0 || bary3 < 0) continue;
          const y = bary1 * w[a + 1] + bary2 * w[b + 1] + bary3 * w[triC + 1] - job.base;
          if (y > sky[j * lnx + i]) sky[j * lnx + i] = y;
        }
      }
    }
  }
  const radius = Math.max(1, Math.round((0.08 * widthM) / skyM));
  blur(sky, lnx, lnz, radius);
  blur(sky, lnx, lnz, radius);
  let lmax = 0;
  for (let j = 0; j < lnz; j++)
    for (let i = 0; i < lnx; i++)
      if (Fat(x0 + i * skyM, z0 + j * skyM) < 0 && sky[j * lnx + i] > lmax) lmax = sky[j * lnx + i];
  for (let k = 0; k < sky.length; k++) sky[k] = lmax > 0 ? sky[k] / lmax : 1;
  const Lat = gridField(sky, lnx, lnz, x0, z0, skyM, 0);

  // THE MACRO SHAPE: a smoothstep of the depth (talus-concave at the foot, rounded at the top) by the skyline
  const SKY = 0.35;
  const shape = (x, z) => {
    const field = Fat(x, z);
    if (field >= 0) return 0;
    return smooth(0, 1, -field / dmax) * (SKY + (1 - SKY) * Lat(x, z));
  };
  const shapes = new Float64Array(lnx * lnz);
  let pmax = 0;
  for (let j = 0; j < lnz; j++)
    for (let i = 0; i < lnx; i++) {
      const value = shape(x0 + i * skyM, z0 + j * skyM);
      shapes[j * lnx + i] = value;
      if (value > pmax) pmax = value;
    }
  if (!(pmax > 0)) return null;
  const amp = (dials.macro * capM) / pmax;
  const macro = (x, z) => amp * shape(x, z);
  // the summits the spurs fall from: the shape's highest local tops, a quarter of the width apart
  const tops = [];
  for (let j = 1; j < lnz - 1; j++) {
    for (let i = 1; i < lnx - 1; i++) {
      const value = shapes[j * lnx + i];
      if (value < 0.5 * pmax) continue;
      let peak = true;
      for (let stepJ = -1; stepJ <= 1 && peak; stepJ++)
        for (let stepI = -1; stepI <= 1; stepI++)
          if ((stepI || stepJ) && shapes[(j + stepJ) * lnx + i + stepI] > value) peak = false;
      if (peak) tops.push({ x: x0 + i * skyM, z: z0 + j * skyM, v: value });
    }
  }
  tops.sort((a, b) => b.v - a.v || a.x - b.x || a.z - b.z);
  const summits = [];
  for (const cand of tops) {
    if (summits.length >= 3) break;
    if (
      summits.every(
        (summit) =>
          (summit.x - cand.x) * (summit.x - cand.x) + (summit.z - cand.z) * (summit.z - cand.z) >
          0.0625 * widthM * widthM,
      )
    )
      summits.push(cand);
  }
  yield;

  // THE GROUND: on a coarse grid inside, read at every vertex within the foot band. A node is read only where the
  // grid's bilinear can reach inside the band's deep side (deeper ground is the grid's, shallower the vertex's own).
  const groundM = dials.groundStep * step,
    gnx = Math.ceil(cells / dials.groundStep) + 1,
    gnz = gnx;
  const groundGrid = new Float64Array(gnx * gnz);
  for (let j = 0; j < gnz; j++) {
    for (let i = 0; i < gnx; i++)
      if (Fat(x0 + i * groundM, z0 + j * groundM) < 1.5 * groundM)
        groundGrid[j * gnx + i] = job.ground(x0 + i * groundM, z0 + j * groundM);
    if (j % 16 === 15) yield;
  }
  const Gat = gridField(groundGrid, gnx, gnz, x0, z0, groundM, 0);
  // THE BASE the relief stands on: the ground at its outline carried inward, each node the inverse-distance mean of the
  // outline's ground, so the massif rises from its foot's level and never from a hill inside it - a landform's own peak
  // under it is not stacked on, it stands through
  const ring = [];
  for (let j = 0; j < gnz; j++)
    for (let i = 0; i < gnx; i++) {
      const field = Fat(x0 + i * groundM, z0 + j * groundM);
      if (field > -groundM && field < 1.5 * groundM) ring.push(i, j, groundGrid[j * gnx + i]);
    }
  const baseGrid = Float64Array.from(groundGrid);
  for (let j = 0; j < gnz; j++) {
    for (let i = 0; i < gnx; i++) {
      if (!(Fat(x0 + i * groundM, z0 + j * groundM) <= -groundM) || !ring.length) continue;
      let sum = 0,
        weights = 0;
      for (let k = 0; k < ring.length; k += 3) {
        const offI = ring[k] - i,
          offJ = ring[k + 1] - j,
          weight = 1 / (offI * offI + offJ * offJ + 1);
        sum += weight * ring[k + 2];
        weights += weight;
      }
      baseGrid[j * gnx + i] = sum / weights;
    }
    if (j % 16 === 15) yield;
  }
  const Bat = gridField(baseGrid, gnx, gnz, x0, z0, groundM, 0);
  yield;

  const seed = job.seed | 0;
  const strataM = Math.max(20, 0.14 * capM),
    dipX = noise2(seed, 0.37, 0.71) * 0.04,
    dipZ = noise2(seed, 0.91, 0.13) * 0.04;
  const spurR = 0.35 * widthM,
    fall2 = 0.01 * widthM * widthM,
    summitFade = 0.12 * widthM;
  /** The massif's height over the ground at (x, z): negative past the outline. */
  const relief = (x, z) => {
    const field = Fat(x, z);
    if (field >= 0) return -dials.sink * smooth(0, dials.sinkRun, field); // past the outline the foot eases under the ground
    const macroH = macro(x, z),
      depth = clamp01(-field / dmax),
      up = macroH / capM;
    // SPURS down the fall line: ridges radiating from each summit, where the noise round it crosses zero
    let spur = 0,
      wsum = 0;
    for (let k = 0; k < summits.length; k++) {
      const summit = summits[k],
        dx = x - summit.x,
        dz = z - summit.z,
        dist2 = dx * dx + dz * dz,
        dist = Math.sqrt(dist2) + 1e-9;
      const ridge = crest(
        massifNoise3(seed + k * 101, (dx / dist) * 1.7, (dz / dist) * 1.7, dist / spurR + k * 7.31),
        0.12,
      );
      const weight = 1 / (dist2 + fall2);
      spur += weight * (ridge * ridge - 0.42) * smooth(0, summitFade, dist);
      wsum += weight;
    }
    if (wsum > 0) spur = (spur / wsum) * 0.24 * macroH * smooth(0, 0.3, depth) * (1 - 0.6 * smooth(0.75, 1, depth));
    // CRAGS: a ridged roughness that grows with height
    const crag1 = crest(noise2(seed + 7, x / 96, z / 96), 0.15);
    const crag = (crag1 * crag1 - 0.45) * 0.06 * capM * smooth(0.25, 0.75, up);
    let height = macroH + spur + crag;
    // STRATA LEDGES: the height terraced on gently dipping beds, where the flank is steep and the beds show
    const probe = 8;
    const slopeX = (macro(x + probe, z) - macro(x - probe, z)) / (2 * probe),
      slopeZ = (macro(x, z + probe) - macro(x, z - probe)) / (2 * probe);
    const slope = Math.sqrt(slopeX * slopeX + slopeZ * slopeZ);
    const show =
      smooth(0.3, 0.8, slope) * smooth(-0.25, 0.35, noise2(seed + 13, x / 300, z / 300)) * smooth(0.1, 0.3, depth);
    if (show > 0) {
      const bed = (height + dipX * x + dipZ * z) / strataM,
        k = Math.floor(bed),
        frac = bed - k;
      height += show * 0.65 * (k + smooth(0.4, 1, frac) - bed) * strataM;
    }
    // TALUS: boulders heaped at the foot; a little roll over all
    const lump = noise2(seed + 17, x / 44, z / 44);
    height += (lump > 0 ? lump : 0) * 0.014 * capM * smooth(0, 0.035, depth) * (1 - smooth(0.06, 0.18, depth));
    height += noise2(seed + 19, x / 130, z / 130) * 0.015 * capM * smooth(0, 0.08, depth);
    if (height < -dials.sink) height = -dials.sink;
    return underCap(height, capM);
  };
  /** The ground the massif stands on at (x, z): the grid's deep inside, the vertex's own near and past the foot. */
  const footShare = (x, z) => smooth(-dials.footBand, -dials.footBand / 2, Fat(x, z));
  const groundAt = (x, z) => {
    const share = footShare(x, z);
    if (share <= 0) return Bat(x, z);
    const ownGround = job.ground(x, z);
    if (share >= 1) return ownGround;
    const baseGround = Bat(x, z);
    return baseGround + share * (ownGround - baseGround);
  };
  /** The land itself under (x, z): the grid's deep inside, the vertex's own near and past the foot. */
  const underAt = (x, z) => {
    const share = footShare(x, z);
    if (share <= 0) return Gat(x, z);
    const ownGround = job.ground(x, z);
    if (share >= 1) return ownGround;
    const gridGround = Gat(x, z);
    return gridGround + share * (ownGround - gridGround);
  };

  // THE LATTICE the forms share: a vertex's height read once
  const memo = new Float64Array(side1 * side1).fill(NaN);
  let summitM = 0;
  const vtx = (i, j) => {
    const key = i * side1 + j;
    let value = memo[key];
    if (value !== value) {
      const x = x0 + i * step,
        z = z0 + j * step,
        height = relief(x, z);
      if (height > summitM) summitM = height;
      // over its base, but never more than a sink under the land: where the land stands higher, the massif lies in it
      // (at the foot the base is the land itself, so the foot keeps its sink)
      const over = groundAt(x, z) + height,
        inner = 1 - footShare(x, z);
      value = inner > 0 ? over + inner * (smoothMax(over, underAt(x, z) - dials.sink, dials.sink * 4) - over) : over;
      memo[key] = value;
    }
    return value;
  };
  const tree = {
    vtx,
    rel: (i, j) => Fat(x0 + i * step, z0 + j * step),
    N: cells,
    h: step,
    maxLeaf: dials.maxLeaf,
    fin: dials.sinkRun + 1,
    footLo: -dials.footBand,
  };
  const frame = { N: cells, h: step, x0, z0 };
  yield;
  // the near form refined to its budget; the collision and far forms are it, coarsened within their tolerance of it
  const refined = yield* refine(tree, dials.near);
  const forms = {};
  for (const name of ['near', 'collide', 'far']) {
    const leaves = name === 'near' ? refined.leaves : coarsen(tree, refined, dials[name]);
    yield* balance(tree, leaves, refined.startLevel);
    forms[name] = triangulate(tree, leaves);
    yield;
  }
  const look = {
    snowLine: job.snowLine ?? CAP_NONE,
    seaY: job.seaY ?? 0,
    snowArchive: job.snowArchive ?? null,
    rock: job.rock ?? WOD_MASSIF_ROCK,
  };
  const near = modelOf(forms.near, vtx, frame, look);
  yield;
  const far = modelOf(forms.far, vtx, frame, look);
  const collide = solidOf(forms.collide, vtx, frame);
  // the massif's box, its middle and its reach - for the draw's far form, the pixel's bounds and its rock boxes
  const box = [Infinity, Infinity, Infinity, -Infinity, -Infinity, -Infinity];
  for (let k = 0; k < near.positions.length; k += 3) {
    for (let a = 0; a < 3; a++) {
      if (near.positions[k + a] < box[a]) box[a] = near.positions[k + a];
      if (near.positions[k + a] > box[3 + a]) box[3 + a] = near.positions[k + a];
    }
  }
  const centre = [(box[0] + box[3]) / 2, (box[1] + box[4]) / 2, (box[2] + box[5]) / 2];
  const extX = box[3] - box[0],
    extY = box[4] - box[1],
    extZ = box[5] - box[2];
  const reach = Math.sqrt(extX * extX + extY * extY + extZ * extZ) / 2;
  const lodM = Math.max(dials.lodMin, Math.min(dials.lodMax, dials.lodPerM * forms.far.err));
  return {
    near,
    far,
    collide,
    box,
    centre,
    reach,
    lodM,
    rocks: rockBoxes(Fat, vtx, underAt, frame, 2 * dials.fieldStep),
    stats: {
      widthM,
      capM,
      summitM,
      pieces: outlines.length,
      nearTris: near.indices.length / 3,
      farTris: far.indices.length / 3,
      collideTris: collide.indices.length / 3,
      err: { near: forms.near.err, collide: forms.collide.err, far: forms.far.err },
    },
    frame,
    relief,
    groundAt,
    underAt,
  };
}

/** A height held under the cap: itself to 90 % of the cap, past that eased toward it, never reaching it. */
export function underCap(height, capM) {
  const share = height / capM;
  if (!(share > 0.9)) return height;
  const over = (share - 0.9) / 0.1;
  return capM * (0.9 + 0.1 * (over / (1 + over)));
}

/** The massif built at once (a test's, or a host that need not breathe). @param {MassifJob} job */
export function buildMassif(job) {
  const steps = massifSteps(job);
  let step = steps.next();
  while (!step.done) step = steps.next();
  return step.value;
}

/**
 * @typedef {{ pieces: Array<{positions: ArrayLike<number>, indices: ArrayLike<number>, matrix: ArrayLike<number>}>,
 *   ground: (x: number, z: number) => number, base: number, seed: number,
 *   snowLine?: number, seaY?: number, snowArchive?: ?number, rock?: readonly number[] }} MassifJob
 */

// ── the forms ─────────────────────────────────────────────────────────

/** A leaf's faces, on the average of a refined massif (two, or three to eight where a finer neighbour meets it). */
const LEAF_TRIS = 2.7;
const keyOf = (level, i, j) => level * 1e14 + i * 1e7 + j;

/** A quadtree node at level `l` and lattice corner (i, j), or null where none of it stands within `fin` of the outline;
 *  `err` its departure from the surface measured across it, `foot` whether it reaches over the foot band. */
function nodeOf(tree, level, i, j) {
  const side = tree.N >> level,
    mid = side >= 2 ? tree.rel(i + side / 2, j + side / 2) : (tree.rel(i, j) + tree.rel(i + 1, j + 1)) / 2;
  const reach = side * tree.h * 1.07; // half a diagonal and a margin: the bilinear distance is near 1-Lipschitz
  if (!(mid - reach < tree.fin)) return null;
  return {
    l: level,
    i,
    j,
    s: side,
    key: keyOf(level, i, j),
    err: errOf(tree, i, j, side, null),
    foot: mid + reach > tree.footLo,
    kids: null,
    acc: 0,
  };
}

/** How far the leaf at (i, j) of side `s` departs from the surface - or, given `kids`' errors, from the form under it -
 *  at its middle and its edges' middles, measured across its own slope. */
function errOf(tree, i, j, span, kidsAcc) {
  if (span < 2) return 0;
  const height = tree.vtx,
    a = height(i, j),
    b = height(i + span, j),
    cornerC = height(i, j + span),
    cornerD = height(i + span, j + span),
    half = span / 2,
    side = span * tree.h;
  const slopeX = (b - a + cornerD - cornerC) / (2 * side),
    slopeZ = (cornerC - a + cornerD - b) / (2 * side);
  let e = Math.abs(height(i + half, j + half) - (a + b + cornerC + cornerD) / 4);
  e = Math.max(e, Math.abs(height(i + half, j) - (a + b) / 2), Math.abs(height(i, j + half) - (a + cornerC) / 2));
  e = Math.max(
    e,
    Math.abs(height(i + span, j + half) - (b + cornerD) / 2),
    Math.abs(height(i + half, j + span) - (cornerC + cornerD) / 2),
  );
  return e / Math.sqrt(1 + slopeX * slopeX + slopeZ * slopeZ) + (kidsAcc ?? 0);
}

/**
 * The near form: a quadtree over the lattice from leaves of `maxLeaf`, the leaf departing furthest from the surface split
 * first, to `budget.tris`; over the foot band no leaf wider than `budget.foot`. Answers the tree's roots, its leaves and
 * the level it starts at.
 */
function* refine(tree, budget) {
  const { N: cells, h: step } = tree;
  let startLevel = 0;
  while ((cells >> startLevel) * step > tree.maxLeaf) startLevel++;
  const rootSide = cells >> startLevel,
    footLeaf = Math.max(1, Math.round(budget.foot / step));
  const leaves = new Map(),
    roots = [];
  const heap = [];
  const pri = (n) => (n.s > footLeaf && n.foot ? Infinity : n.err);
  const better = (a, b) => (a.pri !== b.pri ? a.pri > b.pri : a.key < b.key);
  const push = (n) => {
    n.pri = pri(n);
    heap.push(n);
    let k = heap.length - 1;
    while (k > 0) {
      const parentAt = (k - 1) >> 1;
      if (!better(heap[k], heap[parentAt])) break;
      const swap = heap[k];
      heap[k] = heap[parentAt];
      heap[parentAt] = swap;
      k = parentAt;
    }
  };
  const pop = () => {
    const top = heap[0],
      last = heap.pop();
    if (heap.length) {
      heap[0] = last;
      let k = 0;
      for (;;) {
        const left = 2 * k + 1,
          right = left + 1;
        let b = k;
        if (left < heap.length && better(heap[left], heap[b])) b = left;
        if (right < heap.length && better(heap[right], heap[b])) b = right;
        if (b === k) break;
        const swap = heap[k];
        heap[k] = heap[b];
        heap[b] = swap;
        k = b;
      }
    }
    return top;
  };
  for (let j = 0; j < cells; j += rootSide)
    for (let i = 0; i < cells; i += rootSide) {
      const n = nodeOf(tree, startLevel, i, j);
      if (!n) continue;
      roots.push(n);
      leaves.set(n.key, n);
      push(n);
    }
  let steps = 0;
  while (heap.length) {
    const n = heap[0];
    if (n.s < 2) {
      pop();
      continue;
    }
    if (n.pri !== Infinity && (n.pri <= budget.tol || LEAF_TRIS * leaves.size >= budget.tris)) break;
    pop();
    for (const k of splitNode(tree, n, leaves)) push(k);
    if (++steps % 64 === 0) yield;
  }
  return { roots, leaves, startLevel };
}

/** Split a leaf into its four children (those within the massif), in place in `leaves`. */
function splitNode(tree, n, leaves) {
  leaves.delete(n.key);
  n.kids = [];
  const half = n.s / 2;
  for (let quarter = 0; quarter < 4; quarter++) {
    const k = nodeOf(tree, n.l + 1, n.i + (quarter & 1) * half, n.j + (quarter >> 1) * half);
    n.kids.push(k);
    if (k) leaves.set(k.key, k);
  }
  return n.kids.filter(Boolean);
}

/**
 * A coarser form of the refined tree: the four children of a node merged into it, the merge that departs least from the
 * form under it first (each merge adding what its children had departed), until the form is within `budget.tris` or the
 * next merge would depart by more than `budget.tol`; over the foot band no leaf wider than `budget.foot`. Answers the
 * leaves, each with the departure it keeps (the refined tree is left as it was).
 */
function coarsen(tree, refined, budget) {
  const footLeaf = Math.max(1, Math.round(budget.foot / tree.h));
  const leaves = new Map();
  const parent = new Map();
  const merged = new Map(); // node key -> departure, a node standing as one leaf
  const walk = (n) => {
    if (!n.kids) {
      leaves.set(n.key, leafOf(n, 0));
      merged.set(n.key, 0);
      return;
    }
    for (const k of n.kids) {
      if (!k) continue;
      parent.set(k.key, n);
      walk(k);
    }
  };
  for (const root of refined.roots) walk(root);
  const heap = [];
  const less = (a, b) => (a.acc !== b.acc ? a.acc < b.acc : a.n.key < b.n.key);
  const push = (e) => {
    heap.push(e);
    let k = heap.length - 1;
    while (k > 0) {
      const parentAt = (k - 1) >> 1;
      if (!less(heap[k], heap[parentAt])) break;
      const swap = heap[k];
      heap[k] = heap[parentAt];
      heap[parentAt] = swap;
      k = parentAt;
    }
  };
  const pop = () => {
    const top = heap[0],
      last = heap.pop();
    if (heap.length) {
      heap[0] = last;
      let k = 0;
      for (;;) {
        const left = 2 * k + 1,
          right = left + 1;
        let b = k;
        if (left < heap.length && less(heap[left], heap[b])) b = left;
        if (right < heap.length && less(heap[right], heap[b])) b = right;
        if (b === k) break;
        const swap = heap[k];
        heap[k] = heap[b];
        heap[b] = swap;
        k = b;
      }
    }
    return top;
  };
  /** a node all of whose children stand as leaves, offered for a merge */
  const offer = (n) => {
    if (!n || (n.s > footLeaf && n.foot)) return;
    let worst = 0;
    for (const k of n.kids) {
      if (!k) continue;
      const a = merged.get(k.key);
      if (a === undefined) return;
      if (a > worst) worst = a;
    }
    push({ n, acc: errOf(tree, n.i, n.j, n.s, worst) });
  };
  const seen = new Set();
  for (const k of leaves.values()) {
    const above = parent.get(k.key);
    if (above && !seen.has(above.key)) {
      seen.add(above.key);
      offer(above);
    }
  }
  while (heap.length && LEAF_TRIS * leaves.size > budget.tris) {
    const { n, acc } = pop();
    if (acc > budget.tol) break;
    for (const k of n.kids) {
      if (!k) continue;
      leaves.delete(k.key);
      merged.delete(k.key);
    }
    leaves.set(n.key, leafOf(n, acc));
    merged.set(n.key, acc);
    offer(parent.get(n.key));
  }
  // the error a coarse leaf keeps is what it departs from the near form by
  for (const n of leaves.values()) n.err = n.acc;
  return leaves;
}

/** A node as a coarse form's leaf, keeping what it departs from the near form by. */
const leafOf = (n, acc) => ({ l: n.l, i: n.i, j: n.j, s: n.s, key: n.key, err: n.err, foot: n.foot, kids: null, acc });

/** 2:1 - every leaf's neighbour across an edge at most one level coarser, a coarser one split until it is. */
function* balance(tree, leaves, startLevel) {
  const { N: cells } = tree;
  const leafAt = (atI, atJ, below) => {
    if (atI < 0 || atJ < 0 || atI >= cells || atJ >= cells) return null;
    for (let level = below; level >= startLevel; level--) {
      const side = cells >> level,
        n = leaves.get(keyOf(level, atI - (atI % side), atJ - (atJ % side)));
      if (n) return n;
    }
    return null;
  };
  const queue = [...leaves.values()];
  let steps = 0;
  while (queue.length) {
    const n = queue.pop();
    if (leaves.get(n.key) !== n) continue;
    for (let edge = 0; edge < 4; edge++) {
      const atI = edge === 0 ? n.i - 1 : edge === 1 ? n.i + n.s : n.i,
        atJ = edge === 2 ? n.j - 1 : edge === 3 ? n.j + n.s : n.j;
      const other = leafAt(atI, atJ, n.l);
      if (other && other.l < n.l - 1) {
        queue.push(n, ...splitNode(tree, leafOf(other, other.acc), leaves));
        break;
      }
    }
    if (++steps % 2048 === 0) yield;
  }
}

/** A balanced form's faces: each leaf two, or a fan where a finer neighbour's midpoint lies on its edge. Answers the
 *  faces (three lattice ids each), the largest departure a leaf keeps and the leaves' count. */
function triangulate(tree, leaves) {
  const { N: cells, vtx } = tree;
  const side1 = cells + 1,
    id = (i, j) => i * side1 + j;
  let err = 0;
  for (const n of leaves.values()) if (n.err > err) err = n.err;
  const finer = (atI, atJ, level) => {
    if (atI < 0 || atJ < 0 || atI >= cells || atJ >= cells) return false;
    const side = cells >> (level + 1);
    return leaves.has(keyOf(level + 1, atI - (atI % side), atJ - (atJ % side)));
  };
  const tris = [];
  for (const n of leaves.values()) {
    const { i, j, s: side, l: level } = n,
      half = side / 2;
    // either half of an edge may be the finer neighbour's (its other child can lie past the massif)
    const two = (fromX, fromZ, toX, toZ) => side >= 2 && (finer(fromX, fromZ, level) || finer(toX, toZ, level));
    const cornerA = id(i, j),
      cornerB = id(i + side, j),
      cornerC = id(i + side, j + side),
      cornerD = id(i, j + side);
    const loop = [cornerA];
    if (two(i, j - 1, i + half, j - 1)) loop.push(id(i + half, j));
    loop.push(cornerB);
    if (two(i + side, j, i + side, j + half)) loop.push(id(i + side, j + half));
    loop.push(cornerC);
    if (two(i, j + side, i + half, j + side)) loop.push(id(i + half, j + side));
    loop.push(cornerD);
    if (two(i - 1, j, i - 1, j + half)) loop.push(id(i, j + half));
    if (loop.length === 4) {
      // the diagonal the surface bends least across
      if (Math.abs(vtx(i, j) - vtx(i + side, j + side)) <= Math.abs(vtx(i + side, j) - vtx(i, j + side)))
        tris.push(cornerA, cornerC, cornerB, cornerA, cornerD, cornerC);
      else tris.push(cornerA, cornerD, cornerB, cornerB, cornerD, cornerC);
    } else if (loop.length === 5) {
      // one finer neighbour: a fan from its midpoint, three faces
      const at = loop.findIndex((vert) => vert !== cornerA && vert !== cornerB && vert !== cornerC && vert !== cornerD);
      for (let k = 1; k < 4; k++) tris.push(loop[at], loop[(at + k) % 5], loop[(at + k + 1) % 5]);
    } else {
      // more: a fan from the leaf's middle
      const e = id(i + half, j + half);
      for (let k = 0; k < loop.length; k++) tris.push(e, loop[(k + 1) % loop.length], loop[k]);
    }
  }
  return { tris, err, leaves: leaves.size };
}

/** The four vertical planes a steep face's texture is laid on, by the face's way across the ground. */
const SIDES = Object.freeze([
  [1, 0],
  [0, 1],
  [ROOT_HALF, ROOT_HALF],
  [ROOT_HALF, -ROOT_HALF],
]);
/** A face turned this far up (its normal's y) or more takes its texture from above. */
export const WOD_MASSIF_TOP_FACE = 0.7;

/**
 * A form's model: the top surface and the skirt under its edge, its texture laid by world position (from above on a
 * gentle face, on the nearest of four vertical planes on a steep one, a repeat a ground tile), its faces over the
 * snowline in the snow. dfMeshToModel's shape, pixel-local metres.
 */
function modelOf(form, vtx, { N: cells, h: step, x0, z0 }, look) {
  const side1 = cells + 1,
    SK1 = side1 * side1,
    SK2 = 2 * SK1;
  const top = form.tris;
  // every face wound up: the lattice's (i, j) is (x, z), and a face points up when (b - a) x (c - a) has +y
  const faces = [];
  for (let k = 0; k < top.length; k += 3) {
    const a = top[k],
      b = top[k + 1],
      third = top[k + 2];
    const aCol = Math.floor(a / side1),
      aRow = a - aCol * side1,
      bCol = Math.floor(b / side1),
      bRow = b - bCol * side1,
      cCol = Math.floor(third / side1),
      cRow = third - cCol * side1;
    const y = (bRow - aRow) * (cCol - aCol) - (bCol - aCol) * (cRow - aRow);
    if (y >= 0) faces.push(a, b, third);
    else faces.push(a, third, b);
  }
  const topCount = faces.length;
  // the rim: an edge no other face shares, and its skirt hung down from it, facing out (edges keyed by the top's own
  // vertex order, small integers)
  const own = new Map();
  const ord = new Int32Array(topCount);
  for (let k = 0; k < topCount; k++) {
    let third = own.get(faces[k]);
    if (third === undefined) own.set(faces[k], (third = own.size));
    ord[k] = third;
  }
  const topVerts = own.size,
    edges = new Set();
  for (let k = 0; k < topCount; k += 3)
    for (let e = 0; e < 3; e++) edges.add(ord[k + e] * topVerts + ord[k + ((e + 1) % 3)]);
  const rim = [];
  for (let k = 0; k < topCount; k += 3) {
    for (let e = 0; e < 3; e++) {
      const from = k + e,
        into = k + ((e + 1) % 3);
      if (!edges.has(ord[into] * topVerts + ord[from])) rim.push(faces[from], faces[into]);
    }
  }
  for (let k = 0; k < rim.length; k += 2) {
    const from = rim[k],
      into = rim[k + 1];
    faces.push(into + SK1, from + SK1, from + SK2, into + SK1, from + SK2, into + SK2);
  }
  // the form's vertices, each once, in the order its faces first name them
  const compact = new Map(),
    ids = [];
  for (let k = 0; k < faces.length; k++) {
    let slotAt = compact.get(faces[k]);
    if (slotAt === undefined) {
      slotAt = ids.length;
      compact.set(faces[k], slotAt);
      ids.push(faces[k]);
    }
    faces[k] = slotAt;
  }
  const vertCount = ids.length,
    pos = new Float64Array(vertCount * 3);
  for (let slotAt = 0; slotAt < vertCount; slotAt++) {
    const vert = ids[slotAt],
      base = vert % SK1,
      i = Math.floor(base / side1),
      j = base - i * side1;
    pos[slotAt * 3] = x0 + i * step;
    pos[slotAt * 3 + 1] = vtx(i, j) - (vert >= SK2 ? WOD_MASSIF.skirt : 0);
    pos[slotAt * 3 + 2] = z0 + j * step;
  }
  // each vertex's normal: its faces' by their areas (the skirt's vertices its own, apart)
  const nrm = new Float64Array(vertCount * 3),
    faceNormal = new Float64Array(faces.length);
  for (let k = 0; k < faces.length; k += 3) {
    const a = faces[k] * 3,
      b = faces[k + 1] * 3,
      third = faces[k + 2] * 3;
    const edgeUx = pos[b] - pos[a],
      edgeUy = pos[b + 1] - pos[a + 1],
      edgeUz = pos[b + 2] - pos[a + 2];
    const edgeVx = pos[third] - pos[a],
      edgeVy = pos[third + 1] - pos[a + 1],
      edgeVz = pos[third + 2] - pos[a + 2];
    const nrmX = edgeUy * edgeVz - edgeUz * edgeVy,
      nrmY = edgeUz * edgeVx - edgeUx * edgeVz,
      nrmZ = edgeUx * edgeVy - edgeUy * edgeVx;
    nrm[a] += nrmX;
    nrm[a + 1] += nrmY;
    nrm[a + 2] += nrmZ;
    nrm[b] += nrmX;
    nrm[b + 1] += nrmY;
    nrm[b + 2] += nrmZ;
    nrm[third] += nrmX;
    nrm[third + 1] += nrmY;
    nrm[third + 2] += nrmZ;
    const len = Math.sqrt(nrmX * nrmX + nrmY * nrmY + nrmZ * nrmZ) || 1;
    faceNormal[k] = nrmX / len;
    faceNormal[k + 1] = nrmY / len;
    faceNormal[k + 2] = nrmZ / len;
  }
  // the texture's plane and the picture, face by face; a vertex for each plane it is laid on
  const tile = WOD_MASSIF.tile;
  const snowOn = look.snowArchive != null && look.snowLine < CAP_NONE;
  const groups = [[], []];
  const verts = [],
    normals = [],
    uvs = [];
  const slot = new Int32Array(vertCount * 5).fill(-1);
  const vertex = (vert, cls) => {
    let made = slot[vert * 5 + cls];
    if (made >= 0) return made;
    const x = pos[vert * 3],
      y = pos[vert * 3 + 1],
      z = pos[vert * 3 + 2];
    const sumX = nrm[vert * 3],
      sumY = nrm[vert * 3 + 1],
      sumZ = nrm[vert * 3 + 2],
      len = Math.sqrt(sumX * sumX + sumY * sumY + sumZ * sumZ) || 1;
    made = verts.length / 3;
    verts.push(x, y, z);
    normals.push(sumX / len, sumY / len, sumZ / len);
    if (cls === 0) uvs.push(x / tile, z / tile);
    else {
      const plane = SIDES[cls - 1];
      uvs.push((plane[1] * x - plane[0] * z) / tile, -y / tile);
    }
    slot[vert * 5 + cls] = made;
    return made;
  };
  for (let k = 0; k < faces.length; k += 3) {
    const faceX = faceNormal[k],
      faceY = faceNormal[k + 1],
      faceZ = faceNormal[k + 2];
    let cls = 0;
    if (faceY < WOD_MASSIF_TOP_FACE) {
      let best = -1;
      for (let plane = 0; plane < 4; plane++) {
        const across = Math.abs(faceX * SIDES[plane][0] + faceZ * SIDES[plane][1]);
        if (across > best) {
          best = across;
          cls = plane + 1;
        }
      }
    }
    const snow =
      snowOn &&
      k < topCount &&
      capShare(
        (pos[faces[k] * 3 + 1] + pos[faces[k + 1] * 3 + 1] + pos[faces[k + 2] * 3 + 1]) / 3 - look.seaY,
        faceY,
        look.snowLine,
      ) >= 0.5;
    groups[snow ? 1 : 0].push(vertex(faces[k], cls), vertex(faces[k + 1], cls), vertex(faces[k + 2], cls));
  }
  const tex = [look.rock, snowOn ? [look.snowArchive, WOD_MASSIF_SNOW_RECORD] : null];
  const indices = new Uint32Array(groups[0].length + groups[1].length);
  const subMeshes = [];
  let offset = 0;
  for (let group = 0; group < 2; group++) {
    if (!groups[group].length || !tex[group]) continue;
    indices.set(groups[group], offset);
    subMeshes.push({
      textureArchive: tex[group][0],
      textureRecord: tex[group][1],
      startIndex: offset,
      primitiveCount: groups[group].length / 3,
    });
    offset += groups[group].length;
  }
  return {
    positions: new Float32Array(verts),
    normals: new Float32Array(normals),
    uvs: new Float32Array(uvs),
    indices,
    subMeshes,
    doors: [],
  };
}

/** A form's collision surface: its top alone, one vertex a lattice point, every face wound up. */
function solidOf(form, vtx, { N: cells, h: step, x0, z0 }) {
  const side1 = cells + 1;
  const slot = new Map(),
    verts = [],
    out = [];
  const put = (vert) => {
    let made = slot.get(vert);
    if (made === undefined) {
      const i = Math.floor(vert / side1),
        j = vert - i * side1;
      made = verts.length / 3;
      verts.push(x0 + i * step, vtx(i, j), z0 + j * step);
      slot.set(vert, made);
    }
    out.push(made);
  };
  const tris = form.tris;
  for (let k = 0; k < tris.length; k += 3) {
    const a = tris[k],
      b = tris[k + 1],
      third = tris[k + 2];
    const aCol = Math.floor(a / side1),
      aRow = a - aCol * side1,
      bCol = Math.floor(b / side1),
      bRow = b - bCol * side1,
      cCol = Math.floor(third / side1),
      cRow = third - cCol * side1;
    put(a);
    if ((bRow - aRow) * (cCol - aCol) - (bCol - aCol) * (cRow - aRow) >= 0) {
      put(b);
      put(third);
    } else {
      put(third);
      put(b);
    }
  }
  return { positions: new Float32Array(verts), indices: new Uint32Array(out) };
}

/**
 * The massif as boxes, row by row of the skyline's grid (pixel-local [x0, y0, z0, x1, y1, z1]): the woods and the flora
 * keep out of them and Mining's veins stand at their feet (terrainNature.js insideRocks, scenes/mineHost.js).
 */
function rockBoxes(Fat, vtx, groundAt, { h: step, x0, z0, N: cells }, k) {
  const out = [];
  for (let j = 0; j + k <= cells; j += k) {
    let run = null;
    const flush = () => {
      if (run) out.push([run.x0, run.y0, z0 + j * step, run.x1, run.y1, z0 + (j + k) * step]);
      run = null;
    };
    for (let i = 0; i + k <= cells; i += k) {
      const midX = x0 + (i + k / 2) * step,
        midZ = z0 + (j + k / 2) * step;
      if (Fat(midX, midZ) >= -step) {
        flush();
        continue;
      }
      const top = Math.max(vtx(i, j), vtx(i + k, j), vtx(i, j + k), vtx(i + k, j + k));
      const floor = groundAt(midX, midZ);
      if (!run) run = { x0: x0 + i * step, x1: x0 + (i + k) * step, y0: floor, y1: top };
      else {
        run.x1 = x0 + (i + k) * step;
        if (floor < run.y0) run.y0 = floor;
        if (top > run.y1) run.y1 = top;
      }
    }
    flush();
  }
  return out;
}
