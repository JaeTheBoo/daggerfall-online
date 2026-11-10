// @ts-check
// The new items' paint engine. A picture is built in layers on a small canvas: each layer is a shape (a function of a
// texel's centre), one ramp and a shade (0 the ramp's darkest step, 1 its lightest). The light comes from the top-left,
// as on Daggerfall's own icons. A layer's edges take a rim (lit above and left, shaded below and right) and may take a
// seam of its darkest step where it lies over another layer. The finished picture gets a one-texel outline, is cut to
// what it holds and is forced into its ramps through the Hour's paint box (world/superDungeon/sdPixelKit.js), so every
// texel is a ramp step. Pure: the same spec paints the same pixels every time.
import { rng, noiseField, ramp as dither, paletteOf, quantize } from '../../world/superDungeon/sdPixelKit.js';

/** @typedef {ReadonlyArray<ReadonlyArray<number>>} Ramp */
/** @typedef {(x: number, y: number) => boolean} Shape */
/** @typedef {number | ((x: number, y: number) => number)} Shade */
/** @typedef {{ width: number, height: number, colors: Uint8Array }} Picture */

/** The light, toward the viewer's top-left. */
const L = (() => {
  const v = [-0.5, -0.68, 0.54];
  const n = Math.hypot(v[0], v[1], v[2]);
  return v.map((c) => c / n);
})();
/** The outline every picture takes unless its spec names its own. */
export const OUTLINE = Object.freeze([22, 18, 20]);
const clamp01 = (v) => Math.max(0, Math.min(1, v));

// ── shapes ────────────────────────────────────────────────────────────

/** An ellipse, turned by `rot` radians. */
export function E(cx, cy, rx, ry, rot = 0) {
  const c = Math.cos(rot),
    s = Math.sin(rot);
  return (x, y) => {
    const dx = x - cx,
      dy = y - cy;
    const u = (dx * c + dy * s) / rx,
      v = (-dx * s + dy * c) / ry;
    return u * u + v * v <= 1;
  };
}
/** A rectangle [x0, x1] x [y0, y1] with corners rounded by `r`. */
export function R(x0, y0, x1, y1, r = 0) {
  return (x, y) => {
    if (x < x0 || x > x1 || y < y0 || y > y1) return false;
    if (r <= 0) return true;
    const qx = Math.max(x0 + r - x, 0, x - (x1 - r)),
      qy = Math.max(y0 + r - y, 0, y - (y1 - r));
    return qx * qx + qy * qy <= r * r;
  };
}
/** A polygon, [[x, y], ...], by the even-odd rule. */
export function P(pts) {
  return (x, y) => {
    let inside = false;
    for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
      const [xi, yi] = pts[i],
        [xj, yj] = pts[j];
      if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) inside = !inside;
    }
    return inside;
  };
}
/** A stroke from (x0, y0) to (x1, y1), `hw` texels either side, its ends round. */
export function C(x0, y0, x1, y1, hw) {
  const dx = x1 - x0,
    dy = y1 - y0,
    len2 = dx * dx + dy * dy || 1;
  return (x, y) => {
    const t = clamp01(((x - x0) * dx + (y - y0) * dy) / len2);
    return Math.hypot(x - (x0 + t * dx), y - (y0 + t * dy)) <= hw;
  };
}
/** A stroke through every point in turn. */
export function path(pts, hw) {
  const parts = [];
  for (let i = 1; i < pts.length; i++) parts.push(C(pts[i - 1][0], pts[i - 1][1], pts[i][0], pts[i][1], hw));
  return U(...parts);
}
export const U =
  (...shapes) =>
  (x, y) =>
    shapes.some((s) => s(x, y));
export const I =
  (...shapes) =>
  (x, y) =>
    shapes.every((s) => s(x, y));
