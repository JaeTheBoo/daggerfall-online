// @ts-check
// The guns' first-person frames as the forge makes them (tools/sprite-forge/fpguns.py): the Dwemer Thunderlock and
// Pistolet, their barrels forward to the crosshair. Each frame is two layers, as a torch's are (heldForge.js): the gun
// (`_Gun`, or `_GunGilded` in gold leaf) and over it the hands in the gauntlets worn (`_Hands`, `_HandsDaedric`),
// snapped to the palette and dyed as the fists' are. Laid side by side they make the forge's strip in the shape its
// loader cuts (thunderlockStrip.js, pistolStrip.js FORGE_*), so the rest of the gun lane never learns where a frame came
// from. They are drawn only with the forge's art on, and never over the player's own strip.

import { snapForgeFrame } from '../forgeFrames.js';
import { frameToColor32 } from '../fpsWeapon.js';
import { forgeHeldPicture } from '../../systems/studioArt/studioArt.js';
import { HANDS_LAYER } from '../bowLook.js';

/** Each gun's archive among the forge's held layers (`forge/held/THUNDERLOCK_0-1_Gun.png`). */
export const GUN_ARCHIVE = Object.freeze({ thunderlock: 'THUNDERLOCK', pistolet: 'PISTOLET' });
/** The gun's own layers: plain, and in gold leaf. */
export const GUN_LAYER = 'Gun';
export const GILDED_LAYER = 'GunGilded';

/**
 * A layer's colours laid over `out` at column `x`, where the layer is drawn (its clear texels leave what is under).
 * @param {{ width: number, height: number, data: Uint8ClampedArray }} out
 * @param {{ width: number, height: number, data: ArrayLike<number> }} pic @param {number} x
 */
function lay(out, pic, x) {
  for (let y = 0; y < pic.height; y++) {
    for (let i = 0; i < pic.width; i++) {
      const picAt = (y * pic.width + i) * 4;
      if (pic.data[picAt + 3] < 128) continue;
      const outAt = (y * out.width + x + i) * 4;
      out.data[outAt] = pic.data[picAt];
      out.data[outAt + 1] = pic.data[picAt + 1];
      out.data[outAt + 2] = pic.data[picAt + 2];
      out.data[outAt + 3] = 255;
    }
  }
}

/**
 * The hands' layer in the palette, dyed by the gauntlets' metal as a punch's are; as drawn without a palette.
 * @param {{ width: number, height: number, data: Uint8Array | Uint8ClampedArray }} pic
 * @param {any} palette @param {number | null} dye
 */
export function dyedHands(pic, palette, dye) {
  if (!palette) return pic;
  const { colors } = frameToColor32(snapForgeFrame(/** @type {any} */ (pic), palette), palette, dye);
  return { width: pic.width, height: pic.height, data: new Uint8ClampedArray(colors.buffer) };
}

/** The gun's strip from the forge's layers: each frame the gun with the hands over it, side by side, a cell each. Null
 *  when any layer is missing or not the cell's size: the strip shipped under public/art stands then.
 * @param {'thunderlock' | 'pistolet'} kind @param {{ frames: number, cellW: number, cellH: number }} strip
 * @param {{ gilded?: boolean, hand?: string | null, handDye?: number | null, palette?: any, record?: number,
 *   ask?: (archive: any, record: number, frame: number, layer: string) => any }} [opts] `record` 1 the sprint's */
export async function forgeGunStrip(kind, strip, { gilded = false, ...opts } = {}) {
  return forgeHeldStrip(GUN_ARCHIVE[kind], gilded ? GILDED_LAYER : GUN_LAYER, strip, opts);
}

/** Any held thing's strip from the forge's layers (`archive`'s record `record`): its own layer `held` with the hands
 *  over it, as forgeGunStrip lays a gun's. Null when any layer is missing or not the cell's size.
 * @param {string} archive @param {string} held @param {{ frames: number, cellW: number, cellH: number }} strip
 * @param {{ hand?: string | null, handDye?: number | null, palette?: any, record?: number,
 *   ask?: (archive: any, record: number, frame: number, layer: string) => any }} [opts] */
export async function forgeHeldStrip(
  archive,
  held,
  strip,
  { hand = null, handDye = null, palette = null, record = 0, ask = forgeHeldPicture } = {},
) {
  const layers = [held, `${HANDS_LAYER}${hand ?? ''}`];
  const pics = await Promise.all(
    Array.from({ length: strip.frames }, (_, frame) =>
      Promise.all(layers.map((layer) => Promise.resolve(ask(archive, record, frame, layer)).catch(() => null))),
    ),
  );
  const fits = (/** @type {any} */ pic) => pic && pic.width === strip.cellW && pic.height === strip.cellH;
  if (!pics.every(([gun, hands]) => fits(gun) && fits(hands))) return null;
  const out = {
    width: strip.frames * strip.cellW,
    height: strip.cellH,
    data: new Uint8ClampedArray(strip.frames * strip.cellW * strip.cellH * 4),
  };
  pics.forEach(([gun, hands], frame) => {
    lay(out, gun, frame * strip.cellW);
    lay(out, dyedHands(hands, palette, handDye), frame * strip.cellW);
  });
  return out;
}

/**
 * The forge's frames of a gun at `strip`'s size: its layers laid (forgeGunStrip), else its own flat strip `read` from
 * the build (`art/<strip.file>`, tools/gunStrips.mjs), or null when neither is in at that size. `layered` says the
 * gauntlets' hand is drawn into them. Asked only with the forge's art on and no strip of the player's.
 * @param {'thunderlock' | 'pistolet'} kind @param {{ frames: number, cellW: number, cellH: number, file: string }} strip
 * @param {{ read?: (file: string) => Promise<any>, gilded?: boolean, hand?: string | null, handDye?: number | null,
 *   palette?: any, ask?: any }} [opts]
 */
export async function forgeGunFrames(kind, strip, { read = undefined, ...layers } = {}) {
  const laid = await forgeGunStrip(kind, strip, layers);
  if (laid) return { strip: laid, layered: true };
  const flat = read
    ? await Promise.resolve()
        .then(() => read(`art/${strip.file}`))
        .catch(() => null)
    : null;
  const fits = flat?.data && flat.width === strip.frames * strip.cellW && flat.height === strip.cellH;
  return fits ? { strip: flat, layered: false } : null;
}
