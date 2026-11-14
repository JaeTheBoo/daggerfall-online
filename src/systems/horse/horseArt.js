// @ts-check
// THE CART'S HORSE: the sprite forge's own horse, the Courser the 3D lane rides, in its saddle and unridden
// (tools/sprite-forge/carthorse.py). Horse Cart and Cargo read its horse by these names and sizes: five views standing
// (`horse1..5.png`, 121x94) and a five-view, eight-frame walk (`Walk.<view>-<frame>.png`, 121x95). Each is a render
// in the studio, fetched the first time it is asked for and snapped to the player's palette with no grain, as every
// forge render is. A render carries where its tack lies, so a coat dye moves the hide alone.
import { fetchForgeRender } from '../studioArt/forgeRender.js';
import { HORSE_ART_FOLDER, HORSE_ART_FILES } from '../studioArt/forgeOwnPictures.js';
import { decodePng } from '../textureReplacement.js';
import { toColor32 } from '../../formats/color32Order.js';
import { dfLook } from '../../world/dfLook.js';

/** Where the renders stand under the studio, and every name the mod read: the standing five, then the forty walk frames. */
export { HORSE_ART_FOLDER, HORSE_ART_FILES };

/** The pictures' sizes - the names' own (horseCartLaw.js HORSE_SPRITE_WIDTH and the heights). */
export const HORSE_ART_WIDTH = 121;
export const HORSE_ART_STILL_HEIGHT = 94;
export const HORSE_ART_WALK_HEIGHT = 95;
/** How many empty rows the lowest hoof of a view's frames stands over a picture's bottom edge. */
export const HORSE_ART_GROUND_GAP = 2;
/** The PNG chunk a render's tack is in (carthorse.py TACK_CHUNK). */
export const HORSE_TACK_CHUNK = 'taCk';

/** A picture's name -> `{ view, frame, still }` (0-based), or null for a name that is no horse picture. */
export function horseArtOf(/** @type {string} */ file) {
  let parts = /^horse([1-5])\.png$/.exec(file);
  if (parts) return { view: Number(parts[1]) - 1, frame: 0, still: true };
  parts = /^Walk\.([0-4])-([1-8])\.png$/.exec(file);
  return parts ? { view: Number(parts[1]), frame: Number(parts[2]) - 1, still: false } : null;
}
/** A picture's path under the studio. */
export const horseArtPath = (/** @type {string} */ file) => `${HORSE_ART_FOLDER}/${file}`;

/**
 * Where a render's tack lies: 1 a pixel of the saddle's, its cloth's, bags' or bridle's, rows top first, read off its
 * HORSE_TACK_CHUNK (runs of pixels, alternately not the tack's and the tack's, each an unsigned LEB128 varint). Null
 * where the bytes carry none.
 * @param {Uint8Array} bytes @param {number} count the picture's pixels
 */
export function tackOf(bytes, count) {
  const view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  for (let at = 8; at + 8 <= bytes.length;) {
    const size = view.getUint32(at);
    const name = String.fromCharCode(...bytes.subarray(at + 4, at + 8));
    if (name === 'IDAT' || name === 'IEND') return null;
    if (name === HORSE_TACK_CHUNK) {
      const mask = new Uint8Array(count),
        end = Math.min(bytes.length, at + 8 + size);
      let pixel = 0,
        tack = 0;
      for (let byte = at + 8; byte < end;) {
        let run = 0,
          shift = 0,
          code;
        do {
          code = bytes[byte++];
          run += (code & 127) * 2 ** shift;
          shift += 7;
        } while (code & 128 && byte < end);
        if (tack) mask.fill(1, pixel, Math.min(count, pixel + run));
        pixel += run;
        tack ^= 1;
      }
      return mask;
    }
    at += 12 + size;
  }
  return null;
}

/**
 * OUR HORSE PICTURE `file` (a name horseArtOf knows): top-down RGBA in the player's palette, with `spare` where its tack
 * lies. `fetchBytes` a studio path's bytes and `decode` a PNG's, handed in so a test serves the renders from the tree.
 * Rejects for an unknown name, a render that will not load, or one not at its name's size.
 * @param {string} file
 * @param {{ fetchBytes?: (path: string) => Promise<Uint8Array>, decode?: (bytes: Uint8Array) => Promise<any> | any }} [io]
 */
export async function ownHorsePicture(file, { fetchBytes = fetchForgeRender, decode = decodePng } = {}) {
  const named = horseArtOf(file);
  if (!named) throw new Error(`${file}: no horse picture of that name`);
  const bytes = await fetchBytes(horseArtPath(file));
  const pic = await decode(bytes);
  const height = named.still ? HORSE_ART_STILL_HEIGHT : HORSE_ART_WALK_HEIGHT;
  if (pic?.width !== HORSE_ART_WIDTH || pic.height !== height)
    throw new Error(`${file}: ${pic?.width}x${pic?.height}, not ${HORSE_ART_WIDTH}x${height}`);
  const data = new Uint8Array(pic.data.buffer, pic.data.byteOffset, pic.data.byteLength);
  const worn = dfLook({ width: pic.width, height, data }, 0, 0);
  return { width: pic.width, height, data: worn.data, spare: tackOf(bytes, pic.width * height) };
}

/** A picture in the world's rows (bottom first, formats/color32Order.js), its `spare` turned with them. */
export function horseColor32(
  /** @type {{ width: number, height: number, data: Uint8Array, spare?: Uint8Array|null }} */ pic,
) {
  const { width, height, spare } = pic;
  let rows = null;
  if (spare) {
    rows = new Uint8Array(spare.length);
    for (let y = 0; y < height; y++) rows.set(spare.subarray(y * width, (y + 1) * width), (height - 1 - y) * width);
  }
  return { ...toColor32(pic), spare: rows };
}

/** How a coat dye takes one of our pictures (horseCoats.js recolorHorse's options): its tack spared by the picture's
 *  own mask, and no tack told by colour - the forge's saddle leather and red blanket are as warm as a hide. */
export const horseDyeOptions = (
  /** @type {{ spare?: Uint8Array|null }} */ pic,
  /** @type {number|undefined} */ view,
  bottomFirst = true,
) => ({ bottomFirst, view, tack: false, spare: pic.spare ?? null });
