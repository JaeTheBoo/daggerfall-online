// @ts-check
// The sprite forge's bows in a forged body's hands (tools/sprite-forge/gear.py `build_metal_bow`, layers.py
// BOW_LAYERS): each bow type in each metal is a layer of its own, drawn in the bow's frames in place of the class's
// bow. A class archive drawn with one of them is an archive of its own beside the class archive's (FORGE_BOWS_ARCHIVE,
// plus 512 a bow, plus the class archive's number), so no classic record changes: an Archer carrying a daedric short
// bow is TEXTURE.482 drawn with `bow_short_daedric`. A leaf.

// The weapons' tables are read when asked, never as this loads: the studio loads under the items' own modules.
import { WEAPONS, WEAPON_MATERIALS, weaponDyeColor } from '../../characters/weapons.js';

/** The weapon materials the forge makes a bow of, in their order (itemInfo.js MATERIAL_NAMES). */
const METALS = Object.freeze(['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric']);
/** The base of the forged bows' archives: bow `i` of class archive `a` is this plus 512 i plus a. */
export const FORGE_BOWS_ARCHIVE = 40000;
/** Each bow's layer, in its archives' order: the long bow in each metal, then the short. */
export const FORGE_BOW_LAYERS = Object.freeze(
  ['long', 'short'].flatMap((kind) => METALS.map((metal) => `bow_${kind}_${metal.toLowerCase()}`)),
);
/** The last of the forged bows' archives. */
export const FORGE_BOWS_LAST = FORGE_BOWS_ARCHIVE + FORGE_BOW_LAYERS.length * 512 - 1;
const kindOf = (template) => (template === WEAPONS.Long_Bow ? 'long' : template === WEAPONS.Short_Bow ? 'short' : null);

/** A bow item's layer (`bow_long_iron`), or null for anything not a bow (and a metal past the forge's). @param {any} item */
export function forgeBowLayerOf(item) {
  const kind = item ? kindOf(item.templateIndex) : null;
  const metal = METALS[item?.material ?? 0];
  return kind && metal ? `bow_${kind}_${metal.toLowerCase()}` : null;
}

/** The dye a bow layer's metal is laid on: its metal's own weapon table (none for a layer not the forge's). @param {string} layer */
export function forgeBowDye(layer) {
  const i = FORGE_BOW_LAYERS.indexOf(layer);
  return i < 0 ? null : weaponDyeColor(WEAPON_MATERIALS[METALS[i % METALS.length]]);
}

/** Class archive `archive` drawn with bow `layer`: its archive, or null for a bow or an archive the range cannot hold. */
export function forgeBowArchive(archive, layer) {
  const i = FORGE_BOW_LAYERS.indexOf(layer);
  return i >= 0 && Number.isInteger(archive) && archive > 0 && archive <= 511 ? FORGE_BOWS_ARCHIVE + i * 512 + archive : null;
}

/** Whether `archive` is one of the forged bows': no TEXTURE file, so its studio pictures stand in for one. */
export const isForgeBowArchive = (archive) => archive > FORGE_BOWS_ARCHIVE && archive <= FORGE_BOWS_LAST;
