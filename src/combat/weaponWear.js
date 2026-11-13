// @ts-check
// A weapon's wear in first person: as its condition falls, the forge's frame in hand shows scratches, rust or tarnish,
// chipped edges and dulled highlights, so a player sees what the weapon has been through before reading its card. The
// condition's word picks a tier, as the shield's art picks its worn and battered records (shieldWidget.js
// shieldConditionOffset). The pass works on the frame's palette indices before its dye, so a scratch climbs the metal's
// own ramp and the frame stays in the palette. A departure from DFU's FPSWeapon, which draws a weapon alike at every
// condition and reloads its atlas only for a new WeaponType or MetalType: the port reloads it for a new wear tier too.

import { conditionRung } from '../systems/item/itemInfo.js';
import { METAL_DYE_BAND } from '../characters/dyes.js';
import { oklab, HUE_WEIGHT } from '../world/dfLook.js';
import { forgeWearPicture } from '../systems/studioArt/studioArt.js';
import { LEFT_HAND, placeOf } from './forgeFrames.js';

/**
 * The wear tiers, none first and the worst last. `fromRung` is the lowest rung of the condition's ladder the tier covers
 * (itemInfo.js conditionRung: 2 Battered, 3 Worn, 4 Used, 5 Slightly Used). A wear map's channel shows its wear where it
 * is below `reveal`; `dull` is how many of the metal's brightest steps are lost; `reach` how far in from the outline an
 * edge may chip, in texels.
 */
export const WEAR_TIERS = Object.freeze([
  Object.freeze({ fromRung: 5, reveal: 0, dull: 0, reach: 0 }),
  Object.freeze({ fromRung: 4, reveal: 48, dull: 0, reach: 1 }),
  Object.freeze({ fromRung: 3, reveal: 110, dull: 1, reach: 2 }),
  Object.freeze({ fromRung: 0, reveal: 180, dull: 2, reach: 2 }),
]);

/** The wear tier a weapon's condition shows (WEAR_TIERS' index): none for an item with no condition, or one past its
 *  maximum (its card prints the number, not a word). @param {any} item */
export function weaponWearTier(item) {
  const rung = conditionRung(item);
  if (rung < 0) return 0;
  const tier = WEAR_TIERS.findIndex((law) => rung >= law.fromRung);
  return Math.max(0, tier);
}

/** What a tier adds to the key of an atlas or a texture worn at it: nothing at no wear, so an unworn weapon keeps the
 *  key it always had. @param {number | undefined} tier */
export const wearMark = (tier) => (tier ? `:wear${tier}` : '');

/** How many steps up its ramp a scratch lifts the metal. */
const SCRATCH_STEPS = 2;
/** A rust brown, light to dark. */
const RUST = Object.freeze({ stain: Object.freeze([210, 213, 215, 185, 188]) });
/** A dark metal's chips: steps darker, no colour of their own. */
const CHIPS = Object.freeze({ chip: 4 });

/**
 * Each metal's look where its wear map's green is shown: a stain (ART_PAL indices light to dark, none in the metal band,
 * so no dye touches them; the texel's own lightness picks the step), or chips some steps darker on its own ramp.
 */
export const WEAR_LOOKS = Object.freeze({
  Iron: RUST,
  Steel: RUST,
  Orcish: RUST,
  Silver: Object.freeze({ stain: Object.freeze([90, 92, 94, 95]) }), // a dark tarnish
  Elven: Object.freeze({ stain: Object.freeze([22, 27, 30, 46, 47]) }), // a dull brown tarnish
  Dwarven: Object.freeze({ stain: Object.freeze([131, 133, 135, 137, 139]) }), // green verdigris
  Mithril: Object.freeze({ stain: Object.freeze([83, 85, 87, 89, 91]) }), // a dull grey-blue
  Adamantium: CHIPS,
  Ebony: CHIPS,
  Daedric: CHIPS,
});

/** The step of the metal band an index is (0 its lightest), or -1 for an index outside it. @param {number} index */
const bandStep = (index) => (index >= METAL_DYE_BAND && index < METAL_DYE_BAND + 16 ? index - METAL_DYE_BAND : -1);

/** @typedef {{ getRed(i: number): number, getGreen(i: number): number, getBlue(i: number): number }} Palette */
/** @typedef {{ lab: Float32Array, top: number, bottom: number, step: number, memo: Map<string, number> }} Shades */
/** @typedef {{ width: number, height: number, data: Uint8Array, worn?: number, place?: number[], box?: number[] }} Bitmap */
/** @typedef {{ width: number, height: number, data: Uint8Array | Uint8ClampedArray }} WearMap */
/** @typedef {(file: string, record: number, frame: number, metal?: string | null, how?: { exact?: boolean, layer?: boolean }) => Promise<WearMap | null>} AskWear */
/** @type {WeakMap<object, Shades>} */
const SHADES = new WeakMap();

