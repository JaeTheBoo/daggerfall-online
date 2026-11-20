// What the renderer passes pick and build, through the JS: the spectral flats' maps (setSpectral, getColor32 at the
// spectral alpha, getSpectralEmissionColors32), TextureReader.IsEmissive, the classic sky's panoramas
// (render/skyRenderer.js) by frame, the night IMGs with their stars, the frame for a minute of the day
// (world/worldClock.js skyFrameForTime) and .NET's Random (formats/netRuntime.js). Hashes only.
import { TextureFile } from '../../../src/formats/textureFile.js';
import { SkyFile } from '../../../src/formats/skyFile.js';
import { ImgFile } from '../../../src/formats/imgFile.js';
import { NetRandom } from '../../../src/formats/netRuntime.js';
import { isEmissive } from '../../../src/world/emissiveTextures.js';
import { skyFrameForTime } from '../../../src/world/worldClock.js';
import { buildDaySkyPanorama, buildNightSkyPanorama, nightSkyImageName } from '../../../src/render/skyRenderer.js';
import { fnv, readArena2 } from './_util.mjs';
import { palette } from './_image.mjs';

/** The day frames hashed: both halves of the morning, the swap at 32 and the last afternoon frame. */
export const DAY_FRAMES = [0, 17, 31, 32, 45, 63];
export const SKIES = [0, 16, 27];

// shared.js applyNightStars and its constants, restated: importing scenes/shared.js needs the generated
// src/firstVisitPins.js, which a client-rs worktree does not have. The Rust test holds the same rule.
const STAR_CHANCE = 0.004;
const STAR_COLOR_INDICES = [16, 32, 74, 105, 112, 120];
function applyNightStars(data, random) {
  for (let i = 0; i < data.length; i++) {
    const index = data[i];
    if (index > 16 && index < 32 && random.nextDouble() < STAR_CHANCE) {
      data[i] = STAR_COLOR_INDICES[random.next(0, STAR_COLOR_INDICES.length)];
    }
  }
}

export default function (arena2) {
  const pal = palette(arena2, 'ART_PAL.COL');
  const spectral = {};
  for (const archive of [273, 278]) {
    const name = `TEXTURE.${archive}`;
    const t = new TextureFile();
    t.load(readArena2(arena2, name), name, pal);
    for (const record of [0, 5]) {
      const spec = { ...t.getDFBitmap(record, 0) };
      spec.data = spec.data.slice();
      t.setSpectral(spec);
      const albedo = t.getColor32(spec, 0, 0, TextureFile.SPECTRAL_EYES_PATCHED, TextureFile.SPECTRAL_ALPHA);
      const emission = t.getSpectralEmissionColors32(spec, albedo, 0, TextureFile.SPECTRAL_EYES_PATCHED, [255, 0, 0], [0, 0, 0]);
      spectral[`${archive}/${record}`] = { albedo: fnv(albedo.colors), emission: fnv(emission.colors), width: emission.width };
    }
  }
  const emissive = [];
  for (let a = 0; a < 512; a++) for (let r = 0; r < 64; r++) if (isEmissive(a, r)) emissive.push([a, r]);
  const day = {};
  for (const index of SKIES) {
    const name = SkyFile.indexToFileName(index);
    const f = new SkyFile();
    f.load(readArena2(arena2, name), name);
    day[name] = DAY_FRAMES.map((frame) => {
      const p = buildDaySkyPanorama(f, frame);
      return { colors: fnv(p.colors), width: p.width, clear: p.clearColor, fill: p.fillColor };
    });
  }
  const night = {};
  const random = new NetRandom(0);   // one for the sky's life: each night continues the sequence
  for (const index of [3, 9, 17, 27]) {
    const name = nightSkyImageName(index);
    const img = new ImgFile();
    img.load(readArena2(arena2, name), name);
    img.palette = palette(arena2, img.paletteName);
    const bmp = img.getDFBitmap(0, 0);
    applyNightStars(bmp.data, random);
    const p = buildNightSkyPanorama(img.getColor32(bmp, -1));
    night[`${index}`] = { name, colors: fnv(p.colors), width: p.width, height: p.height, clear: p.clearColor, fill: p.fillColor };
  }
  const frames = [];
  for (let m = 0; m < 1440; m += 7) frames.push(skyFrameForTime(m));
  const r = new NetRandom(0);
  const doubles = Array.from({ length: 8 }, () => r.nextDouble());
  const r7 = new NetRandom(7);
  const nexts = Array.from({ length: 8 }, () => r7.next(0, 6));
  return { spectral, emissive, day, night, frames, doubles, nexts };
}
