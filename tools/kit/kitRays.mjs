// The Kit's rays (tools/kit/kitCensus.mjs): a triangle soup of a few placed models, bucketed on a horizontal grid, and the rays the census asks of
// it - every floor straight down a column, and whether a short level ray is clear. Pure, and small enough to build for
// one cell of one block at a time.
import { transformPoint } from '../../src/world/mat4.js';

/** The buckets' size (m) on the level. */
const CELL_M = 0.8;
const EPS = 1e-7;

/**
 * A soup of `placements` ({ modelIdNum, matrix }), each model's triangles in the frame its matrix places it.
 * `getModel(id)` answers { positions, indices } or null.
 */
export function buildSoup(placements, getModel) {
  const tris = [];
  for (const p of placements ?? []) {
    const m = getModel(p.modelIdNum);
    if (!m?.positions || !m?.indices) continue;
    const pos = m.positions,
      idx = m.indices;
    const world = new Float32Array(pos.length);
    for (let i = 0; i < pos.length; i += 3) {
      const w = transformPoint(p.matrix, pos[i], pos[i + 1], pos[i + 2]);
      world[i] = w[0];
      world[i + 1] = w[1];
      world[i + 2] = w[2];
    }
    for (let i = 0; i + 2 < idx.length; i += 3) {
      const a = idx[i] * 3,
        b = idx[i + 1] * 3,
        c = idx[i + 2] * 3;
      tris.push(world[a], world[a + 1], world[a + 2], world[b], world[b + 1], world[b + 2], world[c], world[c + 1], world[c + 2]);
    }
  }
  const t = Float32Array.from(tris);
  const n = t.length / 9;
  const buckets = new Map();
  let minY = Infinity,
    maxY = -Infinity;
  for (let k = 0; k < n; k++) {
    const o = k * 9;
    const x0 = Math.min(t[o], t[o + 3], t[o + 6]),
      x1 = Math.max(t[o], t[o + 3], t[o + 6]);
    const z0 = Math.min(t[o + 2], t[o + 5], t[o + 8]),
      z1 = Math.max(t[o + 2], t[o + 5], t[o + 8]);
    minY = Math.min(minY, t[o + 1], t[o + 4], t[o + 7]);
    maxY = Math.max(maxY, t[o + 1], t[o + 4], t[o + 7]);
    for (let bx = Math.floor(x0 / CELL_M); bx <= Math.floor(x1 / CELL_M); bx++)
      for (let bz = Math.floor(z0 / CELL_M); bz <= Math.floor(z1 / CELL_M); bz++) {
        const key = bx * 100003 + bz;
        if (!buckets.has(key)) buckets.set(key, []);
        buckets.get(key).push(k);
      }
  }
  return { t, n, buckets, minY, maxY };
}

/** The triangles whose buckets a level segment from (x0, z0) to (x1, z1) crosses, once each. */
function trianglesNear(soup, x0, z0, x1, z1) {
  const out = new Set();
  for (let bx = Math.floor(Math.min(x0, x1) / CELL_M); bx <= Math.floor(Math.max(x0, x1) / CELL_M); bx++)
    for (let bz = Math.floor(Math.min(z0, z1) / CELL_M); bz <= Math.floor(Math.max(z0, z1) / CELL_M); bz++)
      for (const k of soup.buckets.get(bx * 100003 + bz) ?? []) out.add(k);
  return out;
}

/** Moller-Trumbore: the distance along `d` from `o` to triangle k, and the face's normal's y, or null. */
function hit(soup, k, o, d) {
  const t = soup.t,
    i = k * 9;
  const e1x = t[i + 3] - t[i],
    e1y = t[i + 4] - t[i + 1],
    e1z = t[i + 5] - t[i + 2];
  const e2x = t[i + 6] - t[i],
    e2y = t[i + 7] - t[i + 1],
    e2z = t[i + 8] - t[i + 2];
  const px = d[1] * e2z - d[2] * e2y,
    py = d[2] * e2x - d[0] * e2z,
    pz = d[0] * e2y - d[1] * e2x;
  const det = e1x * px + e1y * py + e1z * pz;
  if (Math.abs(det) < EPS) return null;
  const inv = 1 / det;
  const sx = o[0] - t[i],
    sy = o[1] - t[i + 1],
    sz = o[2] - t[i + 2];
  const u = (sx * px + sy * py + sz * pz) * inv;
  if (u < 0 || u > 1) return null;
  const qx = sy * e1z - sz * e1y,
    qy = sz * e1x - sx * e1z,
    qz = sx * e1y - sy * e1x;
  const v = (d[0] * qx + d[1] * qy + d[2] * qz) * inv;
  if (v < 0 || u + v > 1) return null;
  const dist = (e2x * qx + e2y * qy + e2z * qz) * inv;
  if (dist < 0) return null;
  const nx = e1y * e2z - e1z * e2y,
    ny = e1z * e2x - e1x * e2z,
    nz = e1x * e2y - e1y * e2x;
  const len = Math.hypot(nx, ny, nz) || 1;
  return { dist, ny: Math.abs(ny / len) };
}

/** Every floor under (x, z): the heights where a face that looks up (|ny| at least `flatNy`) is met, highest first. */
export function floorsAt(soup, x, z, flatNy = 0.6) {
  const top = soup.maxY + 1;
  const o = [x, top, z],
    d = [0, -1, 0];
  const ys = [];
  for (const k of trianglesNear(soup, x, z, x, z)) {
    const h = hit(soup, k, o, d);
    if (h && h.ny >= flatNy) ys.push(top - h.dist);
  }
  ys.sort((a, b) => b - a);
  const out = [];
  for (const y of ys) if (!out.length || out[out.length - 1] - y > 0.3) out.push(y);
  return out;
}

/** Is the level segment from `a` to `b` (both [x, y, z], one height) clear of every triangle? */
export function clear(soup, a, b) {
  const d = [b[0] - a[0], 0, b[2] - a[2]];
  const len = Math.hypot(d[0], d[2]);
  if (!(len > 0)) return true;
  d[0] /= len;
  d[2] /= len;
  for (const k of trianglesNear(soup, a[0], a[2], b[0], b[2])) {
    const h = hit(soup, k, a, d);
    if (h && h.dist <= len) return false;
  }
  return true;
}

/** The headroom over a floor point: the distance up to the first face, or Infinity. */
export function headroom(soup, x, y, z) {
  const o = [x, y + 0.05, z],
    d = [0, 1, 0];
  let best = Infinity;
  for (const k of trianglesNear(soup, x, z, x, z)) {
    const h = hit(soup, k, o, d);
    if (h && h.dist < best) best = h.dist;
  }
  return best;
}