/** A palette's colours in OKLab, the metal band's lightest and darkest lightness and the lightness of one of its steps,
 *  read once a palette. @param {Palette} palette @returns {Shades} */
function shadesOf(palette) {
  let shades = SHADES.get(palette);
  if (shades) return shades;
  const lab = new Float32Array(256 * 3);
  for (let i = 0; i < 256; i++) lab.set(oklab(palette.getRed(i), palette.getGreen(i), palette.getBlue(i)), i * 3);
  const top = lab[METAL_DYE_BAND * 3],
    bottom = lab[(METAL_DYE_BAND + 15) * 3];
  shades = { lab, top, bottom, step: (top - bottom) / 15, memo: new Map() };
  SHADES.set(palette, shades);
  return shades;
}

/**
 * The palette colour nearest `index`'s own hue at lightness `target`, lighter than it (`direction` 1) or darker (-1):
 * outside the metal band, so a colour the forge kept its own stays undyed. OKLab, hue weighed as the snap weighs it.
 * @param {Shades} shades @param {number} index @param {number} target @param {number} direction
 */
function nearestShade(shades, index, target, direction) {
  const { lab } = shades;
  const lightness = lab[index * 3];
  let best = index,
    bestDistance = Infinity;
  for (let i = 1; i < 256; i++) {
    if (i === index || bandStep(i) >= 0) continue;
    if (direction > 0 ? lab[i * 3] <= lightness : lab[i * 3] >= lightness) continue;
    const diffL = lab[i * 3] - target,
      diffA = lab[i * 3 + 1] - lab[index * 3 + 1],
      diffB = lab[i * 3 + 2] - lab[index * 3 + 2];
    const distance = diffL * diffL + HUE_WEIGHT * HUE_WEIGHT * (diffA * diffA + diffB * diffB);
    if (distance < bestDistance) [bestDistance, best] = [distance, i];
  }
  return best;
}

/** A metal texel `steps` up its ramp (down where negative): a band step for a metal the game dyes, else the palette's
 *  nearest shade. @param {Shades} shades @param {number} index @param {number} steps */
function stepped(shades, index, steps) {
  const step = bandStep(index);
  if (step >= 0) return METAL_DYE_BAND + Math.min(15, Math.max(0, step - steps));
  const key = `${index}:${steps}`;
  let out = shades.memo.get(key);
  if (out === undefined) {
    out = nearestShade(shades, index, shades.lab[index * 3] + steps * shades.step, Math.sign(steps));
    shades.memo.set(key, out);
  }
  return out;
}

/** A metal texel with its brightest `dull` steps gone: no lighter than the band's step `dull`. @param {Shades} shades
 *  @param {number} index @param {number} dull */
function dulled(shades, index, dull) {
  const step = bandStep(index);
  if (step >= 0) return step < dull ? METAL_DYE_BAND + dull : index;
  const ceiling = shades.lab[(METAL_DYE_BAND + dull) * 3];
  if (shades.lab[index * 3] <= ceiling) return index;
  const key = `${index}:dull${dull}`;
  let out = shades.memo.get(key);
  if (out === undefined) {
    out = nearestShade(shades, index, ceiling, -1);
    shades.memo.set(key, out);
  }
  return out;
}

/** A stain's step for a metal texel: as far down the stain as the texel is down the metal band. @param {Shades} shades
 *  @param {number} index @param {readonly number[]} stain */
function stained(shades, index, stain) {
  const share = (shades.top - shades.lab[index * 3]) / (shades.top - shades.bottom || 1);
  return stain[Math.min(stain.length - 1, Math.max(0, Math.round(share * (stain.length - 1))))];
}

/** Whether a texel lies within `reach` texels of a clear one: on the outline. Off the frame is not clear - a weapon cut by
 *  the screen's edge goes on past it. @param {Uint8Array} data @param {number} width @param {number} height
 *  @param {number} texel @param {number} reach */
function onOutline(data, width, height, texel, reach) {
  const x = texel % width,
    y = (texel - x) / width;
  for (let dy = -reach; dy <= reach; dy++) {
    if (y + dy < 0 || y + dy >= height) continue;
    for (let dx = -reach; dx <= reach; dx++) {
      if (x + dx >= 0 && x + dx < width && !data[(y + dy) * width + x + dx]) return true;
    }
  }
  return false;
}

