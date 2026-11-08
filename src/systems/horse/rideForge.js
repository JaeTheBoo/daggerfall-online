// @ts-check
// The ride's forged frames: the Courser, the Morrowind lane's horse, as its rider sees it from the saddle
// (tools/sprite-forge/fpride.py), in place of Daggerfall's riding picture (MRED00I0.CFA). A frame stands, walks or
// gallops; each gait's frames are its stride, and the riding animator's clock steps them as it steps the classic four.
// The frames are drawn by the classic picture's own law (riding.js ridingRect): on the screen's foot, in its middle, its
// texels 0.8 as wide as tall. The cart's picture (MRED01I0.CFA) is forged the same way, the horse in its driving harness.
// A coat is dyed on the 3D horse's own texels (world/horseModel.js horseTexelMap): each frame's coat map names the
// texel every coat pixel shows, so a marking sits on the hide where the 3D horse wears it and moves with the head.

import { snapForgeFrame } from '../../combat/forgeFrames.js';
import { frameToColor32 } from '../../combat/fpsWeapon.js';
import { decodePng } from '../textureReplacement.js';
import { APP_ROOT } from '../appRoot.js';
import {
  recolorHorse,
  lookSuffix,
  dyeHorseTexelRows,
  dyeHorseHairRows,
  dyesPoints,
  horseLookOfCode,
  horseLookCode,
} from './horseCoats.js';
import { HORSE_MODEL_URL, HORSE_PICTURE_URLS, horseTexelMap } from '../../world/horseModel.js';
import { RUN_SETS } from '../../combat/runForge.js';

/** Where the frames are served from. */
export const RIDE_FORGE_DIR = 'art/ride/';
/** Each gait's frames: the stand's one, and the walk's and the gallop's four, the animator's clock's. */
export const RIDE_GAITS = Object.freeze({ stand: 1, walk: 4, gallop: 4 });
/** The one canvas every frame is cut on: as wide as the horse reaches on the screen in any frame, from the highest row
 *  it reaches to the screen's foot (fpride.py `canvas_of`). */
export const RIDE_CANVAS = Object.freeze({ width: 170, height: 130 });

/** Frame `k` of `gait`, as served. */
export const rideFrameFile = (gait, k) => `${RIDE_FORGE_DIR}RIDE_${gait}-${k}.png`;

/** Frame `k` of `gait`'s coat map, as served: each coat pixel's texel of the 3D horse's coat, its column in red and its
 *  row in green, drawn where the coat shows (not the mane). */
export const rideCoatFile = (gait, k) => `${RIDE_FORGE_DIR}RIDE_${gait}-${k}_uv.png`;

/** Every forged frame, as served. */
export const rideFrameFiles = () =>
  Object.entries(RIDE_GAITS).flatMap(([gait, n]) => Array.from({ length: n }, (_, k) => rideFrameFile(gait, k)));
/** The cart's frame `k` of `gait`, as served: the same eye and gaits, the horse in the Small Cart's driving harness. */
export const cartFrameFile = (gait, k) => `${RIDE_FORGE_DIR}CART_${gait}-${k}.png`;
/** Every forged frame of the cart, as served. */
export const cartFrameFiles = () =>
  Object.entries(RIDE_GAITS).flatMap(([gait, n]) => Array.from({ length: n }, (_, k) => cartFrameFile(gait, k)));
/** Every forged frame's coat map, in the frames' order. */
export const rideCoatFiles = () =>
  Object.entries(RIDE_GAITS).flatMap(([gait, n]) => Array.from({ length: n }, (_, k) => rideCoatFile(gait, k)));
/** The rider's right hand on its rein in frame `k` of `gait` (rideHands.js), as served: `set` an armour set's gauntlets
 *  (`_Iron`), none the leather glove's. */
export const rideHandsFile = (gait, k, set = null) =>
  `${RIDE_FORGE_DIR}RIDE_${gait}-${k}_hands${set ? `_${set}` : ''}.png`;
/** Every hands frame, the leather glove's and each set's the running hands wear, each set's in the frames' order. */
export const rideHandsFiles = () =>
  [null, ...RUN_SETS].flatMap((set) =>
    Object.entries(RIDE_GAITS).flatMap(([gait, n]) => Array.from({ length: n }, (_, k) => rideHandsFile(gait, k, set))),
  );
/** The hands' one canvas: centred on the screen's middle, from the highest row a hand reaches to the screen's foot
 *  (fpreins.py), so the right hand mirrored over the same box is the left. */
