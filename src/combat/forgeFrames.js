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

/** Each file's records the forge draws on a canvas grown past the classic record's (tools/sprite-forge/fpforge.py
 *  `cut`, a spec record's `grow`): its width and height. The grown canvas keeps the record's foot and the side its row of
 *  the table aligns it by, so the frame drawn at its own size stands where the classic one does and nothing is cut: a
 *  staff's head is broader than Daggerfall's plain pole, a metal's battleaxe, warhammer or flail head rises past it. */
export const FORGE_GROWN = Object.freeze({
  'WEAPON01.CIF': Object.freeze({ 0: Object.freeze([67, 144]), 1: Object.freeze([119, 200]), 2: Object.freeze([289, 200]),
    3: Object.freeze([320, 191]), 4: Object.freeze([320, 191]), 5: Object.freeze([286, 200]), 6: Object.freeze([100, 162]) }),
  'WEAPON06.CIF': Object.freeze({ 3: Object.freeze([320, 163]), 4: Object.freeze([320, 163]) }),
  'WEAPON07.CIF': Object.freeze({ 0: Object.freeze([86, 110]), 3: Object.freeze([320, 147]), 4: Object.freeze([320, 147]),
    6: Object.freeze([180, 166]) }),
  'WEAPON08.CIF': Object.freeze({ 0: Object.freeze([76, 200]), 6: Object.freeze([201, 195]) }),
});
/** The grown canvas of `file`'s `record`, or null. @param {string} file @param {number} record */
export const forgeGrownSize = (file, record) =>
  /** @type {Record<string, Record<number, readonly number[]>>} */ (FORGE_GROWN)[String(file).toUpperCase()]?.[record] ?? null;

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
  const nearest = (/** @type {number} */ red, /** @type {number} */ green, /** @type {number} */ blue) => {
    const key = (red << 16) | (green << 8) | blue;
    let best = seen.get(key);
    if (best !== undefined) return best;
    if (red === green && green === blue) {
      let bestD = Infinity;
      for (const i of BAND) {
        const distance = (palette.getRed(i) - red) ** 2 + (palette.getGreen(i) - green) ** 2 + (palette.getBlue(i) - blue) ** 2;
        if (distance < bestD) [bestD, best] = [distance, i];
      }
    } else {
      const [lightness, axisA, axisB] = oklab(red, green, blue);
      let bestD = Infinity;
      for (let i = 1; i < 256; i++) {
        if (inBand(i)) continue;
        const diffL = lightness - lab[i * 3], diffA = axisA - lab[i * 3 + 1], diffB = axisB - lab[i * 3 + 2];
        const distance = diffL * diffL + HUE_WEIGHT * HUE_WEIGHT * (diffA * diffA + diffB * diffB);
        if (distance < bestD) [bestD, best] = [distance, i];
      }
    }
    seen.set(key, /** @type {number} */ (best));
    return /** @type {number} */ (best);
  };
  const data = new Uint8Array(pic.width * pic.height);
  for (let texel = 0; texel < data.length; texel++) {
    const offset = texel * 4;
    if (pic.data[offset + 3] < 128) continue;   // index 0: a CIF frame's clear texel
    data[texel] = nearest(pic.data[offset], pic.data[offset + 1], pic.data[offset + 2]);
  }
  return { width: pic.width, height: pic.height, data };
}

/**
 * The forge's frames of a weapon file, asked at once (`forged[record][frame]`): each snapped to palette indices, or null
 * where it has none or its picture is neither the size of `shape`'s frame nor the record's grown canvas
 * (`FORGE_GROWN`). A record's frames are all one size: where only some come at the grown canvas, those are dropped.
 * `ask` gives `metal`'s own frame where the forge made one, else the shared one - or, `exact`, its own alone (a layer
 * over another). `metal` may be one a record.
 * @param {string} file @param {any} palette @param {string | null | ((record: number) => string | null)} [metal]
 * @param {{ recordCount: number, getFrameCount(r: number): number, getSize(r: number): { width: number, height: number } }} shape
 * @param {(file: string, record: number, frame: number, metal?: string | null, how?: { exact?: boolean }) => Promise<any>} [ask]
 * @param {boolean} [exact] */
export async function forgeBitmaps(file, shape, palette, ask = forgeWeaponPicture, metal = null, exact = false) {
  /** @type {Array<Array<{ width: number, height: number, data: Uint8Array } | null>>} */
  const out = [];
  const asks = [];
  for (let record = 0; record < shape.recordCount; record++) {
    const { width, height } = shape.getSize(record);
    const grown = forgeGrownSize(file, record);
    /** @type {Array<{ width: number, height: number, data: Uint8Array } | null>} */
    const row = Array.from({ length: shape.getFrameCount(record) }, () => null);
    out.push(row);
    const set = typeof metal === 'function' ? metal(record) : metal;
    if (exact && !set) continue;
    const fits = (/** @type {any} */ pic) => (pic.width === width && pic.height === height) || (!!grown && pic.width === grown[0] && pic.height === grown[1]);
    for (let frame = 0; frame < row.length; frame++) {
      asks.push(Promise.resolve(ask(file, record, frame, set, { exact })).then(
        (pic) => { if (pic && palette && fits(pic)) row[frame] = snapForgeFrame(pic, palette); },
        () => {},
      ));
    }
  }
  await Promise.all(asks);
  out.forEach((row, record) => {
    const grown = forgeGrownSize(file, record);
    const isGrown = (/** @type {any} */ bmp) => !!grown && !!bmp && bmp.width === grown[0] && bmp.height === grown[1];
    if (row.some(isGrown) && !row.every(isGrown)) row.forEach((bmp, frame) => { if (isGrown(bmp)) row[frame] = null; });
  });
  return out;
}

/**
 * The size a record is drawn at: its forge frames' (`row`, forgeBitmaps') where every frame of it is the forge's at a
 * grown canvas and nothing else stands in for one (`others`: a mod's frame, a layered one), else the classic `size`.
 * Answers that size and the frames drawn at it: a grown frame where the record keeps its classic size is not drawn.
 * @param {Array<{ width: number, height: number } | null>} row @param {{ width: number, height: number }} size
 * @param {any[]} [others] @returns {{ width: number, height: number, row: Array<any> }}
 */
export function forgedRecord(row, size, others = []) {
  const grown = row.length > 0 && row.every((bmp) => bmp && (bmp.width !== size.width || bmp.height !== size.height));
  if (grown && !others.some(Boolean)) return { width: /** @type {any} */ (row[0]).width, height: /** @type {any} */ (row[0]).height, row };
  return { width: size.width, height: size.height, row: row.map((bmp) => (bmp && bmp.width === size.width && bmp.height === size.height ? bmp : null)) };
}
