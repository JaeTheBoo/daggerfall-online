// @ts-check
// The colours of what a crafted piece is made of, where Daggerfall draws every one alike: an accessory in its Silver,
// Gold or Platinum, and a bow or a Staff in its wood. Each table moves the picture's own palette places to other places
// of the same palette, as Daggerfall's dyes do (characters/dyes.js), so the picture stays the player's own and nothing
// of it ships. A bow's string and a Staff's tips keep their metal's dye.

/** A palette place for each place a picture uses, by the metal. @typedef {Map<number, number>} Places */

/** @param {number[]} from the places of a picture's metal @param {Partial<Record<Metal, number[]>>} to where each moves; a
 *  metal left out is the one the game's picture already shows
 *  @returns {Readonly<Record<Metal, Places>>} */
const metals = (from, to) => {
  const placesOf = (/** @type {number[]|undefined} */ row) =>
    new Map(from.map((place, index) => [place, row ? row[index] : place]));
  return Object.freeze({ silver: placesOf(to.silver), gold: placesOf(to.gold), platinum: placesOf(to.platinum) });
};
/** @typedef {'silver'|'gold'|'platinum'} Metal */

/** The six accessories a jeweler makes. */
const ACCESSORIES = Object.freeze({
  ring: metals([69, 71, 72, 73, 146, 147, 148, 149, 150, 151, 152, 153], {
    silver: [120, 123, 124, 126, 112, 114, 116, 118, 120, 122, 124, 125],
    platinum: [82, 84, 86, 90, 112, 80, 80, 81, 82, 83, 86, 88],
  }),
  mark: metals([83, 84, 86, 87, 88, 89, 90, 92, 94, 108, 111, 117, 118, 119, 120, 121, 122, 123, 125, 127], {
    gold: [147, 148, 151, 152, 153, 154, 155, 157, 159, 156, 159, 147, 149, 150, 151, 153, 154, 155, 157, 159],
    platinum: [112, 80, 81, 81, 82, 82, 83, 86, 90, 84, 90, 112, 80, 81, 81, 82, 82, 83, 86, 90],
  }),
  bracelet: metals([65, 67, 78, 79, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159], {
    silver: [112, 115, 125, 126, 116, 117, 119, 120, 121, 121, 122, 123, 124, 124, 125],
    platinum: [112, 80, 88, 90, 80, 81, 82, 82, 82, 82, 83, 84, 86, 86, 88],
  }),
  bracer: metals([63, 79, 90, 91, 92, 93, 94, 109, 110, 111, 121, 122, 123, 125, 127, 139, 140, 158, 159, 206], {
    silver: [126, 126, 119, 120, 122, 124, 125, 122, 123, 125, 114, 116, 118, 123, 126, 120, 121, 123, 124, 125],
    gold: [158, 158, 151, 152, 154, 156, 157, 154, 155, 157, 146, 148, 150, 155, 158, 152, 153, 155, 156, 157],
    platinum: [90, 90, 82, 82, 83, 86, 88, 83, 84, 88, 80, 80, 81, 84, 90, 82, 82, 84, 86, 88],
  }),
  amulet: metals([83, 86, 93, 112, 113, 114, 115, 116, 117, 118, 119, 121, 122, 208, 210, 211], {
    gold: [150, 153, 157, 146, 147, 148, 149, 149, 150, 151, 152, 154, 154, 152, 152, 152],
    platinum: [81, 82, 84, 112, 112, 80, 80, 80, 81, 81, 82, 82, 82, 81, 81, 82],
  }),
  torc: metals([147, 148, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159], {
    silver: [113, 114, 117, 119, 120, 121, 122, 123, 124, 125, 125, 126],
    platinum: [112, 80, 81, 82, 82, 82, 83, 84, 86, 88, 88, 90],
  }),
});
const ACCESSORY_IDS = Object.keys(ACCESSORIES);

