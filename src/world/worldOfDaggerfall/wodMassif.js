// @ts-check
// ═══════════════════════════════════════════════════════════════════
// WOD-MASSIF - WORLD OF DAGGERFALL'S MOUNTAIN, ONE MASSIF AN INSTANCE.
//
// The mod's Mountains layouts (vendor/world-of-daggerfall/LocationPrefab/WOD_Mountain_*.txt) stand 8 to 36 ARCH3D
// pebbles stretched 200 to 5,800 times into faceted spires up to 1.4 km tall. This module builds one procedural mesh in
// their place: a rock massif whose footprint is the pebbles' union seen from above, its height held to the landforms'
// own mountains, its flanks cut by spurs, crags, strata ledges and a talus apron, its foot sunk into the ground it
// stands on. Pure: the pieces, the ground and a seed in, the models out.
//
// THE SHAPE. Each piece's part over the site's level is a convex outline; their union, as a signed distance on an 8 m
// lattice (an exact distance transform), is the footprint. The pieces' tops, rasterised and blurred, say where the
// spires stood tallest: the summit stands there. Height is a smoothstep of the depth inside the outline (a concave foot,
// a rounded top), never more than a third of the footprint's narrowest width or the landforms' tallest peak. Every term
// is deterministic hash noise and the arithmetic is sums, products, quotients and Math.sqrt alone - it decides collision.
//
// THE MESH. A restricted quadtree on the lattice, refined where the surface departs from its leaves most, to a triangle
// budget: near, a collision form and a far form, all one surface. Every edge is shared by two triangles but the skirt's
// lowest ring, which hangs a skirt's depth under a foot that stands under the ground itself.
// ═══════════════════════════════════════════════════════════════════
import { LANDFORM_DIALS } from '../landforms.js';
import { STREAMING_TERRAIN_SCALE } from '../terrain/terrainSampler.js';
import { capShare, CAP_NONE } from '../peaks/snowcap.js';

/** The landforms' tallest mountain over its hills (LANDFORM8, MOUNTAINS-SHARP: 320 kernel units), in metres. */
export const WOD_MASSIF_TOP_M = LANDFORM_DIALS.lands.mountain.peaks.high * STREAMING_TERRAIN_SCALE;

/**
 * THE DIALS (metres unless named).
 *  - `top`, `widthShare`: the tallest summit stands at most `top` and at most `widthShare` of the footprint's narrowest width.
 *  - `hugeScale`: a piece stretched past this on an axis is left out (01r1's object 2, scaled by a million, never seen).
 *  - `lattice`: the finest step; `fieldStep`: the outline's grid in lattice steps (the skyline's is twice it);
 *    `groundStep`: the ground's grid inside; `maxLeaf`: the widest leaf; `roundSteps`: the outline grid's steps the
 *    depth is blurred over deep inside (a rounded massif, its medial axis no crease).
 *  - `sink`: how far under the ground the foot stands, eased to over `sinkRun` past the outline (no crease for the
 *    mesh to chase); `skirt`: how far the skirt hangs under the foot.
 *  - `footBand`: inside the outline this far the ground is read at every vertex; deeper, off the ground grid.
 *  - `near`: the drawn form's triangle budget, the departure (metres, across the surface) it refines to at best, and
 *    its widest leaf over the foot. `collide`, `far`: the near form coarsened to `tris`, no merge departing from it by
 *    more than `tol`.
 *  - `tile`: one texture repeat, the terrain's ground tile (64 texels on 6.4 m).
 *  - `lodPerM`: the far form stands where its error is under two screen pixels (1080 rows over a 60 degree view: a
 *    metre's error under two pixels past 515 m); held to `lodMin`..`lodMax` past the massif's reach.
 *  - `macro`: the share of the cap the smooth shape stands to; the detail stands on it.
 */
export const WOD_MASSIF = Object.freeze({
  top: WOD_MASSIF_TOP_M,
  widthShare: 1 / 3,
  hugeScale: 1e5,
  lattice: 8,
  fieldStep: 2,
  groundStep: 8,
  maxLeaf: 128,
  roundSteps: 3,
  sink: 3,
  sinkRun: 24,
  skirt: 40,
  footBand: 32,
  near: Object.freeze({ tris: 9000, tol: 0.5, foot: 64 }),
  collide: Object.freeze({ tris: 4500, tol: 1.5, foot: 128 }),
  far: Object.freeze({ tris: 2600, tol: 10, foot: 128 }),
  tile: 6.4,
  lodPerM: 515,
  lodMin: 900,
  lodMax: 2600,
  macro: 0.86,
});

/** The rock: TEXTURE.302's stone (DFU's ground set, base record 3), which the pixel's climate table swaps by ApplyClimate
 *  to its own set and season. The snow: a winter set's ground (record 2). */
export const WOD_MASSIF_ROCK = Object.freeze([302, 3]);
export const WOD_MASSIF_SNOW_RECORD = 2;

// ── deterministic noise ───────────────────────────────────────────────

/** A 32-bit hash of three lattice coordinates and a seed (integer ops only). */
function hash3(x, y, z, s) {
  let h = (Math.imul(x | 0, 374761393) + Math.imul(y | 0, 668265263) + Math.imul(z | 0, 1274126177) + Math.imul(s | 0, 1442695041)) | 0;
  h = Math.imul(h ^ (h >>> 13), 1274126177);
  h = Math.imul(h ^ (h >>> 16), 2246822519);
  return (h ^ (h >>> 15)) >>> 0;
}
const fade = (t) => t * t * t * (t * (t * 6 - 15) + 10);
const G3 = [1, 1, 0, -1, 1, 0, 1, -1, 0, -1, -1, 0, 1, 0, 1, -1, 0, 1, 1, 0, -1, -1, 0, -1, 0, 1, 1, 0, -1, 1, 0, 1, -1, 0, -1, -1];
const R = Math.SQRT1_2;
const G2 = [1, 0, -1, 0, 0, 1, 0, -1, R, R, -R, R, R, -R, -R, -R];
const g3 = (ix, iy, iz, s, dx, dy, dz) => {
  const k = (hash3(ix, iy, iz, s) % 12) * 3;
  return G3[k] * dx + G3[k + 1] * dy + G3[k + 2] * dz;
};
const g2 = (ix, iy, s, dx, dy) => {
  const k = (hash3(ix, iy, 0x5bd1, s) & 7) * 2;
  return G2[k] * dx + G2[k + 1] * dy;
};

