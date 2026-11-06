// @ts-check
// A first-person weapon the forge draws in two layers (tools/sprite-forge/fplayers.py): the hand alone, in the worn
// gauntlets' set or bare, and the weapon alone, in its metal's own make, each pixel with its depth. Each layer is read
// back to palette indices and dyed by its own metal, then the nearer one is drawn at each pixel. So any gauntlets
// hold any dagger, and the weapon's dye never reaches the sleeve.

import { snapForgeFrame } from './forgeFrames.js';
import { forgeLayerPicture } from '../systems/studioArt/studioArt.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../characters/weapons.js';

/** @typedef {{ recordCount: number, getFrameCount(r: number): number, getSize(r: number): { width: number, height: number } }} Shape */
/** @typedef {(bmp: any, palette: any, dye: number | null) => { width: number, height: number, colors: Uint32Array }} Bake */

/** The bare hand's dye: the bare fists carry material 0, Iron, and the hand looks the same whatever it holds. */
export const BARE_HAND_DYE = weaponDyeColor(WEAPON_MATERIALS.Iron);

/** A depth picture's distance at texel `i`: its red the high byte, its green the low. */
const depthAt = (/** @type {{ data: Uint8Array | Uint8ClampedArray }} */ pic, /** @type {number} */ i) =>
  pic.data[i * 4] * 256 + pic.data[i * 4 + 1];

/**
 * Two dyed layers laid together (`{ c32, depth }`, color32 frames the same size and their depth pictures): at each
 * texel the drawn one, and where both draw, the nearer. Clear where neither draws.
 * @param {{ c32: { width: number, height: number, colors: Uint32Array }, depth: { data: Uint8Array | Uint8ClampedArray } }} hand
 * @param {{ c32: { width: number, height: number, colors: Uint32Array }, depth: { data: Uint8Array | Uint8ClampedArray } }} weapon
 */
export function composeLayers(hand, weapon) {
  const { width, height } = hand.c32;
  const colors = new Uint32Array(width * height);
  for (let i = 0; i < colors.length; i++) {
    const h = hand.c32.colors[i], w = weapon.c32.colors[i];
    colors[i] = !h ? w : !w ? h : depthAt(weapon.depth, i) < depthAt(hand.depth, i) ? w : h;
  }
  return { width, height, colors };
}

/**
 * The forge's layered frames of a weapon file (`layered[record][frame]`, color32), or null at a frame the forge has
 * not both layers of at the classic frame's size: the hand in set `hand` (null: bare), dyed by `handDye`, under the
 * weapon in `metal`'s make, dyed by `weaponDye`. `toColor32` is the dye's bake (fpsWeapon.js frameToColor32).
 * @param {string} file @param {any} palette @param {Shape} shape
 * @param {{ hand: string | null, metal: string | null, handDye: number | null, weaponDye: number | null,
 *   toColor32: Bake, ask?: typeof forgeLayerPicture }} opts
 */
export async function forgeLayerFrames(file, shape, palette, { hand, metal, handDye, weaponDye, toColor32, ask = forgeLayerPicture }) {
  /** @type {Array<Array<{ width: number, height: number, colors: Uint32Array } | null>>} */
  const out = [];
  const asks = [];
  for (let r = 0; r < shape.recordCount; r++) {
    const { width, height } = shape.getSize(r);
    /** @type {Array<{ width: number, height: number, colors: Uint32Array } | null>} */
    const row = Array.from({ length: shape.getFrameCount(r) }, () => null);
    out.push(row);
    const fits = (/** @type {any} */ p) => p && p.colour.width === width && p.colour.height === height
      && p.depth.width === width && p.depth.height === height;
    for (let f = 0; f < row.length; f++) {
      asks.push(Promise.all([ask(file, r, f, 'hand', hand), ask(file, r, f, 'weapon', metal)]).then(([h, w]) => {
        if (!palette || !fits(h) || !fits(w)) return;
        row[f] = composeLayers(
          { c32: toColor32(snapForgeFrame(h.colour, palette), palette, handDye), depth: h.depth },
          { c32: toColor32(snapForgeFrame(w.colour, palette), palette, weaponDye), depth: w.depth });
      }, () => {}));
    }
  }
  await Promise.all(asks);
  return out;
}
