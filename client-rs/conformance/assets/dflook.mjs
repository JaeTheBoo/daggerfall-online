// The Daggerfall look (dfo_scene::df_look) against src/world/dfLook.js: OKLab, the grain, the seed, the nearest index
// and whole pictures (the festival's painted ones and a gradient with clear texels) grained and snapped over a made
// palette. Procedural: reads no ARENA2 bytes. Matched by crates/dfo-scene/tests/df_look.rs.
import './_worldpins.mjs';
import { setDfLookPalette, dfLook, oklab, texelGrain, lookSeed } from '../../../src/world/dfLook.js';
import { FESTIVAL_PAINTERS } from '../../../src/world/festivalArt.js';
import { fnv } from './_util.mjs';
import { f64s } from './_mesh.mjs';

export const madePalette = () => Uint8Array.from({ length: 768 }, (_, j) => (Math.floor(j / 3) * [7, 13, 29][j % 3]) % 256);
export const SEEDS = [[38291, 0], [38291, 4], [0, 0], [-5, 7], [2147483647, 3]];

/** A 40 x 24 gradient, every seventh texel clear. */
export const gradient = () => {
  const w = 40, h = 24, data = new Uint8Array(w * h * 4);
  for (let t = 0; t < w * h; t++) {
    const x = t % w, y = (t / w) | 0;
    data.set([(x * 6) % 256, (y * 11) % 256, (x * y * 3) % 256, t % 7 === 0 ? 0 : 255], t * 4);
  }
  return { width: w, height: h, data };
};

export default async function () {
  const pal = madePalette();
  const off = dfLook(gradient(), 1);
  setDfLookPalette({ getRed: (i) => pal[i * 3], getGreen: (i) => pal[i * 3 + 1], getBlue: (i) => pal[i * 3 + 2] });
  const seeds = SEEDS.map(([a, r]) => lookSeed(a, r));
  const out = {
    off: fnv(off.data),
    lab: f64s([[0, 0, 0], [255, 255, 255], [10, 200, 30], [128, 64, 250]].flatMap(([r, g, b]) => oklab(r, g, b))),
    seeds,
    grain: f64s(seeds.flatMap((s) => [[0, 0], [1, 0], [5, 9], [-1, 3], [63, 2]].map(([x, y]) => texelGrain(s, x, y)))),
    gradient: seeds.map((s) => fnv(dfLook(gradient(), s).data)),
    festival: Object.entries(FESTIVAL_PAINTERS).map(([rec, paint]) => {
      const img = paint();
      return fnv(dfLook(img, lookSeed(38291, Number(rec))).colors);
    }),
  };
  setDfLookPalette(null);
  return out;
}
