// @ts-check
// The new items' paint engine. A picture is built in layers on a small canvas: each layer is a shape (a function of a
// texel's centre), one ramp and a shade (0 the ramp's darkest step, 1 its lightest). The light comes from the top-left,
// as on Daggerfall's own icons. A layer's edges take a rim (lit above and left, shaded below and right) and may take a
// seam of its darkest step where it lies over another layer. The finished picture is cut to what it holds, its edge
// away from the light sunk past its ramp's darkest, and its shade laid smoothly along each ramp: the door snaps it to
// the player's palette (world/dfLook.js), so it falls on Daggerfall's own steps, as its icons are shaded, with no
// pattern of its own. Pure: the same spec paints the same pixels every time.
import { rng, noiseField } from '../../world/superDungeon/sdPixelKit.js';

/** @typedef {ReadonlyArray<ReadonlyArray<number>>} Ramp */
/** @typedef {(x: number, y: number) => boolean} Shape */
/** @typedef {number | ((x: number, y: number) => number)} Shade */
/** @typedef {{ width: number, height: number, colors: Uint8Array }} Picture */

/** The light, toward the viewer's top-left. */
const LIGHT_DIR = (() => {
  const toward = [-0.5, -0.68, 0.54];
  const n = Math.hypot(toward[0], toward[1], toward[2]);
  return toward.map((part) => part / n);
})();
/** How dark a picture's edge away from the light is drawn: its ramp's darkest step, darkened by this share. */
export const SHADOW_EDGE = 0.45;
/** How far a picture's light is spread about its middle grey: Daggerfall's icons fall into deep shadow and rise to bright
 *  lights where a ramp drawn evenly reads soft beside them. */
export const CONTRAST = 1.2;
const spread = (channel) => Math.max(0, Math.min(255, Math.round(128 + (channel - 128) * CONTRAST)));
const clamp01 = (value) => Math.max(0, Math.min(1, value));
/** A ramp's colour at `shade` (0 its darkest step, 1 its lightest), between its two nearest steps. */
export function along(rampArr, shade) {
  const position = clamp01(shade) * (rampArr.length - 1),
    i = Math.min(rampArr.length - 2, Math.floor(position)),
    part = position - Math.max(0, i);
  if (rampArr.length < 2) return [...rampArr[0]];
  return rampArr[i].map((channel, k) => Math.round(channel + (rampArr[i + 1][k] - channel) * part));
}

// ── shapes ────────────────────────────────────────────────────────────

/** An ellipse, turned by `rot` radians. */
export function ellipse(centreX, centreY, radiusX, radiusY, rot = 0) {
  const cosTurn = Math.cos(rot),
    sinTurn = Math.sin(rot);
  return (x, y) => {
    const dx = x - centreX,
      dy = y - centreY;
    const along = (dx * cosTurn + dy * sinTurn) / radiusX,
      across = (-dx * sinTurn + dy * cosTurn) / radiusY;
    return along * along + across * across <= 1;
  };
}
/** A rectangle [x0, x1] x [y0, y1] with corners rounded by `r`. */
export function rect(x0, y0, x1, y1, corner = 0) {
  return (x, y) => {
    if (x < x0 || x > x1 || y < y0 || y > y1) return false;
    if (corner <= 0) return true;
    const outX = Math.max(x0 + corner - x, 0, x - (x1 - corner)),
      outY = Math.max(y0 + corner - y, 0, y - (y1 - corner));
    return outX * outX + outY * outY <= corner * corner;
  };
}
/** A polygon, [[x, y], ...], by the even-odd rule. */
export function polygon(pts) {
  return (x, y) => {
    let inside = false;
    for (let i = 0, j = pts.length - 1; i < pts.length; j = i++) {
      const [fromX, fromY] = pts[i],
        [toX, toY] = pts[j];
      if (fromY > y !== toY > y && x < ((toX - fromX) * (y - fromY)) / (toY - fromY) + fromX) inside = !inside;
    }
    return inside;
  };
}
/** A stroke from (x0, y0) to (x1, y1), `hw` texels either side, its ends round. */
export function stroke(x0, y0, x1, y1, halfWidth) {
  const dx = x1 - x0,
    dy = y1 - y0,
    len2 = dx * dx + dy * dy || 1;
  return (x, y) => {
    const share = clamp01(((x - x0) * dx + (y - y0) * dy) / len2);
    return Math.hypot(x - (x0 + share * dx), y - (y0 + share * dy)) <= halfWidth;
  };
}
/** A stroke through every point in turn. */
export function path(pts, halfWidth) {
  const parts = [];
  for (let i = 1; i < pts.length; i++) parts.push(stroke(pts[i - 1][0], pts[i - 1][1], pts[i][0], pts[i][1], halfWidth));
  return union(...parts);
}
export const union =
  (...shapes) =>
  (x, y) =>
    shapes.some((shape) => shape(x, y));