export const RIDE_HANDS_CANVAS = Object.freeze({ width: 332, height: 65 });
/** Every file the forged ride is served as. */
export const rideForgeFiles = () => [...rideFrameFiles(), ...rideCoatFiles(), ...rideHandsFiles(), ...cartFrameFiles()];

/** How far each gait's frames are eased toward one height: a frame sunk this share of the rows its ears stand above the
 *  gait's lowest-eared frame. The forged gallop lifts the ears 45 rows between frames at eight a second, where
 *  Daggerfall's riding picture (MRED00I0.CFA) keeps them within a row; sinking never leaves a gap under the neck. */
export const RIDE_EASE = Object.freeze({ stand: 0, walk: 0, gallop: 0.5 });

/** The highest row a frame draws on. @param {{ width: number, height: number, data: Uint8Array }} pic */
export function topRowOf(pic) {
  for (let y = 0; y < pic.height; y++)
    for (let x = 0; x < pic.width; x++) if (pic.data[(y * pic.width + x) * 4 + 3]) return y;
  return pic.height;
}

/** Each gait's frames' sinks, canvas rows, from their top rows (`tops`, in the frames' order). */
export function rideSinks(/** @type {number[]} */ tops, ease = RIDE_EASE) {
  /** @type {Record<string, number[]>} */
  const sinks = {};
  let at = 0;
  for (const [gait, n] of Object.entries(RIDE_GAITS)) {
    const own = tops.slice(at, at + n),
      low = Math.max(...own),
      share = /** @type {any} */ (ease)[gait] ?? 0;
    sinks[gait] = own.map((top) => Math.round((low - top) * share));
    at += n;
  }
  return sinks;
}

/** Where a dyed channel starts to bend toward white rather than stop at it, and the most a texel's light is carried by. */
export const DYE_KNEE = 190;
const RELIGHT_MAX = 4;
/** A channel past the knee, bent toward white: a pale coat keeps its light and shade instead of flattening to white. */
const knee = (/** @type {number} */ value) =>
  value <= DYE_KNEE ? value : DYE_KNEE + (255 - DYE_KNEE) * (1 - Math.exp(-(value - DYE_KNEE) / (255 - DYE_KNEE)));

/** A colour's light, as the dye weighs it, and its saturation (0 grey .. 1 pure). */
const lightOf = (/** @type {ArrayLike<number>} */ rgba, /** @type {number} */ at) =>
  (rgba[at] + rgba[at + 1] + rgba[at + 2]) / 3;
const satOf = (/** @type {ArrayLike<number>} */ rgba, /** @type {number} */ at) => {
  const hi = Math.max(rgba[at], rgba[at + 1], rgba[at + 2]);
  return hi ? (hi - Math.min(rgba[at], rgba[at + 1], rgba[at + 2])) / hi : 0;
};
/** Below this saturation a dyed pixel is laid exactly grey, so the palette gives it a grey and never a tinted white. */
const GREY_UNDER = 0.06;

/**
 * A forged frame dyed by its coat map: each coat pixel is the texel it shows, dyed, lit as the frame lights that texel
 * in the bay (the pixel's light over the bay texel's). The grade's tint (the bay's hue moved toward Daggerfall's) is
 * carried as far as the dyed texel is coloured like a coat, so a bay pixel stays as drawn, a chestnut warms with it,
 * and white, grey and black keep their own hue. `bay` and `dyed` are the coat's RGBA texels, `width` texels a row.
 * @param {{ width: number, height: number, data: Uint8Array }} pic @param {{ data: Uint8Array }} map
 * @param {Uint8Array} bay @param {Uint8Array} dyed @param {number} width
 */
export function dyeRideFrame(pic, map, bay, dyed, width) {
  const out = new Uint8Array(pic.data);
  for (let at = 0; at < out.length; at += 4) {
    if (!pic.data[at + 3] || !map.data[at + 3]) continue;
    const texel = (map.data[at + 1] * width + map.data[at]) * 4;
    if (dyed[texel] === bay[texel] && dyed[texel + 1] === bay[texel + 1] && dyed[texel + 2] === bay[texel + 2])
      continue;
    const lit = Math.min(RELIGHT_MAX, lightOf(pic.data, at) / Math.max(8, lightOf(bay, texel)));
    const tinted = Math.min(1, satOf(dyed, texel) / Math.max(0.05, satOf(bay, texel)));
    for (let k = 0; k < 3; k++) {
      const tint = Math.min(
        RELIGHT_MAX,
        Math.max(1 / RELIGHT_MAX, pic.data[at + k] / Math.max(8, bay[texel + k]) / Math.max(lit, 1e-3)),
      );
      out[at + k] = Math.round(Math.min(255, knee(dyed[texel + k] * lit * tint ** tinted)));
    }
    if (satOf(out, at) < GREY_UNDER) out[at] = out[at + 1] = out[at + 2] = Math.round(lightOf(out, at));
  }
  return { width: pic.width, height: pic.height, data: out };
}

