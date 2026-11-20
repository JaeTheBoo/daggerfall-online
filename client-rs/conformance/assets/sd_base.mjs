// The Shattered Hour's shared drawing (dfo_scene::sd): the gate's face builder packed as the realm packs it
// (sdRealm.js packRealmFaces), realmIsland in each of its options, and the paint box (sdPixelKit.js) on a sampler
// picture. Procedural. Matched by crates/dfo-scene/tests/sd_base.rs.
import './_worldpins.mjs';
import { faces } from '../../../src/world/gate/gateModel.js';
import { realmIsland, packRealmFaces } from '../../../src/world/superDungeon/sdRealm.js';
import { SD_STONE_POS } from '../../../src/net/superDungeon/sdBrain.js';
import * as K from '../../../src/world/superDungeon/sdPixelKit.js';
import { SD_RAMP } from '../../../src/world/superDungeon/sdLook.js';
import { SD_COURSE, gustAt } from '../../../src/world/superDungeon/sdSteps.js';
import { model, picture, f64s } from './_mesh.mjs';

/** The paint box's every tool on one 48 x 40 picture (sd_base.rs paint_sampler, call for call). */
export function paintSampler() {
  const img = K.image(48, 40);
  const n = K.noiseField(7, 6, 48, 40);
  const r = K.rng(99);
  for (let y = 0; y < 40; y++)
    for (let x = 0; x < 48; x++) K.putTexel(img, x, y, K.ramp(SD_RAMP.brass, n(x, y), x, y));
  K.bevel(img, 3, 4, 10, 7, K.step(SD_RAMP.brass, 5), K.step(SD_RAMP.brass, 0));
  K.bevel(img, 44, 37, 8, 6, [255, 0, 0], [0, 0, 255]);
  K.rivet(img, 20, 20, [200, 180, 90], [40, 30, 10], [255, 255, 240]);
  for (let k = 0; k < 30; k++) {
    const x = r() * 60 - 6, y = r() * 50 - 5;
    K.putTexel(img, x, y, K.blendRgb(K.texelAt(img, x + 1, y), [10, 200, 30], r()), 200);
  }
  K.putTexel(img, 5, 5, K.scale([100, 50, 25], 2.7));
  const pal = K.paletteOf(SD_RAMP.brass, SD_RAMP.verdigris);
  const before = K.offPalette(img, pal);
  K.quantize(img, pal);
  return { before, after: K.offPalette(img, pal), img: picture(img) };
}

export default async function () {
  const islands = [];
  const opts = [
    {},
    { bands: 3 },
    { y: 1.5, teeth: false },
    { floor: false },
    { uvOf: (x, z) => [x * 0.1 + 0.5, z * 0.1 + 0.5] },
  ];
  for (const [i, o] of opts.entries()) {
    const f = faces();
    realmIsland(f, 3 - i, 40 + 2 * i, 4 + i * 1.75, 3, o);
    islands.push(model(packRealmFaces(f)));
  }
  const noise = K.noiseField(12345, 5);
  const wide = K.noiseField(3, 4, 96, 32);
  return {
    stones: f64s(SD_STONE_POS.flatMap((p) => [p.x, p.z])),
    islands,
    noise: f64s(Array.from({ length: 200 }, (_, k) => noise(k * 0.71, k * 1.37 - 20))),
    wide: f64s(Array.from({ length: 200 }, (_, k) => wide(k * 2.1, k * 0.3))),
    bayer: f64s(Array.from({ length: 64 }, (_, k) => K.bayer(k % 8, (k >> 3) - 3))),
    paint: paintSampler(),
    course: {
      kinds: SD_COURSE.steps.map((s) => s.kind),
      steps: f64s(SD_COURSE.steps.flatMap((s) => [s.i, s.span, s.x, s.y, s.z, s.w, s.d, s.amp, s.period, s.phase, s.beat])),
      checkpoints: f64s(SD_COURSE.checkpoints.flatMap((c) => [c.x, c.y, c.z, c.r])),
      end: SD_COURSE.end,
    },
    gusts: Array.from({ length: 40 }, (_, k) => { const g = gustAt(k * 0.37 - 3); return [g.push, g.warn]; }),
  };
}
