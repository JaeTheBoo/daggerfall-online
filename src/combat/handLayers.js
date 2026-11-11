// @ts-check
// A first-person weapon the forge draws in two layers (tools/sprite-forge/fplayers.py): the hand alone, in the worn
// gauntlets' set or bare, and the weapon alone, in its metal's own make, each pixel with its depth. Each layer is read
// back to palette indices and dyed by its own metal, then the nearer one is drawn at each pixel. So any gauntlets
// hold any dagger, and the weapon's dye never reaches the sleeve.

import { placedRow, snapForgeFrame } from './forgeFrames.js';
import { forgeLayerPicture } from '../systems/studioArt/studioArt.js';
import { WEAPON_MATERIALS, weaponDyeColor } from '../characters/weapons.js';

/** @typedef {{ recordCount: number, getFrameCount(r: number): number, getSize(r: number): { width: number, height: number } }} Shape */
/** @typedef {(bmp: any, palette: any, dye: number | null) => { width: number, height: number, colors: Uint32Array }} Bake */
/** @typedef {(bmp: { width: number, height: number, data: Uint8Array }, record: number, frame: number) => Promise<{ width: number, height: number, data: Uint8Array, worn?: number }>} Wear */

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
    const handColour = hand.c32.colors[i], w = weapon.c32.colors[i];
    colors[i] = !handColour ? w : !w ? handColour : depthAt(weapon.depth, i) < depthAt(hand.depth, i) ? w : handColour;
  }
  return { width, height, colors };
}

/**
 * A weapon file's layered frames (`[record][frame]`, color32, `worn` its tier, `place` its own canvas's), or null where
 * the forge has not both layers on one canvas, the classic frame's or a record's placed whole (placedRow): the hand in
 * set `hand` dyed by `handDye`, under the weapon in `metal`'s make worn by `wear`, dyed by `weaponDye`; `left`, twins.
 * @param {string} file @param {any} palette @param {Shape} shape
 * @param {{ hand: string | null, metal: string | null, handDye: number | null, weaponDye: number | null,
 *   toColor32: Bake, ask?: typeof forgeLayerPicture, wear?: Wear | null, left?: boolean }} opts
 */
export async function forgeLayerFrames(file, shape, palette, { hand, metal, handDye, weaponDye, toColor32, ask = forgeLayerPicture, wear = null, left = false }) {
  /** @type {Array<Array<{ width: number, height: number, colors: Uint32Array, worn?: number, place?: number[] } | null>>} */
  const out = [];
  const asks = [];
  for (let record = 0; record < shape.recordCount; record++) {
    const size = shape.getSize(record);
    /** @type {Array<{ width: number, height: number, colors: Uint32Array, place?: number[] } | null>} */
    const row = Array.from({ length: shape.getFrameCount(record) }, () => null);
    out.push(row);
    /** @type {Array<[any, any] | null>} */
    const pairs = row.map(() => null);
    // a layer's depth on its colour's canvas, and the hand's and the weapon's on one canvas at one place
    const whole = (/** @type {any} */ picture) => picture && picture.depth.width === picture.colour.width
      && picture.depth.height === picture.colour.height;
    const same = (/** @type {any} */ a, /** @type {any} */ b) => a.width === b.width && a.height === b.height
      && a.place?.[0] === b.place?.[0] && a.place?.[1] === b.place?.[1];
    asks.push(Promise.all(row.map((_, frame) => Promise.all([ask(file, record, frame, 'hand', hand, { left }), ask(file, record, frame, 'weapon', metal, { left })])
      .then(([handPicture, w]) => { pairs[frame] = [handPicture, w]; }, () => {}))).then(async () => {
      if (!palette) return;
      const drawn = placedRow(pairs.map((pair) => (pair && whole(pair[0]) && whole(pair[1]) && same(pair[0].colour, pair[1].colour)
        ? pair[0].colour : null)), size);
      await Promise.all(drawn.map(async (colour, frame) => {
        const pair = pairs[frame];
        if (!colour || !pair) return;
        const [handPicture, w] = pair;
        const snapped = snapForgeFrame(w.colour, palette);
        /** @type {{ width: number, height: number, data: Uint8Array, worn?: number }} */
        const weapon = wear ? await wear(snapped, record, frame) : snapped;
        const laid = composeLayers(
          { c32: toColor32(snapForgeFrame(handPicture.colour, palette), palette, handDye), depth: handPicture.depth },
          { c32: toColor32(weapon, palette, weaponDye), depth: w.depth });
        row[frame] = { ...laid, ...(weapon.worn ? { worn: weapon.worn } : {}), ...(colour.place ? { place: colour.place } : {}) };
      }));
    }, () => {}));
  }
  await Promise.all(asks);
  return out;
}