export const intersect =
  (...shapes) =>
  (x, y) =>
    shapes.every((shape) => shape(x, y));
/** `a` with `b` cut out of it. */
export const cutOut = (a, b) => (x, y) => a(x, y) && !b(x, y);
/** A lump: an ellipse whose edge wanders by `amp` of its radius, seeded, its base cut flat at `flat` of its height. */
export function lump(centreX, centreY, radiusX, radiusY, seed, amp = 0.2, flat = 1) {
  const random = rng(seed);
  const waves = [2, 3, 5].map((k) => [k, random() * Math.PI * 2, (0.4 + random() * 0.6) / k]);
  return (x, y) => {
    const dx = (x - centreX) / radiusX,
      dy = (y - centreY) / radiusY;
    if (dy > flat) return false;
    const a = Math.atan2(dy, dx);
    let k = 1;
    for (const [n, phase, w] of waves) k += amp * w * Math.sin(n * a + phase);
    return dx * dx + dy * dy <= k * k;
  };
}
/** Where seeded noise over a w x h canvas passes `thr` (0..1): a mask for veins, spots and flecks. */
export function noiseMask(seed, thr, cells, w = 32, height = 32) {
  const field = noiseField(seed, cells, w, height);
  return (x, y) => field(x, y) > thr;
}

// ── shades ────────────────────────────────────────────────────────────

/** A dome: an ellipse's surface lit from the top-left. */
export function sphere(centreX, centreY, radiusX, radiusY, base = 0.5, amp = 0.55) {
  return (x, y) => {
    const normalX = (x - centreX) / radiusX,
      normalY = (y - centreY) / radiusY;
    const normalZ = Math.sqrt(Math.max(0, 1 - normalX * normalX - normalY * normalY));
    const k = Math.hypot(normalX, normalY, normalZ) || 1;
    return base + amp * ((normalX * LIGHT_DIR[0] + normalY * LIGHT_DIR[1] + normalZ * LIGHT_DIR[2]) / k);
  };
}
/** A cylinder about the axis (x0, y0)-(x1, y1), `hw` its half width. */
export function cyl(x0, y0, x1, y1, halfWidth, base = 0.5, amp = 0.55) {
  const len = Math.hypot(x1 - x0, y1 - y0) || 1;
  const px = -(y1 - y0) / len,
    py = (x1 - x0) / len;
  return (x, y) => {
    const side = Math.max(-1, Math.min(1, ((x - x0) * px + (y - y0) * py) / halfWidth));
    const normalZ = Math.sqrt(1 - side * side);
    return base + amp * (px * side * LIGHT_DIR[0] + py * side * LIGHT_DIR[1] + normalZ * LIGHT_DIR[2]);
  };
}
/** A straight ramp from t0 at (x0, y0) to t1 at (x1, y1). */
export function lin(x0, y0, x1, y1, startShade, endShade) {
  const dx = x1 - x0,
    dy = y1 - y0,
    len2 = dx * dx + dy * dy || 1;
  return (x, y) => startShade + (endShade - startShade) * clamp01(((x - x0) * dx + (y - y0) * dy) / len2);
}
/** A shade with seeded noise laid over it, `amt` either way. */
export function rough(shade, seed, amt = 0.15, cells = 6) {
  const field = noiseField(seed, cells, 32, 32);
  return (x, y) => shadeAt(shade, x, y) + (field(x, y) - 0.5) * 2 * amt;
}
/** Rings round (cx, cy), `period` texels apart: a shade that rises and falls with the distance. */
export function rings(centreX, centreY, period, base = 0.55, amp = 0.25, squashY = 1) {
  return (x, y) => base + amp * Math.cos((Math.hypot(x - centreX, (y - centreY) * squashY) / period) * Math.PI * 2);
}
/** Bands across the direction (dx, dy), `period` texels apart. */
export function bands(dx, dy, period, base = 0.55, amp = 0.2, phase = 0) {
  const n = Math.hypot(dx, dy) || 1;
  return (x, y) => base + amp * Math.cos((((x * dx + y * dy) / n + phase) / period) * Math.PI * 2);
}
/** A shade's value at a texel centre. */
export const shadeAt = (shade, x, y) => (typeof shade === 'function' ? shade(x, y) : shade);
/** Two shades added, the second about 0. */
export const plus = (a, b) => (x, y) => shadeAt(a, x, y) + shadeAt(b, x, y);

// ── the canvas ────────────────────────────────────────────────────────

/**
 * A canvas `w` x `height`. `fill` lays a layer; `dot` sets one texel; `picture` finishes it.
 * @param {number} w
 * @param {number} height
 */
