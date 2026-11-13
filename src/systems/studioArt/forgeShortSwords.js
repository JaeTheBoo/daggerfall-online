// @ts-check
// The owner's short swords (tools/sprite-forge/gear.py OWNER_SWORD). A metal the owner modelled a short sword for draws
// it for the short blades, where every other blade of that metal draws its long sword. On the body it is a layer of
// its own (`sword_orcish_short`); in the hand it is a make of its own of the sword's layers (`weapon_OrcishShort`).

/** The Shortsword and the Wakazashi: the blades a short sword stands for (tools/sprite-forge/dollweapons.py). */
export const SHORT_BLADES = Object.freeze(new Set([116, 117]));
/** The metals with a short sword of the owner's, as the game names them (itemInfo.js MATERIAL_NAMES). */
export const SHORT_SWORD_METALS = Object.freeze(new Set(['Orcish']));
/** What a short sword's make is named with past its metal's (tools/sprite-forge/fpsword.py SHORT). */
export const SHORT_MAKE = 'Short';

/**
 * Whether `item`, in `metal` (its MATERIAL_NAMES name, either case), is a short blade of a metal with a short sword.
 * @param {any} item @param {string | null | undefined} metal
 */
export function isShortSword(item, metal) {
  if (!metal || !SHORT_BLADES.has(item?.templateIndex)) return false;
  const name = metal[0].toUpperCase() + metal.slice(1).toLowerCase();
  return SHORT_SWORD_METALS.has(name);
}

/**
 * The make a sword's first-person layers are drawn in: its metal's (`Orcish`), or its short sword's (`OrcishShort`).
 * @param {any} item @param {string | null} metal its MATERIAL_NAMES name
 */
export const swordMake = (item, metal) => (metal && isShortSword(item, metal) ? `${metal}${SHORT_MAKE}` : metal);

/**
 * The body layer a short blade is held as (`sword_orcish_short`), or null where its metal has no short sword.
 * @param {any} item @param {string | null} metal its MATERIAL_NAMES name, either case
 */
export const shortSwordLayer = (item, metal) => (metal && isShortSword(item, metal) ? `sword_${metal.toLowerCase()}_short` : null);
