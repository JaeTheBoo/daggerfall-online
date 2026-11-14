// @ts-check
// The forge's horse alone, in a look: its side view standing (the forge's `horse` layer and the look's own layer,
// tools/sprite-forge/layers.py), composed by the game's own composer and dyed on the 3D horse's texels
// (studioArt/forgeLayers.js composeFrame), with no rider. The shop's and the profile's mount previews show it
// (ui/mountPreview.js), so a look tried on is the look the forge rider and the 3D horse wear.
import { composeFrame, lookCell, HORSE_LAYER } from '../studioArt/forgeLayers.js';
import { studioForgeStrips } from '../studioArt/studioArt.js';

/** The forge's body whose strips the portrait reads, the animation and the view (2: from the side, its head left). */
export const PORTRAIT = Object.freeze({ body: 'male', anim: 'horseidle', view: 2 });

/** Whether a strip's path is the horse's or a look's own (`horse_<look>`), never the rider's. */
const horsePath = (/** @type {string} */ path) =>
  new RegExp(`/${HORSE_LAYER}(_[a-z]+)?_${PORTRAIT.anim}(_[zt])?\\.png$`).test(path);

/**
 * The horse in look `code` (horseCoats.js, a mount look laid on with withMountLook), its frame cut to what it draws:
 * `{ width, height, data }`, top row first; null before the studio's strips are listed or without the horse's.
 * @param {number} code @param {{ strip: (path: string) => Promise<any> } | null} [strips] @param {any} [looks]
 */
export async function forgeHorsePicture(code, strips = studioForgeStrips(), looks = undefined) {
  if (!strips?.strip) return null;
  const look = { body: PORTRAIT.body, gear: [], records: [], own: [], coat: code };
  const only = (/** @type {string} */ path) => (horsePath(path) ? strips.strip(path) : Promise.resolve(null));
  const { cell, root } = lookCell(look, PORTRAIT.anim, looks);
  const pic = await composeFrame(look, PORTRAIT.anim, PORTRAIT.view, 0, cell, root, only, looks);
  return pic ? cropped(pic) : null;
}

/** A picture cut to its opaque box, or null where it draws nothing. */
function cropped(/** @type {{ width: number, height: number, data: Uint8Array }} */ pic) {
  const { width: w, height, data } = pic;
  let x0 = w,
    y0 = height,
    x1 = -1,
    y1 = -1;
  for (let y = 0; y < height; y++)
    for (let x = 0; x < w; x++)
      if (data[(y * w + x) * 4 + 3]) {
        if (x < x0) x0 = x;
        if (x > x1) x1 = x;
        if (y < y0) y0 = y;
        if (y > y1) y1 = y;
      }
  if (x1 < 0) return null;
  const cropWidth = x1 - x0 + 1,
    cropHeight = y1 - y0 + 1,
    out = new Uint8Array(cropWidth * cropHeight * 4);
  for (let y = 0; y < cropHeight; y++)
    out.set(data.subarray(((y + y0) * w + x0) * 4, ((y + y0) * w + x1 + 1) * 4), y * cropWidth * 4);
  return { width: cropWidth, height: cropHeight, data: out };
}
