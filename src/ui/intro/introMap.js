// The film's seeded value noise: the continent's coasts, hills and grain (introTamriel.js) and the game's map ink
// (ui/tamrielInk.js) read it - one home for it. A constant seed, so the same continent is drawn every boot.

/** The default seed. A constant, not a clock: the intro must draw the
 *  same province every boot, or two screenshots of it are two provinces
 *  and no probe can pin anything about it. */
export const INTRO_MAP_SEED = 0x111ac;

/** The one LCG, same constants as pixelGround's. Returned as a closure
 *  so a caller can never accidentally share a cursor between fields. */
export function lcg(seed) {
  let s = seed >>> 0;
  return () => (s = (s * 1664525 + 1013904223) >>> 0) / 0x100000000;
}

/** A seeded value-noise lattice: 256x256 of random, sampled with smooth
 *  interpolation and wrapped, so it tiles and costs one table. */
export function makeNoise(seed) {
  const N = 256;
  const rnd = lcg(seed);
  const g = new Float32Array(N * N);
  for (let i = 0; i < g.length; i++) g[i] = rnd();
  const at = (x, y) => g[(y & (N - 1)) * N + (x & (N - 1))];
  return (x, y) => {
    const xi = Math.floor(x),
      yi = Math.floor(y);
    const xf = x - xi,
      yf = y - yi;
    // smoothstep, not linear - a linear lattice shows its grid as
    // diamond creases the moment it is used for a coastline.
    const u = xf * xf * (3 - 2 * xf),
      v = yf * yf * (3 - 2 * yf);
    const a = at(xi, yi),
      b = at(xi + 1, yi),
      c = at(xi, yi + 1),
      d = at(xi + 1, yi + 1);
    return a + (b - a) * u + (c + (d - c) * u - (a + (b - a) * u)) * v;
  };
}

/** Fractal sum: `oct` octaves, each half the amplitude and twice the
 *  frequency. Returns 0..1.
 *
 *  NOT CALLED `fbm`, and the repo's own one-home gate is why. render/
 *  enhancedSky.js already exports an `fbm`, and that one is not a
 *  general utility - its header says it mirrors the sky SHADER's noise
 *  "IDENTICALLY" so cloud cover can be computed on the CPU and match
 *  what is drawn. Importing it here would tie this coastline to that
 *  shader: tune the clouds, move the Iliac Bay. Two functions with one
 *  name and two jobs is the collision the gate exists to catch, and
 *  the answer is a name that says which job this one has. */
export function octaveNoise(noise, x, y, oct = 5, lac = 2, gain = 0.5) {
  let sum = 0,
    amp = 1,
    norm = 0,
    f = 1;
  for (let i = 0; i < oct; i++) {
    sum += amp * noise(x * f, y * f);
    norm += amp;
    amp *= gain;
    f *= lac;
  }
  return sum / norm;
}

/** Ridged sum - the fold that turns hills into ranges. `1 - |2n-1|`
 *  puts a crease where the noise crosses its own middle, and squaring
 *  sharpens the crest without moving it. */
export function ridged(noise, x, y, oct = 5) {
  let sum = 0,
    amp = 1,
    norm = 0,
    f = 1;
  for (let i = 0; i < oct; i++) {
    const r = 1 - Math.abs(2 * noise(x * f, y * f) - 1);
    sum += amp * r * r;
    norm += amp;
    amp *= 0.5;
    f *= 2;
  }
  return sum / norm;
}