/** Gradient noise in three dimensions, about -1..1. */
export function noise3(x, y, z, s) {
  const xi = Math.floor(x), yi = Math.floor(y), zi = Math.floor(z);
  const xf = x - xi, yf = y - yi, zf = z - zi;
  const u = fade(xf), v = fade(yf), w = fade(zf);
  const a = g3(xi, yi, zi, s, xf, yf, zf), b = g3(xi + 1, yi, zi, s, xf - 1, yf, zf);
  const c = g3(xi, yi + 1, zi, s, xf, yf - 1, zf), d = g3(xi + 1, yi + 1, zi, s, xf - 1, yf - 1, zf);
  const e = g3(xi, yi, zi + 1, s, xf, yf, zf - 1), f = g3(xi + 1, yi, zi + 1, s, xf - 1, yf, zf - 1);
  const p = g3(xi, yi + 1, zi + 1, s, xf, yf - 1, zf - 1), q = g3(xi + 1, yi + 1, zi + 1, s, xf - 1, yf - 1, zf - 1);
  const x1 = a + u * (b - a), x2 = c + u * (d - c), x3 = e + u * (f - e), x4 = p + u * (q - p);
  const y1 = x1 + v * (x2 - x1), y2 = x3 + v * (x4 - x3);
  return y1 + w * (y2 - y1);
}

/** Gradient noise in two dimensions, about -1..1. */
export function noise2(x, y, s) {
  const xi = Math.floor(x), yi = Math.floor(y);
  const xf = x - xi, yf = y - yi;
  const u = fade(xf), v = fade(yf);
  const a = g2(xi, yi, s, xf, yf), b = g2(xi + 1, yi, s, xf - 1, yf), c = g2(xi, yi + 1, s, xf, yf - 1), d = g2(xi + 1, yi + 1, s, xf - 1, yf - 1);
  const x1 = a + u * (b - a), x2 = c + u * (d - c);
  return 1.4142135623730951 * (x1 + v * (x2 - x1));
}

const clamp01 = (t) => (t <= 0 ? 0 : t >= 1 ? 1 : t);
const smooth = (a, b, v) => {
  const t = clamp01((v - a) / (b - a));
  return t * t * (3 - 2 * t);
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
  const xx = x * x, yy = y * y, zz = z * z, xy = x * y, xz = x * z, yz = y * z, wx = w * x, wy = w * y, wz = w * z;
  const sx = scale.x, sy = scale.y, sz = scale.z;
  // prettier-ignore
  return [
    (1 - 2 * (yy + zz)) * sx, 2 * (xy + wz) * sx, 2 * (xz - wy) * sx, 0,
    2 * (xy - wz) * sy, (1 - 2 * (xx + zz)) * sy, 2 * (yz + wx) * sy, 0,
    2 * (xz + wy) * sz, 2 * (yz - wx) * sz, (1 - 2 * (xx + yy)) * sz, 0,
    pos[0], pos[1], pos[2], 1,
  ];
}

/** Whether a piece's matrix stretches past `hugeScale` on an axis - the layout's lost object. */
export function hugePiece(m, huge = WOD_MASSIF.hugeScale) {
  const c = (k) => m[k] * m[k] + m[k + 1] * m[k + 1] + m[k + 2] * m[k + 2];
  return Math.max(c(0), c(4), c(8)) > huge * huge;
}

