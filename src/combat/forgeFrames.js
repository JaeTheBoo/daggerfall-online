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
 * Whether two pictures lie on one canvas: one size, one place and, grown past Daggerfall's box, the box in one place.
 * @param {{ width: number, height: number, place?: number[], box?: number[] } | null | undefined} a
 * @param {{ width: number, height: number, place?: number[], box?: number[] } | null | undefined} b
 */
export const oneCanvas = (a, b) => !!a && !!b && a.width === b.width && a.height === b.height
  && a.place?.[0] === b.place?.[0] && a.place?.[1] === b.place?.[1] && String(a.box ?? '') === String(b.box ?? '');

/** A placed picture's place and box, to carry over onto what is made of it. @param {any} pic */
export const placeOf = (pic) => (pic?.place ? { place: pic.place, ...(pic.box ? { box: pic.box } : {}) } : {});

/**
 * A record's pictures as the game may draw them: a picture at the classic frame's size as it is, and pictures the forge
 * drew on a canvas of their own (`place`, fpforge.py's `placed`) or grown round the classic box (`box`, its `grown`)
 * only all together - every frame of the record placed, on one canvas - since a record is drawn at one size. A grown
 * picture's box is the classic frame's size. Any other placed picture is dropped (null).
 * @template {{ width: number, height: number, place?: number[], box?: number[] } | null} P
 * @param {P[]} row @param {{ width: number, height: number }} size the classic frame's @returns {P[]}
 */
export function placedRow(row, { width, height }) {
  const placed = row.filter((pic) => pic?.place && (!pic.box || (pic.box[2] === width && pic.box[3] === height)));
  if (!placed.length) return row.map((pic) => (pic && !pic.place && pic.width === width && pic.height === height ? pic : null));
  const [first] = placed;
  const one = placed.length === row.length && placed.every((pic) => oneCanvas(pic, first));
  return row.map((pic) => (!pic ? null : pic.place ? (one ? pic : null) : pic.width === width && pic.height === height ? pic : null));
}

/** The place a record's pictures share (placedRow's), or null: the classic frame's place. @param {any[]} row */
export const rowPlace = (row) => (row.length && row.every((pic) => pic?.place) ? row[0].place : null);

/** How far below its forged place a weapon file's resting record is drawn, in the 320 x 200 screen's pixels. The long
 *  blade was forged with its hand high and the blade off the screen's top; drawn this much lower, the guard and the
 *  hand's top stand at the screen's foot, as the other weapons' do. Its strikes keep their own places: lowered as far,
 *  they leave the screen. */
export const FORGE_DROP = Object.freeze({ 'WEAPON04.CIF': 60, 'WEAPO104.CIF': 60 });
/** A weapon file's drop (FORGE_DROP), 0 for one that names none. @param {string | null | undefined} file */
export const forgeDropOf = (file) => FORGE_DROP[/** @type {keyof typeof FORGE_DROP} */ (String(file ?? '').toUpperCase())] ?? 0;
/** How far right of its forged place a weapon file's resting record is drawn, in the 320 x 200 screen's pixels: the
 *  long blade's rest stands toward the screen's right edge, its blade clear of the crosshair. */
export const FORGE_SHIFT = Object.freeze({ 'WEAPON04.CIF': 40, 'WEAPO104.CIF': 40 });
/** A weapon file's shift (FORGE_SHIFT), 0 for one that names none. @param {string | null | undefined} file */
export const forgeShiftOf = (file) => FORGE_SHIFT[/** @type {keyof typeof FORGE_SHIFT} */ (String(file ?? '').toUpperCase())] ?? 0;

/**
 * The forge's frames of a weapon file, asked at once (`forged[record][frame]`): each snapped to palette indices, or null
 * where it has none or it is neither `shape`'s frame's size nor one of a record placed whole (placedRow). `ask` gives
 * `metal`'s own frame, else the shared one - or, `exact`, its own alone (a layer over another); `metal` may be a record's.
 * @param {string} file @param {any} palette @param {string | null | ((record: number) => string | null)} [metal]
 * @param {{ recordCount: number, getFrameCount(r: number): number, getSize(r: number): { width: number, height: number } }} shape
 * @param {(file: string, record: number, frame: number, metal?: string | null, how?: { exact?: boolean }) => Promise<any>} [ask]
 * @param {boolean} [exact] */
export async function forgeBitmaps(file, shape, palette, ask = forgeWeaponPicture, metal = null, exact = false) {
  /** @type {Array<Array<{ width: number, height: number, data: Uint8Array, place?: number[], box?: number[] } | null>>} */
  const out = [];
  const asks = [];
  for (let record = 0; record < shape.recordCount; record++) {
    const { width, height } = shape.getSize(record);
    /** @type {Array<{ width: number, height: number, data: Uint8Array, place?: number[], box?: number[] } | null>} */
    const row = Array.from({ length: shape.getFrameCount(record) }, () => null);
    out.push(row);
    const set = typeof metal === 'function' ? metal(record) : metal;
    if (exact && !set) continue;
    /** @type {Array<any>} */
    const pictures = Array.from({ length: row.length }, () => null);
    asks.push(Promise.all(pictures.map((_, frame) => Promise.resolve(ask(file, record, frame, set, { exact })).then(
      (pic) => { pictures[frame] = pic ?? null; },
      () => {},
    ))).then(() => {
      if (!palette) return;
      placedRow(pictures, { width, height }).forEach((pic, frame) => {
        if (pic) row[frame] = { ...snapForgeFrame(pic, palette), ...placeOf(pic) };
      });
    }));
  }
  await Promise.all(asks);
  return out;
}