/**
 * One frame of palette indices (forgeFrames.js snapForgeFrame's, before the dye) worn at `tier` by its wear map (RGBA,
 * rows top first, its size): where the map's alpha marks metal, blue below the reveal chips an edge texel clear, red
 * scratches it lighter, green stains it or chips it darker by `metal`'s look, and past Used the brightest steps dull.
 * A new frame marked `worn` with its tier, at its place; the frame as it came with no wear, no map or a map not its size.
 * @param {Bitmap} bitmap @param {WearMap | null} map @param {{ tier: number, metal?: string | null, palette: Palette }} how
 * @returns {Bitmap}
 */
export function wearFrame(bitmap, map, { tier, metal = null, palette }) {
  const law = WEAR_TIERS[tier];
  if (!bitmap || !map || !palette || !law?.reveal || map.width !== bitmap.width || map.height !== bitmap.height) {
    return bitmap;
  }
  const look = WEAR_LOOKS[/** @type {keyof typeof WEAR_LOOKS} */ (metal)] ?? WEAR_LOOKS.Steel;
  const shades = shadesOf(palette);
  const { width, height, data } = bitmap;
  const out = Uint8Array.from(data);
  for (let texel = 0; texel < data.length; texel++) {
    const index = data[texel],
      offset = texel * 4;
    if (!index || map.data[offset + 3] < 128) continue;
    if (map.data[offset + 2] < law.reveal && onOutline(data, width, height, texel, law.reach)) out[texel] = 0;
    else if (map.data[offset] < law.reveal) out[texel] = stepped(shades, index, SCRATCH_STEPS);
    else if (map.data[offset + 1] < law.reveal) {
      out[texel] = 'stain' in look ? stained(shades, index, look.stain) : stepped(shades, index, -look.chip);
    } else if (law.dull) out[texel] = dulled(shades, index, law.dull);
  }
  return { width, height, data: out, worn: tier, ...placeOf(bitmap) }; // a placed or grown record's stays so
}

/**
 * The wear `tier` lays on one weapon file's forge frames in `metal`, or null at no wear. `worn(bitmap, record, frame,
 * set, how)` answers a frame worn by the map of the frame the same ask draws (studioArt.js forgeWearPicture); a left
 * hand's frame takes its right-hand twin's map as it lies, since the twin shares its grid and the draw mirrors both.
 * `wornRows(rows, setOf, exact)` wears a file's frames in place (forgeFrames.js forgeBitmaps' answer).
 * @param {string} file @param {Palette | null} palette
 * @param {{ tier?: number, metal?: string | null, ask?: AskWear }} [how]
 */
export function weaponWearer(file, palette, { tier = 0, metal = null, ask = forgeWearPicture } = {}) {
  if (!WEAR_TIERS[tier]?.reveal || !palette) return null;
  /** @param {Bitmap | null} bitmap @param {number} record @param {number} frame @param {string | null} [set]
   *  @param {{ exact?: boolean, layer?: boolean }} [how] */
  const worn = async (bitmap, record, frame, set = null, how = {}) => {
    if (!bitmap) return bitmap;
    const left = typeof set === 'string' && set.endsWith(LEFT_HAND);
    const twin = left ? set.slice(0, -LEFT_HAND.length) || null : set;
    // a left layer's, its twin layer's map, asked as the twin asks: a make with no layer of its own (steel) falls back
    // to the shared one's, on both hands
    const asked = new Promise((resolve) => resolve(ask(file, record, frame, twin, how)));
    const map = await asked.catch(() => null);
    return wearFrame(bitmap, map, { tier, metal, palette });
  };
  /** @param {Array<Array<Bitmap | null>>} rows @param {(record: number) => string | null} setOf @param {boolean} [exact] */
  const wornRows = async (rows, setOf, exact = false) => {
    const asks = [];
    rows.forEach((row, record) => {
      row.forEach((bitmap, frame) => {
        if (!bitmap) return;
        asks.push(
          worn(bitmap, record, frame, setOf(record), { exact }).then((out) => {
            row[frame] = out;
          }),
        );
      });
    });
    await Promise.all(asks);
  };
  return { worn, wornRows };
}

/**
 * A weapon's art held across a change of its wear: `hold(atlas, art)` answers `art` once it is in, and until then the art
 * last answered for the same weapon (`atlas`, its key without the wear), so a weapon crossing a tier mid-fight never
 * blinks out while its new frames load.
 */
export function createWearHold() {
  /** @type {Map<string, any>} */
  const last = new Map();
  return (/** @type {string} */ atlas, /** @type {any} */ art) => {
    if (!art) return last.get(atlas) ?? null;
    last.set(atlas, art);
    return art;
  };
}
