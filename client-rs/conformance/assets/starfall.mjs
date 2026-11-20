// The fallen star (dfo_scene::starfall::{model, art, glass}): starModel.js's layout, rim and model under made-up
// ground, starArt.js's pictures and starglassArt.js's sliver. Procedural. Matched by crates/dfo-scene/tests/starfall.rs.
import './_worldpins.mjs';
import * as M from '../../../src/world/starfall/starModel.js';
import { starArt, STAR_GOLD_RECORD, STAR_DARK_RECORD } from '../../../src/world/starfall/starArt.js';
import { starglassArt, starglassTexel, STARGLASS_ART_SIZE } from '../../../src/world/starfall/starglassArt.js';
import { model, picture, f64s } from './_mesh.mjs';

export const STARS = [[0, 0], [1, 2], [12345, 7], [100000003, 1], [-5, 3]];
export const RIMS = [0, 2, 3.85, 4, 5.5, 6.99, 7, 7.5, 9, 9.6, 10, -1];
// Made-up ground, written the same in the Rust test.
export const GROUNDS = [
  () => 0,
  (x, z) => 0.02 * x * x - 0.03 * z + 0.01 * x * z,
  (x, z) => (x > 3 ? NaN : 0.1 * z + 0.5),
];
export const PARTS = [
  {},
  { ground: false },
  { stone: false, thread: false },
  { thread: false, glass: STAR_GOLD_RECORD },
  { ground: false, stone: true, thread: false, glass: STAR_DARK_RECORD },
];

export default async function () {
  const layout = STARS.map(([n, k]) => {
    const L = M.starLayout(n, k);
    return f64s([
      ...L.shards.flatMap((s) => [...s.base, ...s.lean, s.h, s.w, s.sides]),
      ...L.stones.flatMap((s) => [s.x, s.z, s.s]),
      ...L.threads.map((t) => t.a0),
    ]);
  });
  const { w, h } = STARGLASS_ART_SIZE;
  const texels = [];
  for (let y = -1; y <= h; y++) for (let x = -1; x <= w; x++) texels.push({ vein: 2, glass: 1 }[starglassTexel(x, y)] ?? 0);
  return {
    layout,
    rim: f64s(RIMS.map(M.rimAt)),
    models: STARS.flatMap(([n, k]) => GROUNDS.map((g) => model(M.buildStarModel(n, k, g)))),
    parts: PARTS.map((p) => model(M.buildStarModel(1, 2, GROUNDS[1], p))),
    art: starArt().map(([rec, a]) => [rec, picture(a.albedo), picture(a.emission)]),
    glass: picture(starglassArt()),
    texels: texels.join(''),
  };
}