/** The browns of the game's pictures of bows and Staves. */
const BROWNS = Object.freeze([
  34, 35, 36, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 68, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 158, 159, 208, 209,
  210, 211, 212, 213, 214, 215, 253,
]);
/** Those browns in each wood, in the same order. */
const WOODS = Object.freeze({
  pine: [
    64, 64, 65, 65, 66, 66, 66, 67, 68, 68, 68, 71, 74, 64, 65, 65, 65, 66, 66, 67, 68, 71, 74, 74, 71, 74, 65, 65, 65,
    65, 65, 65, 65, 66, 74,
  ],
  oak: [
    68, 68, 70, 70, 71, 71, 71, 72, 74, 74, 74, 75, 77, 68, 70, 70, 70, 71, 71, 72, 74, 75, 77, 77, 75, 77, 70, 70, 70,
    70, 70, 70, 70, 71, 77,
  ],
  cherry: [
    34, 34, 35, 35, 176, 176, 176, 180, 181, 181, 181, 185, 252, 34, 35, 35, 35, 176, 176, 180, 181, 185, 252, 252, 185,
    252, 35, 35, 35, 35, 35, 35, 35, 176, 252,
  ],
  teak: [
    69, 69, 182, 182, 183, 183, 183, 184, 186, 186, 186, 187, 189, 69, 182, 182, 182, 183, 183, 184, 186, 187, 189, 189,
    187, 189, 182, 182, 182, 182, 182, 182, 182, 183, 189,
  ],
  mahogany: [
    180, 180, 181, 181, 248, 248, 248, 249, 251, 251, 251, 252, 254, 180, 181, 181, 181, 248, 248, 249, 251, 252, 254,
    254, 252, 254, 181, 181, 181, 181, 181, 181, 181, 248, 254,
  ],
  ironwood: [
    25, 25, 27, 27, 31, 31, 31, 31, 76, 76, 76, 45, 79, 25, 27, 27, 27, 31, 31, 31, 76, 45, 79, 79, 45, 79, 27, 27, 27,
    27, 27, 27, 27, 31, 79,
  ],
  ghostwood: [
    112, 112, 80, 80, 81, 81, 81, 82, 83, 83, 83, 85, 87, 112, 80, 80, 80, 81, 81, 82, 83, 85, 87, 87, 85, 87, 80, 80,
    80, 80, 80, 80, 80, 81, 87,
  ],
});
const WOOD_IDS = Object.keys(WOODS);
/** @type {readonly Places[]} */
const WOOD_PLACES = Object.freeze(
  Object.values(WOODS).map((row) => new Map(BROWNS.map((place, index) => [place, row[index]]))),
);
/** Each wood's middle colour, for a picture that comes in full colour from a texture pack and has no palette places. */
const WOOD_TINTS = Object.freeze({
  pine: [214, 176, 128],
  oak: [150, 110, 68],
  cherry: [180, 106, 82],
  teak: [138, 82, 42],
  mahogany: [112, 38, 12],
  ironwood: [112, 94, 72],
  ghostwood: [188, 188, 200],
});

// ── The dye a finish is asked by ─────────────────────────────────────

/** A picture's dye target past Daggerfall's own two: one for each accessory, then one for each wood. */
const ACCESSORY_TARGETS_AT = 16;
const WOOD_TARGETS_AT = 32;
/** An accessory's dye past Daggerfall's own: one for each metal. A texture pack names no picture by one, so its plain
 *  picture never stands in for a metal's. */
const METAL_DYES = Object.freeze(/** @type {Record<Metal, number>} */ ({ silver: 101, gold: 102, platinum: 103 }));
const METAL_IDS = /** @type {Metal[]} */ (Object.keys(METAL_DYES));

/** Whether a dye target is a wood's. @param {number|null} target */
export const isWoodTarget = (target) => target !== null && target >= WOOD_TARGETS_AT;
/** @param {number} target */
const accessoryOf = (target) => ACCESSORY_IDS[target - ACCESSORY_TARGETS_AT];

/** A crafted piece's kind and material, by the recipe it was made by (`ring:gold:set`, `longbow:oak`). @param {any} item */
const madeOf = (item) => (typeof item?.recipe === 'string' && !item.artifact ? item.recipe.split(':') : []);

/** The dye target of a bow or a Staff made of a wood, or null for any other item. @param {any} item @returns {number|null} */
export function woodTargetOf(item) {
  const [, material] = madeOf(item);
  return item?.group === 'Weapons' && WOOD_IDS.includes(material) ? WOOD_TARGETS_AT + WOOD_IDS.indexOf(material) : null;
}

/** Hircine's Ring: the only picture of a ring the game has that is big enough to read. A Ring is its band alone. */
const RING_PICTURE = Object.freeze({ archive: 432, record: 26 });

/**
 * The picture of a crafted accessory in its metal, as the pack's pictures are named; null for any other item.
 * @param {any} item @param {{ archive: number, record: number }} plain the picture of its template
 * @returns {{ archive: number, record: number, dye: number, dyeTarget: number }|null}
 */
