// @ts-check
// The ride's forged frames: the Courser, the Morrowind lane's horse, as its rider sees it from the saddle
// (tools/sprite-forge/fpride.py), in place of Daggerfall's riding picture (MRED00I0.CFA). A frame stands, walks or
// gallops; each gait's frames are its stride, and the riding animator's clock steps them as it steps the classic four.
// The frames are drawn by the classic picture's own law (riding.js ridingRect): on the screen's foot, in its middle, its
// texels 0.8 as wide as tall. The cart keeps its own picture: no forged cart is drawn.

import { snapForgeFrame } from '../../combat/forgeFrames.js';
import { frameToColor32 } from '../../combat/fpsWeapon.js';
import { decodePng } from '../textureReplacement.js';
import { APP_ROOT } from '../appRoot.js';
import { recolorHorse, lookSuffix } from './horseCoats.js';

/** Where the frames are served from. */
export const RIDE_FORGE_DIR = 'art/ride/';
/** Each gait's frames: the stand's one, and the walk's and the gallop's four, the animator's clock's. */
export const RIDE_GAITS = Object.freeze({ stand: 1, walk: 4, gallop: 4 });
/** The one canvas every frame is cut on: as wide as the horse reaches on the screen in any frame, from the highest row
 *  it reaches to the screen's foot (fpride.py `canvas_of`). */
export const RIDE_CANVAS = Object.freeze({ width: 170, height: 130 });

/** Frame `k` of `gait`, as served. */
export const rideFrameFile = (gait, k) => `${RIDE_FORGE_DIR}RIDE_${gait}-${k}.png`;

/** Every forged frame, as served. */
export const rideForgeFiles = () =>
  Object.entries(RIDE_GAITS).flatMap(([gait, n]) => Array.from({ length: n }, (_, k) => rideFrameFile(gait, k)));

/** A forged frame's bytes, fetched from the build beside the page. */
async function fetchRideFrame(file) {
  const response = await fetch(
    new URL(file, APP_ROOT ?? globalThis.document?.baseURI ?? 'https://invalid.invalid/').href,
  );
  if (!response.ok) throw new Error(`${file}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

/**
 * The forged ride in the horse's look `look` (a look code, horseCoats.js): every frame snapped to the player's palette
 * and dyed as the classic picture is (no hoof and no saddle in it), uploaded under its own record. All or nothing: null
 * when a frame will not load or is not the canvas's size, so the classic picture stands in. `fetchArt` and `decode` are
 * the doors a test comes through.
 * @returns {Promise<{ forged: true, fileName: string, width: number, height: number, frames: any[], gaits: Record<string, any[]>, look: number, records: string[] } | null>}
 */
export async function loadRideForgeArt(
  palette,
  renderer,
  look = 0,
  { fetchArt = fetchRideFrame, decode = decodePng } = {},
) {
  if (!renderer || !palette) return null;
  let pics;
  try {
    pics = await Promise.all(
      rideForgeFiles().map(async (file) => {
        const pic = await decode(await fetchArt(file));
        if (pic?.width !== RIDE_CANVAS.width || pic?.height !== RIDE_CANVAS.height)
          throw new Error(`${file}: not the canvas's size`);
        return { file, pic };
      }),
    );
  } catch (e) {
    console.warn('[riding] the forged ride would not load; the classic picture stands in', e?.message ?? e);
    return null;
  }
  const records = pics.map(({ file }) => `ride:${file}${lookSuffix(look)}`);
  const frames = pics.map(({ pic }, i) => {
    const c32 = recolorHorse(frameToColor32(snapForgeFrame(pic, palette), palette, null), look, {
      bottomFirst: false,
      legs: false,
      tack: false,
    });
    return renderer.uploadTexture('img', records[i], c32, { clamp: true });
  });
  const gaits = {};
  let at = 0;
  for (const [gait, n] of Object.entries(RIDE_GAITS)) {
    gaits[gait] = frames.slice(at, at + n);
    at += n;
  }
  return {
    forged: true,
    fileName: RIDE_FORGE_DIR,
    width: RIDE_CANVAS.width,
    height: RIDE_CANVAS.height,
    frames,
    gaits,
    look,
    records,
  };
}

/** The picture a mount shows this frame: a forged ride's stand while still, its walk's or its gallop's frame at the
 *  animator's `frame` on the move; the classic picture's `frame` of its four. */
export function ridingFrame(art, frame, { standing = false, walking = false } = {}) {
  if (!art?.gaits) return art?.frames?.[frame];
  const strip = standing ? art.gaits.stand : walking ? art.gaits.walk : art.gaits.gallop;
  return strip[standing ? 0 : frame % strip.length];
}