/** The convex hull of 2-D points (x, z pairs), counter-clockwise from above (+y), by the monotone chain. */
export function convexHull(pts) {
  const p = pts.slice().sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  if (p.length < 3) return p;
  const cross = (o, a, b) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const lower = [], upper = [];
  for (const q of p) {
    while (lower.length >= 2 && cross(lower[lower.length - 2], lower[lower.length - 1], q) <= 0) lower.pop();
    lower.push(q);
  }
  for (let i = p.length - 1; i >= 0; i--) {
    const q = p[i];
    while (upper.length >= 2 && cross(upper[upper.length - 2], upper[upper.length - 1], q) <= 0) upper.pop();
    upper.push(q);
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
  for (const pc of pieces) {
    const m = pc.matrix;
    if (hugePiece(m)) continue;
    const P = pc.positions, n = Math.floor(P.length / 3);
    const w = new Float64Array(n * 3);
    for (let i = 0; i < n; i++) {
      const x = P[i * 3], y = P[i * 3 + 1], z = P[i * 3 + 2];
      w[i * 3] = m[0] * x + m[4] * y + m[8] * z + m[12];
      w[i * 3 + 1] = m[1] * x + m[5] * y + m[9] * z + m[13];
      w[i * 3 + 2] = m[2] * x + m[6] * y + m[10] * z + m[14];
    }
    const pts = [];
    let top = -Infinity;
    for (let i = 0; i < n; i++) {
      if (w[i * 3 + 1] < base) continue;
      pts.push([w[i * 3], w[i * 3 + 2]]);
      if (w[i * 3 + 1] > top) top = w[i * 3 + 1];
    }
    const I = pc.indices;
    for (let t = 0; t + 2 < I.length; t += 3) {
      for (let e = 0; e < 3; e++) {
        const a = I[t + e], b = I[t + ((e + 1) % 3)];
        const ya = w[a * 3 + 1] - base, yb = w[b * 3 + 1] - base;
        if (ya >= 0 === yb >= 0) continue;
        const f = ya / (ya - yb);
        pts.push([w[a * 3] + (w[b * 3] - w[a * 3]) * f, w[a * 3 + 2] + (w[b * 3 + 2] - w[a * 3 + 2]) * f]);
      }
    }
    if (pts.length < 3) continue;
    const hull = convexHull(pts);
    if (hull.length < 3) continue;
    out.push({ hull, top: top - base, world: w, indices: I });
  }
  return out;
}

// ── the fields ────────────────────────────────────────────────────────

/** Felzenszwalb's exact squared distance transform of one line (`f` +Infinity where far), into `d`. */
function edt1(f, n, d, v, z) {
  let k = -1;
  for (let q = 0; q < n; q++) {
    if (f[q] === Infinity) continue;
    if (k < 0) {
      k = 0;
      v[0] = q;
      z[0] = -Infinity;
      z[1] = Infinity;
      continue;
    }
    let s = (f[q] + q * q - (f[v[k]] + v[k] * v[k])) / (2 * q - 2 * v[k]);
    while (s <= z[k]) {
      k--;
      s = (f[q] + q * q - (f[v[k]] + v[k] * v[k])) / (2 * q - 2 * v[k]);
    }
    k++;
    v[k] = q;
    z[k] = s;
    z[k + 1] = Infinity;
  }
  if (k < 0) {
    for (let q = 0; q < n; q++) d[q] = Infinity;
    return;
  }
  k = 0;
  for (let q = 0; q < n; q++) {
    while (z[k + 1] < q) k++;
    d[q] = (q - v[k]) * (q - v[k]) + f[v[k]];
  }
}

/** The squared distance (in nodes) from every node of an nx x nz grid to the nearest node where `seed` is set. */
function edt2(seed, nx, nz) {
  const out = new Float64Array(nx * nz);
  const len = Math.max(nx, nz);
  const f = new Float64Array(len), d = new Float64Array(len), v = new Int32Array(len), z = new Float64Array(len + 1);
  for (let j = 0; j < nz; j++) {
    for (let i = 0; i < nx; i++) f[i] = seed[j * nx + i] ? 0 : Infinity;
    edt1(f, nx, d, v, z);
    for (let i = 0; i < nx; i++) out[j * nx + i] = d[i];
  }
  for (let i = 0; i < nx; i++) {
    for (let j = 0; j < nz; j++) f[j] = out[j * nx + i];
    edt1(f, nz, d, v, z);
    for (let j = 0; j < nz; j++) out[j * nx + i] = d[j];
  }
  return out;
}

/** A field on a grid of `step` metres from (x0, z0), read bilinearly; `outside` past its edge. */
function gridField(values, nx, nz, x0, z0, step, outside) {
  return (x, z) => {
    const gx = (x - x0) / step, gz = (z - z0) / step;
    if (!(gx >= 0 && gz >= 0 && gx <= nx - 1 && gz <= nz - 1)) return outside;
    const i = Math.min(nx - 2, Math.floor(gx)), j = Math.min(nz - 2, Math.floor(gz));
    const u = gx - i, v = gz - j, o = j * nx + i;
    const a = values[o], b = values[o + 1], c = values[o + nx], d = values[o + nx + 1];
    return a + u * (b - a) + v * (c - a) + u * v * (a - b - c + d);
  };
}

/** Whether (x, z) lies in a counter-clockwise convex polygon. */
function inHull(h, x, z) {
  for (let k = 0; k < h.length; k++) {
    const a = h[k], b = h[(k + 1) % h.length];
    if ((b[0] - a[0]) * (z - a[1]) - (b[1] - a[1]) * (x - a[0]) < 0) return false;
  }
  return true;
}

/** A separable box blur of radius `r` over an nx x nz grid, in place. */
function blur(a, nx, nz, r) {
  const tmp = new Float64Array(Math.max(nx, nz));
  const n = 2 * r + 1;
  for (let j = 0; j < nz; j++) {
    let s = 0;
    for (let i = -r; i <= r; i++) s += a[j * nx + Math.max(0, Math.min(nx - 1, i))];
    for (let i = 0; i < nx; i++) {
      tmp[i] = s / n;
      s += a[j * nx + Math.min(nx - 1, i + r + 1)] - a[j * nx + Math.max(0, i - r)];
    }
    for (let i = 0; i < nx; i++) a[j * nx + i] = tmp[i];
  }
  for (let i = 0; i < nx; i++) {
    let s = 0;
    for (let j = -r; j <= r; j++) s += a[Math.max(0, Math.min(nz - 1, j)) * nx + i];
    for (let j = 0; j < nz; j++) {
      tmp[j] = s / n;
      s += a[Math.min(nz - 1, j + r + 1) * nx + i] - a[Math.max(0, j - r) * nx + i];
    }
    for (let j = 0; j < nz; j++) a[j * nx + i] = tmp[j];
  }
}

// ── the massif ────────────────────────────────────────────────────────

/**
 * @typedef {{ pieces: Array<{positions: ArrayLike<number>, indices: ArrayLike<number>, matrix: ArrayLike<number>}>,
 *   ground: (x: number, z: number) => number, base: number, seed: number,
 *   snowLine?: number, seaY?: number, snowArchive?: ?number, rock?: readonly number[] }} MassifJob
 */

/**
 * The massif as steps: a generator that yields between its parts (the host breathes there) and returns the massif, or
 * null where no piece stands over the level.
 * @param {MassifJob} job
 */
export function* massifSteps(job) {
  const D = WOD_MASSIF, h = D.lattice;
  const outlines = massifOutlines(job.pieces, job.base);
  if (!outlines.length) return null;
  yield;
  // the footprint's box, with room for the foot and the quadtree's leaves round it; its narrowest width of four ways
  let bx0 = Infinity, bz0 = Infinity, bx1 = -Infinity, bz1 = -Infinity;
  let a0 = Infinity, a1 = -Infinity, b0 = Infinity, b1 = -Infinity;
  for (const o of outlines) {
    for (const [x, z] of o.hull) {
      if (x < bx0) bx0 = x;
      if (x > bx1) bx1 = x;
      if (z < bz0) bz0 = z;
      if (z > bz1) bz1 = z;
      const a = (x + z) * R, b = (x - z) * R;
      if (a < a0) a0 = a;
      if (a > a1) a1 = a;
      if (b < b0) b0 = b;
      if (b > b1) b1 = b;
    }
  }
  const widthM = Math.min(bx1 - bx0, bz1 - bz0, a1 - a0, b1 - b0);
  const capM = Math.min(D.top, widthM * D.widthShare);
  const pad = 2 * D.maxLeaf;
  const x0 = Math.floor((bx0 - pad) / D.maxLeaf) * D.maxLeaf, z0 = Math.floor((bz0 - pad) / D.maxLeaf) * D.maxLeaf;
  const span = Math.max(bx1 + pad - x0, bz1 + pad - z0);
  let levels = 0;
  while (h * (1 << levels) < span) levels++;
  const N = 1 << levels, W1 = N + 1;

  // THE OUTLINE: inside where a piece's outline holds the node, a signed distance either way (negative inside)
  const fh = D.fieldStep * h, nx = Math.ceil((bx1 + pad - x0) / fh) + 1, nz = Math.ceil((bz1 + pad - z0) / fh) + 1;
  const inside = new Uint8Array(nx * nz);
  for (const o of outlines) {
    let hx0 = Infinity, hz0 = Infinity, hx1 = -Infinity, hz1 = -Infinity;
    for (const [x, z] of o.hull) {
      if (x < hx0) hx0 = x;
      if (x > hx1) hx1 = x;
      if (z < hz0) hz0 = z;
      if (z > hz1) hz1 = z;
    }
    const i0 = Math.max(0, Math.ceil((hx0 - x0) / fh)), i1 = Math.min(nx - 1, Math.floor((hx1 - x0) / fh));
    const j0 = Math.max(0, Math.ceil((hz0 - z0) / fh)), j1 = Math.min(nz - 1, Math.floor((hz1 - z0) / fh));
    for (let j = j0; j <= j1; j++) for (let i = i0; i <= i1; i++) if (!inside[j * nx + i] && inHull(o.hull, x0 + i * fh, z0 + j * fh)) inside[j * nx + i] = 1;
  }
  const outside = new Uint8Array(nx * nz);
  for (let k = 0; k < outside.length; k++) outside[k] = inside[k] ? 0 : 1;
  const toIn = edt2(inside, nx, nz);
  yield;
  const toOut = edt2(outside, nx, nz);
  const F = new Float64Array(nx * nz);
  let dmax = 0;
  for (let k = 0; k < F.length; k++) {
    F[k] = inside[k] ? -(Math.sqrt(toOut[k]) - 0.5) * fh : (Math.sqrt(toIn[k]) - 0.5) * fh;
    if (-F[k] > dmax) dmax = -F[k];
  }
  if (!(dmax > fh)) return null;
  // deep inside, the distance blurred: the medial axis's creases rounded, the outline left exact
  const Fb = Float64Array.from(F);
  yield;
  blur(Fb, nx, nz, D.roundSteps);
  blur(Fb, nx, nz, D.roundSteps);
  for (let k = 0; k < F.length; k++) if (F[k] < 0) F[k] += smooth(-2 * fh, -6 * fh, F[k]) * (Fb[k] - F[k]);
  const Fat = gridField(F, nx, nz, x0, z0, fh, 1e6);
  yield;

  // THE LAYOUT'S SKYLINE: the pieces' tops over the level on a coarser grid, blurred - where the spires stood tallest
  const ls = 2 * fh, lnx = Math.ceil((nx - 1) / 2) + 1, lnz = Math.ceil((nz - 1) / 2) + 1;
  const L = new Float64Array(lnx * lnz);
  for (const o of outlines) {
    const w = o.world, I = o.indices;
    for (let t = 0; t + 2 < I.length; t += 3) {
      const a = I[t] * 3, b = I[t + 1] * 3, c = I[t + 2] * 3;
      const ax = w[a], az = w[a + 2], bx = w[b], bz = w[b + 2], cx = w[c], cz = w[c + 2];
      const det = (bx - ax) * (cz - az) - (cx - ax) * (bz - az);
      if (!(Math.abs(det) > 1e-6)) continue;
      const i0 = Math.max(0, Math.ceil((Math.min(ax, bx, cx) - x0) / ls)), i1 = Math.min(lnx - 1, Math.floor((Math.max(ax, bx, cx) - x0) / ls));
      const j0 = Math.max(0, Math.ceil((Math.min(az, bz, cz) - z0) / ls)), j1 = Math.min(lnz - 1, Math.floor((Math.max(az, bz, cz) - z0) / ls));
      for (let j = j0; j <= j1; j++) {
        const pz = z0 + j * ls;
        for (let i = i0; i <= i1; i++) {
          const px = x0 + i * ls;
          const l1 = ((bx - px) * (cz - pz) - (cx - px) * (bz - pz)) / det, l2 = ((cx - px) * (az - pz) - (ax - px) * (cz - pz)) / det, l3 = 1 - l1 - l2;
          if (l1 < 0 || l2 < 0 || l3 < 0) continue;
          const y = l1 * w[a + 1] + l2 * w[b + 1] + l3 * w[c + 1] - job.base;
          if (y > L[j * lnx + i]) L[j * lnx + i] = y;
        }
      }
    }
  }
  const radius = Math.max(1, Math.round((0.08 * widthM) / ls));
  blur(L, lnx, lnz, radius);
  blur(L, lnx, lnz, radius);
  let lmax = 0;
  for (let j = 0; j < lnz; j++) for (let i = 0; i < lnx; i++) if (Fat(x0 + i * ls, z0 + j * ls) < 0 && L[j * lnx + i] > lmax) lmax = L[j * lnx + i];
  for (let k = 0; k < L.length; k++) L[k] = lmax > 0 ? L[k] / lmax : 1;
  const Lat = gridField(L, lnx, lnz, x0, z0, ls, 0);

  // THE MACRO SHAPE: a smoothstep of the depth (talus-concave at the foot, rounded at the top) by the skyline
  const SKY = 0.35;
  const shape = (x, z) => {
    const f = Fat(x, z);
    if (f >= 0) return 0;
    return smooth(0, 1, -f / dmax) * (SKY + (1 - SKY) * Lat(x, z));
  };
  const S = new Float64Array(lnx * lnz);
  let pmax = 0;
  for (let j = 0; j < lnz; j++) for (let i = 0; i < lnx; i++) {
    const v = shape(x0 + i * ls, z0 + j * ls);
    S[j * lnx + i] = v;
    if (v > pmax) pmax = v;
  }
  if (!(pmax > 0)) return null;
  const amp = (D.macro * capM) / pmax;
  const macro = (x, z) => amp * shape(x, z);
  // the summits the spurs fall from: the shape's highest local tops, a quarter of the width apart
  const tops = [];
  for (let j = 1; j < lnz - 1; j++) {
    for (let i = 1; i < lnx - 1; i++) {
      const v = S[j * lnx + i];
      if (v < 0.5 * pmax) continue;
      let peak = true;
      for (let dj = -1; dj <= 1 && peak; dj++) for (let di = -1; di <= 1; di++) if ((di || dj) && S[(j + dj) * lnx + i + di] > v) peak = false;
      if (peak) tops.push({ x: x0 + i * ls, z: z0 + j * ls, v });
    }
  }
  tops.sort((a, b) => b.v - a.v || a.x - b.x || a.z - b.z);
  const summits = [];
  for (const t of tops) {
    if (summits.length >= 3) break;
    if (summits.every((s) => (s.x - t.x) * (s.x - t.x) + (s.z - t.z) * (s.z - t.z) > 0.0625 * widthM * widthM)) summits.push(t);
  }
  yield;

  // THE GROUND: on a coarse grid inside, read at every vertex within the foot band. A node is read only where the
  // grid's bilinear can reach inside the band's deep side (deeper ground is the grid's, shallower the vertex's own).
  const gs = D.groundStep * h, gnx = Math.ceil(N / D.groundStep) + 1, gnz = gnx;
  const Gg = new Float64Array(gnx * gnz);
  for (let j = 0; j < gnz; j++) {
    for (let i = 0; i < gnx; i++) if (Fat(x0 + i * gs, z0 + j * gs) < 1.5 * gs) Gg[j * gnx + i] = job.ground(x0 + i * gs, z0 + j * gs);
    if (j % 16 === 15) yield;
  }
  const Gat = gridField(Gg, gnx, gnz, x0, z0, gs, 0);
  yield;

  const seed = job.seed | 0;
  const strataM = Math.max(20, 0.14 * capM), dipX = noise2(0.37, 0.71, seed) * 0.04, dipZ = noise2(0.91, 0.13, seed) * 0.04;
  const spurR = 0.35 * widthM, fall2 = 0.01 * widthM * widthM, summitFade = 0.12 * widthM;
  /** The massif's height over the ground at (x, z): negative past the outline. */
  const relief = (x, z) => {
    const f = Fat(x, z);
    if (f >= 0) return -D.sink * smooth(0, D.sinkRun, f); // past the outline the foot eases under the ground
    const m0 = macro(x, z), t = clamp01(-f / dmax), up = m0 / capM;
    // SPURS down the fall line: ridges radiating from each summit, where the noise round it crosses zero
    let spur = 0, wsum = 0;
    for (let k = 0; k < summits.length; k++) {
      const s = summits[k], dx = x - s.x, dz = z - s.z, r2 = dx * dx + dz * dz, rr = Math.sqrt(r2) + 1e-9;
      const ridge = crest(noise3((dx / rr) * 1.7, (dz / rr) * 1.7, rr / spurR + k * 7.31, seed + k * 101), 0.12);
      const wk = 1 / (r2 + fall2);
      spur += wk * (ridge * ridge - 0.42) * smooth(0, summitFade, rr);
      wsum += wk;
    }
    if (wsum > 0) spur = (spur / wsum) * 0.24 * m0 * smooth(0, 0.3, t) * (1 - 0.6 * smooth(0.75, 1, t));
    // CRAGS: a ridged roughness that grows with height
    const c1 = crest(noise2(x / 96, z / 96, seed + 7), 0.15);
    const crag = (c1 * c1 - 0.45) * 0.06 * capM * smooth(0.25, 0.75, up);
    let m = m0 + spur + crag;
    // STRATA LEDGES: the height terraced on gently dipping beds, where the flank is steep and the beds show
    const g = 8;
    const sx = (macro(x + g, z) - macro(x - g, z)) / (2 * g), sz = (macro(x, z + g) - macro(x, z - g)) / (2 * g);
    const slope = Math.sqrt(sx * sx + sz * sz);
    const show = smooth(0.3, 0.8, slope) * smooth(-0.25, 0.35, noise2(x / 300, z / 300, seed + 13)) * smooth(0.1, 0.3, t);
    if (show > 0) {
      const bed = (m + dipX * x + dipZ * z) / strataM, k = Math.floor(bed), fr = bed - k;
      m += show * 0.65 * (k + smooth(0.4, 1, fr) - bed) * strataM;
    }
    // TALUS: boulders heaped at the foot; a little roll over all
    const lump = noise2(x / 44, z / 44, seed + 17);
    m += (lump > 0 ? lump : 0) * 0.014 * capM * smooth(0, 0.035, t) * (1 - smooth(0.06, 0.18, t));
    m += noise2(x / 130, z / 130, seed + 19) * 0.015 * capM * smooth(0, 0.08, t);
    if (m < -D.sink) m = -D.sink;
    // held under the cap: past 90 % of it the height eases toward it and never reaches it
    const u = m / capM;
    if (u > 0.9) {
      const s = (u - 0.9) / 0.1;
      m = capM * (0.9 + 0.1 * (s / (1 + s)));
    }
    return m;
  };
  /** The ground the massif stands on at (x, z): the grid's deep inside, the vertex's own near and past the foot. */
  const groundAt = (x, z) => {
    const f = Fat(x, z), wb = smooth(-D.footBand, -D.footBand / 2, f);
    if (wb <= 0) return Gat(x, z);
    const gv = job.ground(x, z);
    if (wb >= 1) return gv;
    const gg = Gat(x, z);
    return gg + wb * (gv - gg);
  };

  // THE LATTICE the forms share: a vertex's height read once
  const memo = new Float64Array(W1 * W1).fill(NaN);
  let summitM = 0;
  const vtx = (i, j) => {
    const key = i * W1 + j;
    let v = memo[key];
    if (v !== v) {
      const x = x0 + i * h, z = z0 + j * h, m = relief(x, z);
      if (m > summitM) summitM = m;
      v = groundAt(x, z) + m;
      memo[key] = v;
    }
    return v;
  };
  const tree = { vtx, rel: (i, j) => Fat(x0 + i * h, z0 + j * h), N, h, maxLeaf: D.maxLeaf, fin: D.sinkRun + 1, footLo: -D.footBand };
  const frame = { N, h, x0, z0 };
  yield;
  // the near form refined to its budget; the collision and far forms are it, coarsened within their tolerance of it
  const refined = yield* refine(tree, D.near);
  const forms = {};
  for (const name of ['near', 'collide', 'far']) {
    const leaves = name === 'near' ? refined.leaves : coarsen(tree, refined, D[name]);
    yield* balance(tree, leaves, refined.startLevel);
    forms[name] = triangulate(tree, leaves);
    yield;
  }
  const look = { snowLine: job.snowLine ?? CAP_NONE, seaY: job.seaY ?? 0, snowArchive: job.snowArchive ?? null, rock: job.rock ?? WOD_MASSIF_ROCK };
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
  const ex = box[3] - box[0], ey = box[4] - box[1], ez = box[5] - box[2];
  const reach = Math.sqrt(ex * ex + ey * ey + ez * ez) / 2;
  const lodM = Math.max(D.lodMin, Math.min(D.lodMax, D.lodPerM * forms.far.err));
  return {
    near,
    far,
    collide,
    box,
    centre,
    reach,
    lodM,
    rocks: rockBoxes(Fat, vtx, groundAt, frame, 2 * D.fieldStep),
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
  };
}

/** The massif built at once (a test's, or a host that need not breathe). @param {MassifJob} job */
export function buildMassif(job) {
  const s = massifSteps(job);
  let r = s.next();
  while (!r.done) r = s.next();
  return r.value;
}

// ── the forms ─────────────────────────────────────────────────────────

/** A leaf's faces, on the average of a refined massif (two, or three to eight where a finer neighbour meets it). */
const LEAF_TRIS = 2.7;
const keyOf = (l, i, j) => l * 1e14 + i * 1e7 + j;

/** A quadtree node at level `l` and lattice corner (i, j), or null where none of it stands within `fin` of the outline;
 *  `err` its departure from the surface measured across it, `foot` whether it reaches over the foot band. */
function nodeOf(T, l, i, j) {
  const s = T.N >> l, c = s >= 2 ? T.rel(i + s / 2, j + s / 2) : (T.rel(i, j) + T.rel(i + 1, j + 1)) / 2;
  const reach = s * T.h * 1.07; // half a diagonal and a margin: the bilinear distance is near 1-Lipschitz
  if (!(c - reach < T.fin)) return null;
  return { l, i, j, s, key: keyOf(l, i, j), err: errOf(T, i, j, s, null), foot: c + reach > T.footLo, kids: null, acc: 0 };
}

/** How far the leaf at (i, j) of side `s` departs from the surface - or, given `kids`' errors, from the form under it -
 *  at its middle and its edges' middles, measured across its own slope. */
function errOf(T, i, j, s, kidsAcc) {
  if (s < 2) return 0;
  const v = T.vtx, a = v(i, j), b = v(i + s, j), c = v(i, j + s), d = v(i + s, j + s), m = s / 2, side = s * T.h;
  const gx = (b - a + d - c) / (2 * side), gz = (c - a + d - b) / (2 * side);
  let e = Math.abs(v(i + m, j + m) - (a + b + c + d) / 4);
  e = Math.max(e, Math.abs(v(i + m, j) - (a + b) / 2), Math.abs(v(i, j + m) - (a + c) / 2));
  e = Math.max(e, Math.abs(v(i + s, j + m) - (b + d) / 2), Math.abs(v(i + m, j + s) - (c + d) / 2));
  return e / Math.sqrt(1 + gx * gx + gz * gz) + (kidsAcc ?? 0);
}

/**
 * The near form: a quadtree over the lattice from leaves of `maxLeaf`, the leaf departing furthest from the surface split
 * first, to `budget.tris`; over the foot band no leaf wider than `budget.foot`. Answers the tree's roots, its leaves and
 * the level it starts at.
 */
function* refine(T, budget) {
  const { N, h } = T;
  let startLevel = 0;
  while ((N >> startLevel) * h > T.maxLeaf) startLevel++;
  const s0 = N >> startLevel, footLeaf = Math.max(1, Math.round(budget.foot / h));
  const leaves = new Map(), roots = [];
  const heap = [];
  const pri = (n) => (n.s > footLeaf && n.foot ? Infinity : n.err);
  const better = (a, b) => (a.pri !== b.pri ? a.pri > b.pri : a.key < b.key);
  const push = (n) => {
    n.pri = pri(n);
    heap.push(n);
    let k = heap.length - 1;
    while (k > 0) {
      const p = (k - 1) >> 1;
      if (!better(heap[k], heap[p])) break;
      const t = heap[k];
      heap[k] = heap[p];
      heap[p] = t;
      k = p;
    }
  };
  const pop = () => {
    const top = heap[0], last = heap.pop();
    if (heap.length) {
      heap[0] = last;
      let k = 0;
      for (;;) {
        const l = 2 * k + 1, r = l + 1;
        let b = k;
        if (l < heap.length && better(heap[l], heap[b])) b = l;
        if (r < heap.length && better(heap[r], heap[b])) b = r;
        if (b === k) break;
        const t = heap[k];
        heap[k] = heap[b];
        heap[b] = t;
        k = b;
      }
    }
    return top;
  };
  for (let j = 0; j < N; j += s0) for (let i = 0; i < N; i += s0) {
    const n = nodeOf(T, startLevel, i, j);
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
    for (const k of splitNode(T, n, leaves)) push(k);
    if (++steps % 64 === 0) yield;
  }
  return { roots, leaves, startLevel };
}

/** Split a leaf into its four children (those within the massif), in place in `leaves`. */
function splitNode(T, n, leaves) {
  leaves.delete(n.key);
  n.kids = [];
  const c = n.s / 2;
  for (let q = 0; q < 4; q++) {
    const k = nodeOf(T, n.l + 1, n.i + (q & 1) * c, n.j + (q >> 1) * c);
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
function coarsen(T, refined, budget) {
  const footLeaf = Math.max(1, Math.round(budget.foot / T.h));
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
  for (const r of refined.roots) walk(r);
  const heap = [];
  const less = (a, b) => (a.acc !== b.acc ? a.acc < b.acc : a.n.key < b.n.key);
  const push = (e) => {
    heap.push(e);
    let k = heap.length - 1;
    while (k > 0) {
      const p = (k - 1) >> 1;
      if (!less(heap[k], heap[p])) break;
      const t = heap[k];
      heap[k] = heap[p];
      heap[p] = t;
      k = p;
    }
  };
  const pop = () => {
    const top = heap[0], last = heap.pop();
    if (heap.length) {
      heap[0] = last;
      let k = 0;
      for (;;) {
        const l = 2 * k + 1, r = l + 1;
        let b = k;
        if (l < heap.length && less(heap[l], heap[b])) b = l;
        if (r < heap.length && less(heap[r], heap[b])) b = r;
        if (b === k) break;
        const t = heap[k];
        heap[k] = heap[b];
        heap[b] = t;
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
    push({ n, acc: errOf(T, n.i, n.j, n.s, worst) });
  };
  const seen = new Set();
  for (const k of leaves.values()) {
    const p = parent.get(k.key);
    if (p && !seen.has(p.key)) {
      seen.add(p.key);
      offer(p);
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
function* balance(T, leaves, startLevel) {
  const { N } = T;
  const leafAt = (pi, pj, below) => {
    if (pi < 0 || pj < 0 || pi >= N || pj >= N) return null;
    for (let l = below; l >= startLevel; l--) {
      const s = N >> l, n = leaves.get(keyOf(l, pi - (pi % s), pj - (pj % s)));
      if (n) return n;
    }
    return null;
  };
  const queue = [...leaves.values()];
  let steps = 0;
  while (queue.length) {
    const n = queue.pop();
    if (leaves.get(n.key) !== n) continue;
    for (let q = 0; q < 4; q++) {
      const pi = q === 0 ? n.i - 1 : q === 1 ? n.i + n.s : n.i, pj = q === 2 ? n.j - 1 : q === 3 ? n.j + n.s : n.j;
      const m = leafAt(pi, pj, n.l);
      if (m && m.l < n.l - 1) {
        queue.push(n, ...splitNode(T, leafOf(m, m.acc), leaves));
        break;
      }
    }
    if (++steps % 2048 === 0) yield;
  }
}

/** A balanced form's faces: each leaf two, or a fan where a finer neighbour's midpoint lies on its edge. Answers the
 *  faces (three lattice ids each), the largest departure a leaf keeps and the leaves' count. */
function triangulate(T, leaves) {
  const { N, vtx } = T;
  const W1 = N + 1, id = (i, j) => i * W1 + j;
  let err = 0;
  for (const n of leaves.values()) if (n.err > err) err = n.err;
  const finer = (pi, pj, l) => {
    if (pi < 0 || pj < 0 || pi >= N || pj >= N) return false;
    const s = N >> (l + 1);
    return leaves.has(keyOf(l + 1, pi - (pi % s), pj - (pj % s)));
  };
  const tris = [];
  for (const n of leaves.values()) {
    const { i, j, s, l } = n, m = s / 2;
    // either half of an edge may be the finer neighbour's (its other child can lie past the massif)
    const two = (ax, az, bx, bz) => s >= 2 && (finer(ax, az, l) || finer(bx, bz, l));
    const A = id(i, j), B = id(i + s, j), C = id(i + s, j + s), Dd = id(i, j + s);
    const loop = [A];
    if (two(i, j - 1, i + m, j - 1)) loop.push(id(i + m, j));
    loop.push(B);
    if (two(i + s, j, i + s, j + m)) loop.push(id(i + s, j + m));
    loop.push(C);
    if (two(i, j + s, i + m, j + s)) loop.push(id(i + m, j + s));
    loop.push(Dd);
    if (two(i - 1, j, i - 1, j + m)) loop.push(id(i, j + m));
    if (loop.length === 4) {
      // the diagonal the surface bends least across
      if (Math.abs(vtx(i, j) - vtx(i + s, j + s)) <= Math.abs(vtx(i + s, j) - vtx(i, j + s))) tris.push(A, C, B, A, Dd, C);
      else tris.push(A, Dd, B, B, Dd, C);
    } else if (loop.length === 5) {
      // one finer neighbour: a fan from its midpoint, three faces
      const at = loop.findIndex((v) => v !== A && v !== B && v !== C && v !== Dd);
      for (let k = 1; k < 4; k++) tris.push(loop[at], loop[(at + k) % 5], loop[(at + k + 1) % 5]);
    } else {
      // more: a fan from the leaf's middle
      const e = id(i + m, j + m);
      for (let k = 0; k < loop.length; k++) tris.push(e, loop[(k + 1) % loop.length], loop[k]);
    }
  }
  return { tris, err, leaves: leaves.size };
}

/** The four vertical planes a steep face's texture is laid on, by the face's way across the ground. */
const SIDES = Object.freeze([
  [1, 0],
  [0, 1],
  [R, R],
  [R, -R],
]);
/** A face turned this far up (its normal's y) or more takes its texture from above. */
export const WOD_MASSIF_TOP_FACE = 0.7;

/**
 * A form's model: the top surface and the skirt under its edge, its texture laid by world position (from above on a
 * gentle face, on the nearest of four vertical planes on a steep one, a repeat a ground tile), its faces over the
 * snowline in the snow. dfMeshToModel's shape, pixel-local metres.
 */
function modelOf(form, vtx, { N, h, x0, z0 }, look) {
  const W1 = N + 1, SK1 = W1 * W1, SK2 = 2 * SK1;
  const top = form.tris;
  // every face wound up: the lattice's (i, j) is (x, z), and a face points up when (b - a) x (c - a) has +y
  const faces = [];
  for (let k = 0; k < top.length; k += 3) {
    const a = top[k], b = top[k + 1], c = top[k + 2];
    const ai = Math.floor(a / W1), aj = a - ai * W1, bi = Math.floor(b / W1), bj = b - bi * W1, ci = Math.floor(c / W1), cj = c - ci * W1;
    const y = (bj - aj) * (ci - ai) - (bi - ai) * (cj - aj);
    if (y >= 0) faces.push(a, b, c);
    else faces.push(a, c, b);
  }
  const topCount = faces.length;
  // the rim: an edge no other face shares, and its skirt hung down from it, facing out (edges keyed by the top's own
  // vertex order, small integers)
  const own = new Map();
  const ord = new Int32Array(topCount);
  for (let k = 0; k < topCount; k++) {
    let c = own.get(faces[k]);
    if (c === undefined) own.set(faces[k], (c = own.size));
    ord[k] = c;
  }
  const nt = own.size, edges = new Set();
  for (let k = 0; k < topCount; k += 3) for (let e = 0; e < 3; e++) edges.add(ord[k + e] * nt + ord[k + ((e + 1) % 3)]);
  const rim = [];
  for (let k = 0; k < topCount; k += 3) {
    for (let e = 0; e < 3; e++) {
      const p = k + e, q = k + ((e + 1) % 3);
      if (!edges.has(ord[q] * nt + ord[p])) rim.push(faces[p], faces[q]);
    }
  }
  for (let k = 0; k < rim.length; k += 2) {
    const p = rim[k], q = rim[k + 1];
    faces.push(q + SK1, p + SK1, p + SK2, q + SK1, p + SK2, q + SK2);
  }
  // the form's vertices, each once, in the order its faces first name them
  const compact = new Map(), ids = [];
  for (let k = 0; k < faces.length; k++) {
    let c = compact.get(faces[k]);
    if (c === undefined) {
      c = ids.length;
      compact.set(faces[k], c);
      ids.push(faces[k]);
    }
    faces[k] = c;
  }
  const nv = ids.length, pos = new Float64Array(nv * 3);
  for (let c = 0; c < nv; c++) {
    const v = ids[c], base = v % SK1, i = Math.floor(base / W1), j = base - i * W1;
    pos[c * 3] = x0 + i * h;
    pos[c * 3 + 1] = vtx(i, j) - (v >= SK2 ? WOD_MASSIF.skirt : 0);
    pos[c * 3 + 2] = z0 + j * h;
  }
  // each vertex's normal: its faces' by their areas (the skirt's vertices its own, apart)
  const nrm = new Float64Array(nv * 3), nf = new Float64Array(faces.length);
  for (let k = 0; k < faces.length; k += 3) {
    const a = faces[k] * 3, b = faces[k + 1] * 3, c = faces[k + 2] * 3;
    const ux = pos[b] - pos[a], uy = pos[b + 1] - pos[a + 1], uz = pos[b + 2] - pos[a + 2];
    const vx = pos[c] - pos[a], vy = pos[c + 1] - pos[a + 1], vz = pos[c + 2] - pos[a + 2];
    const n0 = uy * vz - uz * vy, n1 = uz * vx - ux * vz, n2 = ux * vy - uy * vx;
    nrm[a] += n0;
    nrm[a + 1] += n1;
    nrm[a + 2] += n2;
    nrm[b] += n0;
    nrm[b + 1] += n1;
    nrm[b + 2] += n2;
    nrm[c] += n0;
    nrm[c + 1] += n1;
    nrm[c + 2] += n2;
    const l = Math.sqrt(n0 * n0 + n1 * n1 + n2 * n2) || 1;
    nf[k] = n0 / l;
    nf[k + 1] = n1 / l;
    nf[k + 2] = n2 / l;
  }
  // the texture's plane and the picture, face by face; a vertex for each plane it is laid on
  const T = WOD_MASSIF.tile;
  const snowOn = look.snowArchive != null && look.snowLine < CAP_NONE;
  const groups = [[], []];
  const P = [], Nn = [], U = [];
  const slot = new Int32Array(nv * 5).fill(-1);
  const vertex = (c, cls) => {
    let o = slot[c * 5 + cls];
    if (o >= 0) return o;
    const x = pos[c * 3], y = pos[c * 3 + 1], z = pos[c * 3 + 2];
    const s0 = nrm[c * 3], s1 = nrm[c * 3 + 1], s2 = nrm[c * 3 + 2], l = Math.sqrt(s0 * s0 + s1 * s1 + s2 * s2) || 1;
    o = P.length / 3;
    P.push(x, y, z);
    Nn.push(s0 / l, s1 / l, s2 / l);
    if (cls === 0) U.push(x / T, z / T);
    else {
      const sd = SIDES[cls - 1];
      U.push((sd[1] * x - sd[0] * z) / T, -y / T);
    }
    slot[c * 5 + cls] = o;
    return o;
  };
  for (let k = 0; k < faces.length; k += 3) {
    const nx = nf[k], ny = nf[k + 1], nz = nf[k + 2];
    let cls = 0;
    if (ny < WOD_MASSIF_TOP_FACE) {
      let best = -1;
      for (let q = 0; q < 4; q++) {
        const d = Math.abs(nx * SIDES[q][0] + nz * SIDES[q][1]);
        if (d > best) {
          best = d;
          cls = q + 1;
        }
      }
    }
    const snow = snowOn && k < topCount && capShare((pos[faces[k] * 3 + 1] + pos[faces[k + 1] * 3 + 1] + pos[faces[k + 2] * 3 + 1]) / 3 - look.seaY, ny, look.snowLine) >= 0.5;
    groups[snow ? 1 : 0].push(vertex(faces[k], cls), vertex(faces[k + 1], cls), vertex(faces[k + 2], cls));
  }
  const tex = [look.rock, snowOn ? [look.snowArchive, WOD_MASSIF_SNOW_RECORD] : null];
  const indices = new Uint32Array(groups[0].length + groups[1].length);
  const subMeshes = [];
  let o = 0;
  for (let g = 0; g < 2; g++) {
    if (!groups[g].length || !tex[g]) continue;
    indices.set(groups[g], o);
    subMeshes.push({ textureArchive: tex[g][0], textureRecord: tex[g][1], startIndex: o, primitiveCount: groups[g].length / 3 });
    o += groups[g].length;
  }
  return { positions: new Float32Array(P), normals: new Float32Array(Nn), uvs: new Float32Array(U), indices, subMeshes, doors: [] };
}

/** A form's collision surface: its top alone, one vertex a lattice point, every face wound up. */
function solidOf(form, vtx, { N, h, x0, z0 }) {
  const W1 = N + 1;
  const slot = new Map(), P = [], I = [];
  const put = (v) => {
    let o = slot.get(v);
    if (o === undefined) {
      const i = Math.floor(v / W1), j = v - i * W1;
      o = P.length / 3;
      P.push(x0 + i * h, vtx(i, j), z0 + j * h);
      slot.set(v, o);
    }
    I.push(o);
  };
  const t = form.tris;
  for (let k = 0; k < t.length; k += 3) {
    const a = t[k], b = t[k + 1], c = t[k + 2];
    const ai = Math.floor(a / W1), aj = a - ai * W1, bi = Math.floor(b / W1), bj = b - bi * W1, ci = Math.floor(c / W1), cj = c - ci * W1;
    put(a);
    if ((bj - aj) * (ci - ai) - (bi - ai) * (cj - aj) >= 0) {
      put(b);
      put(c);
    } else {
      put(c);
      put(b);
    }
  }
  return { positions: new Float32Array(P), indices: new Uint32Array(I) };
}

/**
 * The massif as boxes, row by row of the skyline's grid (pixel-local [x0, y0, z0, x1, y1, z1]): the woods and the flora
 * keep out of them and Mining's veins stand at their feet (terrainNature.js insideRocks, scenes/mineHost.js).
 */
function rockBoxes(Fat, vtx, groundAt, { h, x0, z0, N }, k) {
  const out = [];
  for (let j = 0; j + k <= N; j += k) {
    let run = null;
    const flush = () => {
      if (run) out.push([run.x0, run.y0, z0 + j * h, run.x1, run.y1, z0 + (j + k) * h]);
      run = null;
    };
    for (let i = 0; i + k <= N; i += k) {
      const cx = x0 + (i + k / 2) * h, cz = z0 + (j + k / 2) * h;
      if (Fat(cx, cz) >= -h) {
        flush();
        continue;
      }
      const top = Math.max(vtx(i, j), vtx(i + k, j), vtx(i, j + k), vtx(i + k, j + k));
      const g = groundAt(cx, cz);
      if (!run) run = { x0: x0 + i * h, x1: x0 + (i + k) * h, y0: g, y1: top };
      else {
        run.x1 = x0 + (i + k) * h;
        if (g < run.y0) run.y0 = g;
        if (top > run.y1) run.y1 = top;
      }
    }
    flush();
  }
  return out;
}