/** Under this saturation a pixel off the coat map is the mane's hair (the bridle's leather is coloured); a strand at
 *  least MANE_MIN_PX big is the mane, and a fleck it all but surrounds (MANE_FILL of its eight neighbours) is too. */
const MANE_SAT = 0.2,
  MANE_MIN_PX = 40,
  MANE_FILL = 5;

/** The mane's pixels in a forged frame: 1 where the hair is. @param {{ width: number, height: number, data: Uint8Array }} pic
 *  @param {{ data: Uint8Array }} map */
export function rideManeMask(pic, map) {
  const { width: w, height: tall, data } = pic,
    n = w * tall;
  const hair = new Uint8Array(n);
  for (let i = 0; i < n; i++) if (data[i * 4 + 3] && !map.data[i * 4 + 3] && satOf(data, i * 4) < MANE_SAT) hair[i] = 1;
  const mask = new Uint8Array(n),
    seen = new Uint8Array(n);
  const around = (/** @type {number} */ i, /** @type {(next: number) => void} */ fn) => {
    const x = i % w,
      y = (i / w) | 0;
    for (let dy = -1; dy <= 1; dy++)
      for (let dx = -1; dx <= 1; dx++) {
        const x1 = x + dx,
          y1 = y + dy;
        if ((dx || dy) && x1 >= 0 && y1 >= 0 && x1 < w && y1 < tall) fn(y1 * w + x1);
      }
  };
  for (let i = 0; i < n; i++) {
    if (!hair[i] || seen[i]) continue;
    const run = [i],
      stack = [i];
    seen[i] = 1;
    while (stack.length)
      around(/** @type {number} */ (stack.pop()), (next) => {
        if (hair[next] && !seen[next]) {
          seen[next] = 1;
          run.push(next);
          stack.push(next);
        }
      });
    if (run.length >= MANE_MIN_PX) for (const k of run) mask[k] = 1;
  }
  const flecks = [];
  for (let i = 0; i < n; i++) {
    if (mask[i] || !data[i * 4 + 3] || map.data[i * 4 + 3]) continue;
    let near = 0;
    around(i, (next) => {
      near += mask[next];
    });
    if (near >= MANE_FILL) flecks.push(i);
  }
  for (const i of flecks) mask[i] = 1;
  return mask;
}

/** A forged frame's mane in mount look `mount` (horseCoats.js HORSE_MOUNTS), painted as the 3D horse's hair picture is
 *  (horseCoats.js dyeHorseHairRows); the rest of the frame as it was. */
export function dyeRideMane(
  /** @type {{ width: number, height: number, data: Uint8Array }} */ pic,
  /** @type {{ data: Uint8Array }} */ map,
  /** @type {number} */ mount,
) {
  const painted = new Uint8Array(pic.data);
  dyeHorseHairRows(pic.data, painted, pic.width, mount, 0, pic.height);
  const mask = rideManeMask(pic, map),
    out = new Uint8Array(pic.data);
  for (let i = 0; i < mask.length; i++) if (mask[i]) for (let k = 0; k < 3; k++) out[i * 4 + k] = painted[i * 4 + k];
  return { width: pic.width, height: pic.height, data: out };
}

/** The 3D horse's coat and its texel map, read as its rig reads them, once. */
let _coat = /** @type {Promise<{ bay: Uint8Array, width: number, height: number, map: any }> | null} */ (null);
function horseCoat(decode = decodePng) {
  _coat ??= (async () => {
    const [bake, bytes] = await Promise.all([
      fetch(HORSE_MODEL_URL).then((response) => response.json()),
      fetch(HORSE_PICTURE_URLS.body).then((response) => response.arrayBuffer()),
    ]);
    const body = await decode(new Uint8Array(bytes));
    return {
      bay: body.data,
      width: body.width,
      height: body.height,
      map: horseTexelMap(bake, body.width, body.height),
    };
  })();
  _coat.catch(() => {
    _coat = null;
  });
  return _coat;
}

