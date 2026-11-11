// @ts-check
// The sprite forge's crossbows in a forged body's hands (tools/sprite-forge/gear.py `build_crossbow`, layers.py
// CROSSBOW_LAYERS): each metal's crossbow, the owner's own model, is a layer of its own, held in the bow's frames in
// place of the class's bow. A class archive drawn with one of them is an archive of its own beside the class archive's
// (FORGE_CROSSBOWS_ARCHIVE, plus 512 a crossbow, plus the class archive's number), so no classic record changes: an
// Archer carrying a dwarven crossbow is TEXTURE.482 drawn with `crossbow_dwarven`. Each keeps its own colours: no dye
// lays a metal on it. A leaf.

import { isCrossbowTemplate, crossbowMetal } from '../../characters/crossbowIds.js';

/** The crossbow's metals, in their archives' order (characters/crossbowIds.js CROSSBOW_METALS). */
const METALS = Object.freeze(['iron', 'steel', 'silver', 'elven', 'dwarven', 'mithril']);
/** The base of the forged crossbows' archives, clear of every other block: crossbow `i` of class archive `a` is this
 *  plus 512 i plus a. */
export const FORGE_CROSSBOWS_ARCHIVE = 57344;
/** Each crossbow's layer, in its archives' order. */
export const FORGE_CROSSBOW_LAYERS = Object.freeze(METALS.map((metal) => `crossbow_${metal}`));
/** The last of the forged crossbows' archives. */
export const FORGE_CROSSBOWS_LAST = FORGE_CROSSBOWS_ARCHIVE + FORGE_CROSSBOW_LAYERS.length * 512 - 1;

/** A crossbow item's layer (`crossbow_dwarven`), or null for anything not a crossbow. @param {any} item */
export function forgeCrossbowLayerOf(item) {
  return item && isCrossbowTemplate(item.templateIndex) ? FORGE_CROSSBOW_LAYERS[crossbowMetal(item.material ?? 0)] : null;
}

/** A crossbow layer's dye: none, its colours are its own. */
export const forgeCrossbowDye = () => null;

/** Class archive `archive` drawn with crossbow `layer`: its archive, or null for a layer or an archive the range cannot
 *  hold. @param {number} archive @param {string} layer */
export function forgeCrossbowArchive(archive, layer) {
  const i = FORGE_CROSSBOW_LAYERS.indexOf(layer);
  return i >= 0 && Number.isInteger(archive) && archive > 0 && archive <= 511 ? FORGE_CROSSBOWS_ARCHIVE + i * 512 + archive : null;
}

/** Whether `archive` is one of the forged crossbows': no TEXTURE file, so its studio pictures stand in for one. */
export const isForgeCrossbowArchive = (/** @type {number} */ archive) =>
  archive > FORGE_CROSSBOWS_ARCHIVE && archive <= FORGE_CROSSBOWS_LAST;
