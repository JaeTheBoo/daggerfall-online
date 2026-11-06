// @ts-check
// The game's own first-person weapon frames: the forge's renders (tools/sprite-forge/fpforge.py), worn in place of
// the classic WEAPON*.CIF frames. Each is read back into the classic frame's own form, a picture of palette indices,
// so everything after it treats it as the classic frame: the metal dye, the mirror, the widget, the glow.
//
// The forge renders a weapon's metal grey and nothing else grey. So a grey texel goes to the palette's metal band (the
// 16 indices ChangeDye recolours by material), its nearest step; any other colour goes to its nearest palette colour
// outside the band, which no dye touches. The palette is the player's own.

import { METAL_DYE_BAND } from '../characters/dyes.js';
import { oklab, HUE_WEIGHT } from '../world/dfLook.js';
import { forgeWeaponPicture } from '../systems/studioArt/studioArt.js';

/** What a left-hand frame's set is named with after it (tools/sprite-forge/fpleft.py): `Left`, `IronLeft`. */
export const LEFT_HAND = 'Left';

/** The metal band's indices. */
const BAND = Array.from({ length: 16 }, (_, i) => METAL_DYE_BAND + i);
const inBand = (/** @type {number} */ i) => i >= METAL_DYE_BAND && i < METAL_DYE_BAND + 16;

/**
 * A forge frame (`{ width, height, data }`, RGBA rows top first) as palette indices: clear below half alpha, grey into
 * the metal band, every other colour to its nearest palette colour outside it (OKLab, hue weighed as DF-LOOK weighs it).
 * @param {{ width: number, height: number, data: Uint8Array | Uint8ClampedArray }} pic
 * @param {{ getRed(i: number): number, getGreen(i: number): number, getBlue(i: number): number }} palette
 * @returns {{ width: number, height: number, data: Uint8Array }}
 */
export function snapForgeFrame(pic, palette) {
  const lab = new Float32Array(256 * 3);
  for (let i = 1; i < 256; i++) lab.set(oklab(palette.getRed(i), palette.getGreen(i), palette.getBlue(i)), i * 3);
  /** @type {Map<number, number>} */
  const seen = new Map();
  const nearest = (/** @type {number} */ r, /** @type {number} */ g, /** @type {number} */ b) => {
    const key = (r << 16) | (g << 8) | b;
    let best = seen.get(key);
    if (best !== undefined) return best;
    if (r === g && g === b) {
      let bestD = Infinity;
      for (const i of BAND) {
        const d = (palette.getRed(i) - r) ** 2 + (palette.getGreen(i) - g) ** 2 + (palette.getBlue(i) - b) ** 2;
        if (d < bestD) [bestD, best] = [d, i];
      }
    } else {
      const [L, A, B] = oklab(r, g, b);
      let bestD = Infinity;
      for (let i = 1; i < 256; i++) {
        if (inBand(i)) continue;
        const dl = L - lab[i * 3], da = A - lab[i * 3 + 1], db = B - lab[i * 3 + 2];
        const d = dl * dl + HUE_WEIGHT * HUE_WEIGHT * (da * da + db * db);
        if (d < bestD) [bestD, best] = [d, i];
      }
    }
    seen.set(key, /** @type {number} */ (best));
    return /** @type {number} */ (best);
  };
  const data = new Uint8Array(pic.width * pic.height);
  for (let t = 0; t < data.length; t++) {
    const o = t * 4;
    if (pic.data[o + 3] < 128) continue;   // index 0: a CIF frame's clear texel
    data[t] = nearest(pic.data[o], pic.data[o + 1], pic.data[o + 2]);
  }
  return { width: pic.width, height: pic.height, data };
}

/**
 * The forge's frames of a weapon file, asked at once (`forged[record][frame]`): each snapped to palette indices, or null
 * where it has none or its picture is not the size of `shape`'s frame. `ask` gives `metal`'s own frame where the forge
 * made one, else the shared one - or, `exact`, its own alone (a layer over another). `metal` may be one a record.
 * @param {string} file @param {any} palette @param {string | null | ((record: number) => string | null)} [metal]
 * @param {{ recordCount: number, getFrameCount(r: number): number, getSize(r: number): { width: number, height: number } }} shape
 * @param {(file: string, record: number, frame: number, metal?: string | null, how?: { exact?: boolean }) => Promise<any>} [ask]
 * @param {boolean} [exact] */
export async function forgeBitmaps(file, shape, palette, ask = forgeWeaponPicture, metal = null, exact = false) {
  /** @type {Array<Array<{ width: number, height: number, data: Uint8Array } | null>>} */
  const out = [];
  const asks = [];
  for (let r = 0; r < shape.recordCount; r++) {
    const { width, height } = shape.getSize(r);
    /** @type {Array<{ width: number, height: number, data: Uint8Array } | null>} */
    const row = Array.from({ length: shape.getFrameCount(r) }, () => null);
    out.push(row);
    const set = typeof metal === 'function' ? metal(r) : metal;
    if (exact && !set) continue;
    for (let f = 0; f < row.length; f++) {
      asks.push(Promise.resolve(ask(file, r, f, set, { exact })).then(
        (pic) => { if (pic && palette && pic.width === width && pic.height === height) row[f] = snapForgeFrame(pic, palette); },
        () => {},
      ));
    }
  }
  await Promise.all(asks);
  return out;
}
