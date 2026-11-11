// @ts-check
// A PICTURE UNDER THE SNOW: the port's own winter pictures, painted from their summer ones (world/portWinter.js says
// which). Daggerfall's winter roofs are two snow colours and their shadows (TEXTURE.370: 205,205,224 and 220,220,220;
// TEXTURE.103's drifts down to 174,174,174), and these are painted from that ramp through the summer pictures' own
// 4 x 4 ordered dither (world/capitalModels.js painted). A roof is snow over all, its summer relief read in the snow's
// shades. A ground is snow over most, trodden through in patches where its summer picture shows darker and wet. Every
// law tiles: its patches lie on a lattice that divides the picture's side. Pure.
/** The snow's ramp, dark to light: Daggerfall's drift shadows, its two snow colours, a highlight. */
export const SNOW_STOPS = Object.freeze([
  [150, 152, 168],
  [176, 176, 190],
  [205, 205, 224],
  [220, 220, 220],
  [238, 238, 242],
]);
/** How a law lays its snow: `cover` the share the snow holds (whole on a roof), `relief` how much of the summer
 *  picture's light reads through it. */
export const WINTER_LAWS = Object.freeze({
  roof: Object.freeze({ cover: 1, relief: 1.3 }),
  ground: Object.freeze({ cover: 0.74, relief: 0.6 }),
});

const BAYER = Object.freeze([0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5]);
const SHADES = 24;
const ramp = (() => {
  const out = [];
  for (let shade = 0; shade < SHADES; shade++) {
    const along = (shade / (SHADES - 1)) * (SNOW_STOPS.length - 1),
      stop = Math.min(SNOW_STOPS.length - 2, Math.floor(along)),
      share = along - stop;
    out.push(SNOW_STOPS[stop].map((channel, j) => Math.round(channel + (SNOW_STOPS[stop + 1][j] - channel) * share)));
  }
  return out;
})();

/** A seeded hash of a texel in [0, 1), the same on every client. */
function hash01(seed, x, y) {
  let hash = Math.imul(seed ^ 0x2c1b3c6d, 0x85ebca6b) ^ Math.imul(x + 1, 0xc2b2ae35) ^ Math.imul(y + 1, 0x27d4eb2f);
  hash ^= hash >>> 15;
  hash = Math.imul(hash, 0x297a2d39);
  hash ^= hash >>> 12;
  return (hash >>> 0) / 4294967296;
}
/** Smooth value noise on a `cells` x `cells` lattice over a `width` x `height` picture, wrapping, so it tiles. */
function lattice(seed, cells, width, height) {
  const at = (i, j) => hash01(seed, ((i % cells) + cells) % cells, ((j % cells) + cells) % cells);
  const ease = (share) => share * share * (3 - 2 * share);
  return (x, y) => {
    const across = ((x + 0.5) / width) * cells,
      down = ((y + 0.5) / height) * cells,
      i = Math.floor(across),
      j = Math.floor(down),
      east = ease(across - i),
      south = ease(down - j);
    const top = at(i, j) + (at(i + 1, j) - at(i, j)) * east,
      bottom = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * east;
    return top + (bottom - top) * south;
  };
}
const luma = (data, i) => (data[i] * 0.299 + data[i + 1] * 0.587 + data[i + 2] * 0.114) / 255;

/**
 * A summer picture's winter, by its law (WINTER_LAWS' key): `{ width, height, data }` in, a new one out (RGBA, the
 * summer picture's alpha). `seed` sets its patches and its grain.
 * @param {{ width: number, height: number, data: Uint8Array|Uint8ClampedArray }} summer
 * @param {'roof'|'ground'} law @param {number} [seed]
 */
export function winterPicture(summer, law, seed = 1) {
  const { width, height, data } = summer,
    rule = WINTER_LAWS[law],
    count = width * height,
    out = new Uint8Array(count * 4);
  const patches = lattice(seed, 6, width, height),
    drift = lattice(seed + 1, 12, width, height),
    fine = lattice(seed + 2, 24, width, height);
  const lums = new Float32Array(count),
    hold = new Float32Array(count);
  let mean = 0;
  for (let i = 0; i < count; i++) {
    const x = i % width,
      y = (i - x) / width;
    mean += lums[i] = luma(data, i * 4);
    hold[i] = patches(x, y) * 0.55 + drift(x, y) * 0.3 + fine(x, y) * 0.15;
  }
  mean /= count || 1;
  // a ground's least held share lies bare, by its own patches' order; its next few hundredths the snow's thin edge
  const holds = Float32Array.from(hold).sort(),
    line = rule.cover >= 1 ? -Infinity : (holds[Math.floor(count * (1 - rule.cover))] ?? 0),
    rim = rule.cover >= 1 ? -Infinity : (holds[Math.min(count - 1, Math.floor(count * (1.08 - rule.cover)))] ?? 0);
  for (let i = 0; i < count; i++) {
    const x = i % width,
      y = (i - x) / width,
      at = i * 4,
      dither = (BAYER[(y & 3) * 4 + (x & 3)] + 0.5) / 16 - 0.5;
    if (hold[i] + dither * 0.05 < line) {
      // the summer picture where the snow leaves it: darker and cooler, wet
      for (let k = 0; k < 3; k++) out[at + k] = Math.round(data[at + k] * 0.72 + [8, 10, 16][k] * 0.28);
    } else {
      const grain = (hash01(seed + 3, x, y) - 0.5) * 0.12,
        thin = hold[i] < rim ? 0.22 : 0;
      const tone = 0.6 + (lums[i] - mean) * rule.relief + (drift(x, y) - 0.5) * 0.16 + grain - thin;
      const shade = ramp[Math.min(SHADES - 1, Math.max(0, Math.floor(tone * (SHADES - 1) + 0.5 + dither)))];
      out[at] = shade[0];
      out[at + 1] = shade[1];
      out[at + 2] = shade[2];
    }
    out[at + 3] = data[at + 3];
  }
  return { width, height, data: out };
}
