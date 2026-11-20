// The aura's texel law (dfo_render::aura_pixel) as auraPixel.js counts it. Matched by crates/dfo-render/tests/aurapixel.rs.
import './_worldpins.mjs';
import * as A from '../../../src/render/auraPixel.js';

export const METRES = [0, -1, 0.001, 0.0125, 0.025, 0.025000001, 0.05, 0.07, 0.1, 0.4, 1, 1.6, 3.2, 10, 64, 1000, NaN];
export const LEAST = [1, 4, 32, 256];

export default async function () {
  return {
    texels: METRES.map((m) => LEAST.map((l) => A.auraTexelsPer(m, l))),
    consts: [A.AURA_TEXEL_M, A.AURA_CARD_TEXELS, A.AURA_CLOTH_TEXELS, A.AURA_STRAND_TEXELS, A.AURA_PIXEL_STEPS],
  };
}
