// @ts-check
// The vista's numbers: the art grid a screen gets, where each landmark stands on it, and the clock that moves it.
// Pure, so the shader's uniforms, the worker and the tests all read the same law.

/** The art's height in pixels the grid aims for: classic pixel-art scale, whatever the screen. */
export const VISTA_ROWS = 300;
/** The frame-rate cap. Pixel art moves a whole pixel at a time, so more frames buy nothing but heat. */
export const VISTA_FPS = 30;
/** The shader's own clock wraps hourly, so its float keeps sub-millisecond precision. */
export const VISTA_HOUR = 3600;
/** How long the ship takes to cross the bay, in seconds. */
export const SHIP_PERIOD = 900;
/** The noise tile, in texels. A drift kept below it repeats the texture with no seam. */
export const NOISE_TILE = 256;

/** Each drifting layer's speed in noise texels a second: high and low cloud, far and near fog, smoke, ripples, mist. */
export const VISTA_DRIFT = Object.freeze({
  cloudHigh: 0.0105,
  cloudLow: 0.0164,
  fogFar: 0.021,
  fogNear: 0.046,
  smoke: 0.9,
  ripple: 0.55,
  mist: 0.07,
});

/**
 * The art grid for a box of `cssW` x `cssH` css pixels at `dpr`. Every art pixel is a whole number of device pixels,
 * so no column is wider than its neighbour; the canvas overhangs the box by under one art pixel, and is cropped.
 * @param {number} cssW @param {number} cssH @param {number} [dpr]
 */
export function vistaGrid(cssW, cssH, dpr = 1) {
  const r = Number.isFinite(dpr) && dpr > 0 ? dpr : 1;
  const W = Math.max(1, cssW) * r,
    H = Math.max(1, cssH) * r;
  const dev = Math.max(2, Math.min(12, Math.round(H / VISTA_ROWS)));
  const w = Math.max(16, Math.ceil(W / dev)),
    h = Math.max(16, Math.ceil(H / dev));
  return { w, h, dev, cssW: (w * dev) / r, cssH: (h * dev) / r };
}

/**
 * Where everything stands on a `w` x `h` art grid, in whole pixels from the bottom left. Landmarks sit by fractions
 * of the half-width, so a phone held upright keeps the castle, the moons and the lighthouse on screen.
 * @param {number} w @param {number} h
 */
export function vistaLayout(w, h) {
  const half = w / h / 2;
  const at = (u) => Math.round(w / 2 + u * h);
  const px = (f) => Math.round(h * f);
  const hz = px(0.36);
  const isleBase = hz - px(0.034);
  const lighthouse = at(-Math.min(0.64, half * 0.74));
  const headBase = hz - px(0.06);
  const masser = [at(-Math.min(0.4, half * 0.46)), Math.round(hz + (h - hz) * 0.6), Math.max(7, px(0.062))];
  return {
    hz,
    isle: [at(Math.min(0.42, half * 0.56)), isleBase, isleBase + px(0.075)],
    masser,
    secunda: [masser[0] + Math.max(14, px(0.13)), masser[1] + px(0.1), Math.max(3, px(0.024))],
    head: [lighthouse, headBase, headBase + Math.max(10, px(0.052))],
    shipRow: hz - Math.max(3, px(0.017)),
    fg: [Math.round(Math.min(w * 0.34, h * 0.62)), px(0.2), Math.round(Math.min(w * 0.22, h * 0.4)), px(0.11)],
  };
}

/**
 * The vista at the wall-clock instant `ms`: the shader's hourly time, each layer's drift (wrapped to the tile in double
 * precision, so the float in the shader never loses it) and how far the ship has crossed. Everyone sees the same sky.
 * @param {number} ms
 */
export function vistaClock(ms) {
  const s = ms / 1000;
  const wrap = (v) => ((v % NOISE_TILE) + NOISE_TILE) % NOISE_TILE;
  const d = VISTA_DRIFT;
  return {
    time: ((s % VISTA_HOUR) + VISTA_HOUR) % VISTA_HOUR,
    drift: [wrap(s * d.cloudHigh), wrap(s * d.cloudLow), wrap(s * d.fogFar), wrap(s * d.fogNear)],
    drift2: [wrap(s * d.smoke), wrap(s * d.ripple), wrap(s * d.mist), 0],
    ship: (((s % SHIP_PERIOD) + SHIP_PERIOD) % SHIP_PERIOD) / SHIP_PERIOD,
  };
}

/** The noise texture's bytes: four independent channels on one seeded stream, the same every load. */
export function vistaNoise(size = NOISE_TILE, seed = 0xda66e4) {
  const out = new Uint8Array(size * size * 4);
  let s = seed >>> 0;
  for (let i = 0; i < out.length; i++) {
    s = (Math.imul(s, 1664525) + 1013904223) >>> 0;
    out[i] = s >>> 24;
  }
  return out;
}