export function canvas(w, height) {
  const n = w * height;
  const layer = new Int16Array(n).fill(-1);
  const tone = new Float32Array(n);
  const seam = new Uint8Array(n);
  const glint = new Uint8Array(n);   // a texel `dot` laid: a highlight, lit wherever it stands, even on the edge
  /** @type {Ramp[]} */
  const ramps = [];
  const inside = (x, y) => x >= 0 && y >= 0 && x < w && y < height;
  const layerAt = (x, y) => (inside(x, y) ? layer[y * w + x] : -1);
  return {
    w,
    h: height,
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
      for (let y = 0; y < height; y++)
        for (let x = 0; x < w; x++) {
          const centreX = x + 0.5,
            centreY = y + 0.5;
          if (!shape(centreX, centreY) || (over && !over(centreX, centreY))) continue;
          const i = y * w + x;
          const under = layer[i];
          layer[i] = id;
          tone[i] = shadeAt(shade, centreX, centreY);
          seam[i] = 0;
          glint[i] = 0;
          mine.push([x, y, under]);
        }
      for (const [x, y] of mine) {
        const i = y * w + x;
        if (rim) {
          if (layerAt(x, y - 1) !== id || layerAt(x - 1, y) !== id) tone[i] += rim;
          if (layerAt(x, y + 1) !== id || layerAt(x + 1, y) !== id) tone[i] -= rim;
        }
        if (seamed)
          for (const [stepX, stepY] of [
            [0, 1],
            [1, 0],
            [0, -1],
            [-1, 0],
          ]) {
            const other = layerAt(x + stepX, y + stepY);
            if (other >= 0 && other !== id) seam[i] = 1;
          }
      }
      return id;
    },
    /** One texel at (x, y), in `rampArr` at shade `t`, over whatever is there. */
    dot(x, y, rampArr, shade = 1) {
      if (!inside(x, y)) return;
      const i = y * w + x;
      let id = ramps.indexOf(rampArr);
      if (id < 0) {
        id = ramps.length;
        ramps.push(rampArr);
      }
      layer[i] = id;
      tone[i] = shade;
      seam[i] = 0;
      glint[i] = 1;
    },
    /** Whether texel (x, y) holds paint. */
    filled: (x, y) => layerAt(x, y) >= 0,
    /**
     * The finished picture, cut to what it holds: each texel its ramp's colour at its shade, its edge below and right
     * of it (away from the light) its ramp's darkest sunk by `SHADOW_EDGE`, as Daggerfall shades an icon's rim, and the
     * whole spread by `CONTRAST`. An `outline` colour rings it a texel out (a glowing stone's halo, its own darkest).
     * @param {{ outline?: ReadonlyArray<number> | null }} [opts]
     * @returns {Picture}
     */
    picture({ outline = null } = {}) {
      const ring = new Uint8Array(n);
      if (outline)
        for (let y = 0; y < height; y++)
          for (let x = 0; x < w; x++)
            if (
              layer[y * w + x] < 0 &&
              (layerAt(x - 1, y) >= 0 || layerAt(x + 1, y) >= 0 || layerAt(x, y - 1) >= 0 || layerAt(x, y + 1) >= 0)
            )
              ring[y * w + x] = 1;
      let x0 = w,
        y0 = height,
        x1 = -1,
        y1 = -1;
      for (let y = 0; y < height; y++)
        for (let x = 0; x < w; x++)
          if (layer[y * w + x] >= 0 || ring[y * w + x]) {
            x0 = Math.min(x0, x);
            y0 = Math.min(y0, y);
            x1 = Math.max(x1, x);
            y1 = Math.max(y1, y);
          }
      if (x1 < 0) return { width: 1, height: 1, colors: new Uint8Array(4) };
      const cropWidth = x1 - x0 + 1,
        cropHeight = y1 - y0 + 1;
      const colors = new Uint8Array(cropWidth * cropHeight * 4);
      for (let y = 0; y < cropHeight; y++)
        for (let x = 0; x < cropWidth; x++) {
          const i = (y + y0) * w + (x + x0),
            offset = (y * cropWidth + x) * 4;
          const id = layer[i];
          let colour = null;
          if (id >= 0) {
            const atX = x + x0,
              atY = y + y0;
            const away = layerAt(atX + 1, atY) < 0 || layerAt(atX, atY + 1) < 0;   // its silhouette's shadowed side
            if (away && !outline && !glint[i]) colour = ramps[id][0].map((channel) => Math.round(channel * (1 - SHADOW_EDGE)));
            else colour = seam[i] ? [...ramps[id][0]] : along(ramps[id], tone[i]);
          } else if (ring[i]) colour = outline;
          if (!colour) continue;
          colors[offset] = spread(colour[0]);
          colors[offset + 1] = spread(colour[1]);
          colors[offset + 2] = spread(colour[2]);
          colors[offset + 3] = 255;
        }
      return { width: cropWidth, height: cropHeight, colors };
    },
  };
}
/** @typedef {ReturnType<typeof canvas>} Canvas */