/** The coat's texels in look `look`, dyed as the 3D horse dyes them: `{ bay, dyed, width }`. */
export async function coatInLook(look, coat = horseCoat) {
  const { bay, width, height, map } = await coat();
  const dyed = new Uint8Array(bay);
  dyeHorseTexelRows(bay, dyed, width, horseLookOfCode(look), map, 0, height);
  return { bay, dyed, width };
}

/** A forged frame's bytes, fetched from the build beside the page. */
export async function fetchRideFrame(file) {
  const response = await fetch(
    new URL(file, APP_ROOT ?? globalThis.document?.baseURI ?? 'https://invalid.invalid/').href,
  );
  if (!response.ok) throw new Error(`${file}: ${response.status}`);
  return new Uint8Array(await response.arrayBuffer());
}

/**
 * The forged ride in the horse's look `look` (a look code, horseCoats.js): every frame dyed on the coat's texels
 * (`dyeRideFrame`), snapped to the player's palette and uploaded under its own record. All or nothing: null when a frame
 * or its coat map will not load or is not the canvas's size, so the classic picture stands in. Where the 3D horse's coat
 * will not load, a look is dyed as the classic picture is. `cart` loads the cart's frames instead, never dyed (riding.js
 * `ridingLook`), so they have no coat maps. `fetchArt`, `decode` and `coat` are the doors a test comes through.
 * @returns {Promise<{ forged: true, fileName: string, width: number, height: number, frames: any[], gaits: Record<string, any[]>, sinks: Record<string, number[]>, look: number, records: string[] } | null>}
 */
export async function loadRideForgeArt(
  palette,
  renderer,
  look = 0,
  { fetchArt = fetchRideFrame, decode = decodePng, coat = undefined, cart = false } = {},
) {
  if (!renderer || !palette) return null;
  let pics, maps;
  if (cart) look = 0;
  const load = (files) =>
    Promise.all(
      files.map(async (file) => {
        const pic = await decode(await fetchArt(file));
        if (pic?.width !== RIDE_CANVAS.width || pic?.height !== RIDE_CANVAS.height)
          throw new Error(`${file}: not the canvas's size`);
        return { file, pic };
      }),
    );
  try {
    [pics, maps] = await Promise.all([
      load(cart ? cartFrameFiles() : rideFrameFiles()),
      cart ? [] : load(rideCoatFiles()),
    ]);
  } catch (e) {
    console.warn('[riding] the forged ride would not load; the classic picture stands in', e?.message ?? e);
    return null;
  }
  let dye = null;
  if (horseLookCode(horseLookOfCode(look))) {
    try {
      dye = await coatInLook(look, coat);
    } catch (e) {
      console.warn("[riding] the 3D horse's coat would not load; the look is dyed on the picture", e?.message ?? e);
    }
  }
  const records = pics.map(({ file }) => `ride:${file}${lookSuffix(look)}`); // a cart's are its own files'
  const mount = horseLookOfCode(look).mount;
  const frames = pics.map(({ pic }, i) => {
    let own = dye ? dyeRideFrame(pic, maps[i].pic, dye.bay, dye.dyed, dye.width) : pic;
    if (dye && dyesPoints(mount)) own = dyeRideMane(own, maps[i].pic, mount); // the picture's own dye (below) paints its points
    let c32 = frameToColor32(snapForgeFrame(own, palette), palette, null);
    if (!dye) c32 = recolorHorse(c32, look, { bottomFirst: false, legs: false, tack: false });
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
    sinks: rideSinks(pics.map(({ pic }) => topRowOf(pic))),
    look,
    records,
  };
}

/** How many of its canvas rows the picture a mount shows this frame is sunk (RIDE_EASE); the classic picture's none. */
export function ridingSink(art, frame, { standing = false, walking = false } = {}) {
  const strip = art?.sinks ? (standing ? art.sinks.stand : walking ? art.sinks.walk : art.sinks.gallop) : null;
  return strip?.length ? strip[standing ? 0 : frame % strip.length] : 0;
}

/** The picture a mount shows this frame: a forged ride's stand while still, its walk's or its gallop's frame at the
 *  animator's `frame` on the move; the classic picture's `frame` of its four. */
export function ridingFrame(art, frame, { standing = false, walking = false } = {}) {
  if (!art?.gaits) return art?.frames?.[frame];
  const strip = standing ? art.gaits.stand : walking ? art.gaits.walk : art.gaits.gallop;
  return strip[standing ? 0 : frame % strip.length];
}
