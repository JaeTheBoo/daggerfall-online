// @ts-check
// The sprite forge's staffs in a forged body's hands (tools/sprite-forge/gear.py `build_staff`, layers.py
// STAFF_LAYERS): each metal's staff is a layer of its own, drawn where the class staff is. A class archive drawn with
// one of them is an archive of its own beside the class archive's (FORGE_STAFFS_ARCHIVE, plus 512 a staff, plus the
// class archive's number), so no classic record changes: a Mage carrying an ebony staff is TEXTURE.486 drawn with
// `staff_ebony`. A leaf.

// The weapons' tables are read when asked, never as this loads: the studio loads under the items' own modules.
import { WEAPONS, WEAPON_MATERIALS, weaponDyeColor } from '../../characters/weapons.js';

/** The weapon materials the forge makes a staff of, in their order (itemInfo.js MATERIAL_NAMES). */
const METALS = Object.freeze(['Iron', 'Steel', 'Silver', 'Elven', 'Dwarven', 'Mithril', 'Adamantium', 'Ebony', 'Orcish', 'Daedric']);
/** The base of the forged staffs' archives, past the bows': staff `i` of class archive `a` is this plus 512 i plus a.
 *  A literal so the pseudo-archive registry's sweep reads it; forge_staffs.test.js holds it at FORGE_BOWS_LAST + 1. */
export const FORGE_STAFFS_ARCHIVE = 50240;
/** Each staff's layer, in its archives' order. */
export const FORGE_STAFF_LAYERS = Object.freeze(METALS.map((metal) => `staff_${metal.toLowerCase()}`));
/** The last of the forged staffs' archives. */
export const FORGE_STAFFS_LAST = FORGE_STAFFS_ARCHIVE + FORGE_STAFF_LAYERS.length * 512 - 1;

/** A staff item's layer (`staff_iron`), or null for anything not a staff (and a metal past the forge's). @param {any} item */
export function forgeStaffLayerOf(item) {
  const metal = item && item.templateIndex === WEAPONS.Staff ? METALS[item.material ?? 0] : null;
  return metal ? `staff_${metal.toLowerCase()}` : null;
}

/** The dye a staff layer's metal is laid on: its metal's own weapon table (none for a layer not the forge's). @param {string} layer */
export function forgeStaffDye(layer) {
  const i = FORGE_STAFF_LAYERS.indexOf(layer);
  return i < 0 ? null : weaponDyeColor(WEAPON_MATERIALS[METALS[i]]);
}

/** Class archive `archive` drawn with staff `layer`: its archive, or null for a staff or an archive the range cannot hold. */
export function forgeStaffArchive(archive, layer) {
  const i = FORGE_STAFF_LAYERS.indexOf(layer);
  return i >= 0 && Number.isInteger(archive) && archive > 0 && archive <= 511 ? FORGE_STAFFS_ARCHIVE + i * 512 + archive : null;
}

/** Whether `archive` is one of the forged staffs': no TEXTURE file, so its studio pictures stand in for one. */
export const isForgeStaffArchive = (archive) => archive > FORGE_STAFFS_ARCHIVE && archive <= FORGE_STAFFS_LAST;