export function accessoryPicture(item, plain) {
  const [piece, metal] = madeOf(item);
  if (
    item?.group !== 'Jewellery' ||
    !ACCESSORY_IDS.includes(piece) ||
    !METAL_IDS.includes(/** @type {Metal} */ (metal))
  )
    return null;
  return {
    ...(piece === 'ring' ? RING_PICTURE : plain),
    dye: METAL_DYES[/** @type {Metal} */ (metal)],
    dyeTarget: ACCESSORY_TARGETS_AT + ACCESSORY_IDS.indexOf(piece),
  };
}

// ── The picture in its finish ────────────────────────────────────────

/**
 * Where a finish moves a palette place, or null where it leaves the place to the dye: every place of an accessory is its
 * finish's, and only the browns of a bow or a Staff are.
 * @param {number} index @param {number|null} dye @param {number|null} target @returns {number|null}
 */
export function finishedIndex(index, dye, target) {
  if (target === null || target < ACCESSORY_TARGETS_AT) return null;
  if (isWoodTarget(target)) return WOOD_PLACES[target - WOOD_TARGETS_AT]?.get(index) ?? null;
  const metal = METAL_IDS.find((id) => METAL_DYES[id] === dye);
  const tables = /** @type {Record<string, Record<Metal, Places>>} */ (ACCESSORIES)[accessoryOf(target)];
  return (metal && tables?.[metal].get(index)) ?? index;
}

/** The rows of Hircine's Ring that make a band: its lower half, turned over to close the top, then the half itself. The
 *  wolf's head above them is left out. */
const BAND_ROWS = Object.freeze([19, 18, 17, 16, 15, 12, 13, 14, 15, 16, 17, 18, 19]);

/**
 * A finish's picture before its colours: a Ring is cut from the bigger picture it uses, in the middle of the same space;
 * any other picture is as it came.
 * @template {{ width: number, height: number, data: Uint8Array }} Bitmap
 * @param {Bitmap} bitmap @param {number|null} target @returns {Bitmap}
 */
export function cutForFinish(bitmap, target) {
  if (target === null || accessoryOf(target) !== 'ring') return bitmap;
  const { width, height } = bitmap;
  const data = new Uint8Array(width * height);
  const top = Math.max(0, Math.floor((height - BAND_ROWS.length) / 2));
  BAND_ROWS.forEach((row, index) => {
    if (row < height) data.set(bitmap.data.subarray(row * width, (row + 1) * width), (top + index) * width);
  });
  return { ...bitmap, data };
}

/** The hues of wood in a full-colour picture, in degrees, and the least colour one has. */
const WOOD_HUES = Object.freeze([10, 55]);
const WOOD_COLOUR_LEAST = 0.25;
/** How bright the middle of a full-colour picture's wood is, and how far from its tint a shade may go. */
const WOOD_BRIGHTNESS = 0.55;
const SHADE_RANGE = Object.freeze([0.3, 1.35]);

/** Whether a colour is a wood's brown. @param {number} red @param {number} green @param {number} blue */
function isBrown(red, green, blue) {
  const high = Math.max(red, green, blue);
  const spread = high - Math.min(red, green, blue);
  if (high !== red || spread < high * WOOD_COLOUR_LEAST || spread === 0) return false;
  const hue = (60 * (green - blue)) / spread;
  return hue >= WOOD_HUES[0] && hue <= WOOD_HUES[1];
}

/**
 * A texture pack's picture of a bow or a Staff with its browns in the piece's wood; any other target's picture is as it
 * came. The picture handed in is not changed.
 * @template {{ colors: Uint8ClampedArray|Uint8Array }} Picture
 * @param {Picture} picture @param {number|null} target @returns {Picture}
 */
export function tintedForFinish(picture, target) {
  if (!isWoodTarget(target) || !picture?.colors) return picture;
  const tint = /** @type {Record<string, number[]>} */ (WOOD_TINTS)[WOOD_IDS[Number(target) - WOOD_TARGETS_AT]];
  if (!tint) return picture;
  const colors = new Uint8ClampedArray(picture.colors);
  for (let at = 0; at < colors.length; at += 4) {
    const [red, green, blue, alpha] = colors.subarray(at, at + 4);
    if (alpha === 0 || !isBrown(red, green, blue)) continue;
    const shade = Math.min(SHADE_RANGE[1], Math.max(SHADE_RANGE[0], red / 255 / WOOD_BRIGHTNESS));
    colors.set(
      tint.map((channel) => channel * shade),
      at,
    );
  }
  return { ...picture, colors };
}