/** `a` with `b` cut out of it. */
export const X = (a, b) => (x, y) => a(x, y) && !b(x, y);
/** A lump: an ellipse whose edge wanders by `amp` of its radius, seeded, its base cut flat at `flat` of its height. */
export function lump(cx, cy, rx, ry, seed, amp = 0.2, flat = 1) {
  const r = rng(seed);
  const waves = [2, 3, 5].map((k) => [k, r() * Math.PI * 2, (0.4 + r() * 0.6) / k]);
  return (x, y) => {
    const dx = (x - cx) / rx,
      dy = (y - cy) / ry;
    if (dy > flat) return false;
    const a = Math.atan2(dy, dx);
    let k = 1;
    for (const [n, ph, w] of waves) k += amp * w * Math.sin(n * a + ph);
    return dx * dx + dy * dy <= k * k;
  };
}
/** Where seeded noise over a w x h canvas passes `thr` (0..1): a mask for veins, spots and flecks. */
export function N(seed, thr, cells, w = 32, h = 32) {
  const f = noiseField(seed, cells, w, h);
  return (x, y) => f(x, y) > thr;
}

// ── shades ────────────────────────────────────────────────────────────

/** A dome: an ellipse's surface lit from the top-left. */
export function sphere(cx, cy, rx, ry, base = 0.5, amp = 0.55) {
  return (x, y) => {
    const nx = (x - cx) / rx,
      ny = (y - cy) / ry;
    const nz = Math.sqrt(Math.max(0, 1 - nx * nx - ny * ny));
    const k = Math.hypot(nx, ny, nz) || 1;
    return base + amp * ((nx * L[0] + ny * L[1] + nz * L[2]) / k);
  };
}
/** A cylinder about the axis (x0, y0)-(x1, y1), `hw` its half width. */
export function cyl(x0, y0, x1, y1, hw, base = 0.5, amp = 0.55) {
  const len = Math.hypot(x1 - x0, y1 - y0) || 1;
  const px = -(y1 - y0) / len,
    py = (x1 - x0) / len;
  return (x, y) => {
    const s = Math.max(-1, Math.min(1, ((x - x0) * px + (y - y0) * py) / hw));
    const nz = Math.sqrt(1 - s * s);
    return base + amp * (px * s * L[0] + py * s * L[1] + nz * L[2]);
  };
}
/** A straight ramp from t0 at (x0, y0) to t1 at (x1, y1). */
export function lin(x0, y0, x1, y1, t0, t1) {
  const dx = x1 - x0,
    dy = y1 - y0,
    len2 = dx * dx + dy * dy || 1;
  return (x, y) => t0 + (t1 - t0) * clamp01(((x - x0) * dx + (y - y0) * dy) / len2);
}
/** A shade with seeded noise laid over it, `amt` either way. */
export function rough(shade, seed, amt = 0.15, cells = 6) {
  const f = noiseField(seed, cells, 32, 32);
  return (x, y) => at(shade, x, y) + (f(x, y) - 0.5) * 2 * amt;
}
/** Rings round (cx, cy), `period` texels apart: a shade that rises and falls with the distance. */
export function rings(cx, cy, period, base = 0.55, amp = 0.25, sy = 1) {
  return (x, y) => base + amp * Math.cos((Math.hypot(x - cx, (y - cy) * sy) / period) * Math.PI * 2);
}
/** Bands across the direction (dx, dy), `period` texels apart. */
export function bands(dx, dy, period, base = 0.55, amp = 0.2, phase = 0) {
  const n = Math.hypot(dx, dy) || 1;
  return (x, y) => base + amp * Math.cos((((x * dx + y * dy) / n + phase) / period) * Math.PI * 2);
}
/** A shade's value at a texel centre. */
export const at = (shade, x, y) => (typeof shade === 'function' ? shade(x, y) : shade);
/** Two shades added, the second about 0. */
export const plus = (a, b) => (x, y) => at(a, x, y) + at(b, x, y);

// ── the canvas ────────────────────────────────────────────────────────

/**
 * A canvas `w` x `h`. `fill` lays a layer; `dot` sets one texel; `picture` finishes it.
 * @param {number} w
 * @param {number} h
 */
