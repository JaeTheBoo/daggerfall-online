// The Elite Gates' air and fall (src/world/eliteGates/egAtmos.js EG_ATMOS, egUnderside.js's fall camera): each band's
// air as the JS holds it, and the fall's eye, view and projection over a sweep of times and aspects (Float32, as the
// stair's veil keeps them), and the Weir Key's painted picture (egKeyArt.js). Procedural: no ARENA2 bytes are read. Matched by crates/dfo-scene/tests/egair.rs.
import './_worldpins.mjs';
import { EG_ATMOS, egAtmosOf } from '../../../src/world/eliteGates/egAtmos.js';
import { egKeyArt } from '../../../src/world/eliteGates/egKeyArt.js';
import { fnv } from './_util.mjs';
import { egFallCamera, egFallDepth, egFallPitch, EG_FALL_SPAN } from '../../../src/world/eliteGates/egUnderside.js';

export default async function () {
  const fall = [];
  for (const t of [-1, 0, 0.05, 0.3, 0.7, 1, 1.4, 2, 2.79, 2.8, 4, 9])
    for (const aspect of [16 / 9, 0.5, 0, -1]) {
      const cam = egFallCamera(t, aspect, { eye: new Float32Array(3), view: new Float32Array(16), proj: new Float32Array(16) });
      fall.push({ t, aspect, depth: egFallDepth(t), pitch: egFallPitch(t), eye: [...cam.eye], view: [...cam.view], proj: [...cam.proj] });
    }
  const key = egKeyArt();
  return { key: { w: key.width, h: key.height, rgba: fnv(key.colors) }, atmos: EG_ATMOS, clamp: [-2, 0, 3, 7].map((b) => EG_ATMOS.indexOf(egAtmosOf(b))), span: EG_FALL_SPAN, fall };
}
