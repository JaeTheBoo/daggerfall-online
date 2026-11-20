// Makes ocean_abyss.json from the JS (scenes/oceanHolesAbyss.js presentation's own sums, over world/oceanHoles.js).
// Run from the repo root: node client-rs/crates/dfo-hosts/src/halls/testdata/ocean_abyss.mjs
import { writeFileSync } from 'node:fs';
import {
  getMidpointColor, getScaledSliderValue, ABYSS_FOG_COLOR, ABYSS_AMBIENT_LIGHT, ABYSS_FOG_BLEND_AT_MIDPOINT, ABYSS_FOG_DENSITY_AT_MIDPOINT,
} from '../../../../../../src/world/oceanHoles.js';
import { colorLerp } from '../../../../../../src/systems/mathf.js';

const f32 = Math.fround, BLACK = [0, 0, 0, 1];
const out = [];
for (const dark of [0, 0.2, 0.5, 0.77, 1])
  for (const intensity of [0, 0.5, 0.9])
    for (const scale of [0.8, 1.6]) {
      const fog = [f32(0.1), f32(0.3), f32(0.4), 1], amb = [f32(0.2), f32(0.18), f32(0.25), 1];
      const midpoint = colorLerp(fog, ABYSS_FOG_COLOR, ABYSS_FOG_BLEND_AT_MIDPOINT);
      const ambient = getMidpointColor(dark, amb, ABYSS_AMBIENT_LIGHT, BLACK);
      out.push({ fog, amb, dark, intensity, scale, want: {
        fogColor: getMidpointColor(dark, fog, midpoint, BLACK),
        fogDensityMax: getScaledSliderValue(intensity, ABYSS_FOG_DENSITY_AT_MIDPOINT),
        dungeonAmbient: ambient,
        renderAmbient: ambient.map((v) => f32(v * scale)),
      } });
    }
writeFileSync(new URL('./ocean_abyss.json', import.meta.url), JSON.stringify(out));