export function canvas(w, h) {
  const n = w * h;
  const layer = new Int16Array(n).fill(-1);
  const tone = new Float32Array(n);
  const seam = new Uint8Array(n);
  /** @type {Ramp[]} */
  const ramps = [];
  const inside = (x, y) => x >= 0 && y >= 0 && x < w && y < h;
  const layerAt = (x, y) => (inside(x, y) ? layer[y * w + x] : -1);
  return {
    w,
    h,
    /**
     * Lay `shape` in `rampArr`, shaded by `shade`.
     * @param {Shape} shape
     * @param {Ramp} rampArr
     * @param {Shade} [shade]
     * @param {{ rim?: number, seam?: boolean, over?: Shape | null }} [opts] `over` keeps the layer to where it holds
     */
    fill(shape, rampArr, shade = 0.55, { rim = 0.14, seam: seamed = false, over = null } = {}) {
      const id = ramps.length;
      ramps.push(rampArr);
      const mine = [];
      for (let y = 0; y < h; y++)
        for (let x = 0; x < w; x++) {
          const cx = x + 0.5,
            cy = y + 0.5;
          if (!shape(cx, cy) || (over && !over(cx, cy))) continue;
          const i = y * w + x;
          const under = layer[i];
          layer[i] = id;
          tone[i] = at(shade, cx, cy);
          seam[i] = 0;
          mine.push([x, y, under]);
        }
      for (const [x, y] of mine) {
        const i = y * w + x;
        if (rim) {
          if (layerAt(x, y - 1) !== id || layerAt(x - 1, y) !== id) tone[i] += rim;
          if (layerAt(x, y + 1) !== id || layerAt(x + 1, y) !== id) tone[i] -= rim;
        }
        if (seamed)
          for (const [ox, oy] of [
            [0, 1],
            [1, 0],
            [0, -1],
            [-1, 0],
          ]) {
            const o = layerAt(x + ox, y + oy);
            if (o >= 0 && o !== id) seam[i] = 1;
          }
      }
      return id;
    },
    /** One texel at (x, y), in `rampArr` at shade `t`, over whatever is there. */
    dot(x, y, rampArr, t = 1) {
      if (!inside(x, y)) return;
      const i = y * w + x;
      let id = ramps.indexOf(rampArr);
      if (id < 0) {
        id = ramps.length;
        ramps.push(rampArr);
      }
      layer[i] = id;
      tone[i] = t;
      seam[i] = 0;
    },
    /** Whether texel (x, y) holds paint. */
    filled: (x, y) => layerAt(x, y) >= 0,
    /**
     * The finished picture: dithered, outlined, cut to what it holds (the outline's texel round it), every texel a ramp
     * step or the outline. `outline` null leaves the edge bare.
     * @param {{ outline?: ReadonlyArray<number> | null }} [opts]
     * @returns {Picture}
     */
    picture({ outline = OUTLINE } = {}) {
      const ring = new Uint8Array(n);
      if (outline)
        for (let y = 0; y < h; y++)
          for (let x = 0; x < w; x++)
            if (
              layer[y * w + x] < 0 &&
              (layerAt(x - 1, y) >= 0 || layerAt(x + 1, y) >= 0 || layerAt(x, y - 1) >= 0 || layerAt(x, y + 1) >= 0)
            )
              ring[y * w + x] = 1;
      let x0 = w,
        y0 = h,
        x1 = -1,
        y1 = -1;
      for (let y = 0; y < h; y++)
        for (let x = 0; x < w; x++)
          if (layer[y * w + x] >= 0 || ring[y * w + x]) {
            x0 = Math.min(x0, x);
            y0 = Math.min(y0, y);
            x1 = Math.max(x1, x);
            y1 = Math.max(y1, y);
          }
      if (x1 < 0) return { width: 1, height: 1, colors: new Uint8Array(4) };
      const W = x1 - x0 + 1,
        H = y1 - y0 + 1;
      const colors = new Uint8Array(W * H * 4);
      for (let y = 0; y < H; y++)
        for (let x = 0; x < W; x++) {
          const i = (y + y0) * w + (x + x0),
            o = (y * W + x) * 4;
          const id = layer[i];
          let c = null;
          if (id >= 0) c = seam[i] ? ramps[id][0] : dither(ramps[id], tone[i], x + x0, y + y0);
          else if (ring[i]) c = outline;
          if (!c) continue;
          colors[o] = c[0];
          colors[o + 1] = c[1];
          colors[o + 2] = c[2];
          colors[o + 3] = 255;
        }
      const pic = { width: W, height: H, colors };
      quantize(pic, paletteOf(...ramps, ...(outline ? [[outline]] : [])));
      for (let o = 0; o < colors.length; o += 4)
        if (!colors[o + 3]) {
          colors[o] = 0;
          colors[o + 1] = 0;
          colors[o + 2] = 0;
        }
      return pic;
    },
  };
}
/** @typedef {ReturnType<typeof canvas>} Canvas */
