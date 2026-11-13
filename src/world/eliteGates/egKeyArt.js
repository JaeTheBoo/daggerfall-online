// @ts-check
// The Weir Key's own picture: the item forge's render of a Battlemage's key in gold leaf, its bow a ring round a blue
// stone, a collar at the bow and a two-step bit (tools/sprite-forge/items/trinkets.py), kept in the Spire's archive block
// (world/eliteGates/pseudoArchives.js EG_ARCH_BLOCK.key). Nothing is read from the player's data. It reaches every door
// an item's picture does as a stand-in of its archive (systems/textureReplacement.js addVendorTextures): the lists' icon
// drawer asks `getTexture(archive)`, and systems/eliteGates/weirKey.js registers it at its import. Not a DFU member.
import { forgeStandIn, fetchForgeRender } from '../../systems/studioArt/forgeRender.js';
import { EG_ARCH_BLOCK } from './pseudoArchives.js';

/** Where the key's picture is kept: the arch's block's second number, record 0. */
export const WEIR_KEY_ART = Object.freeze({ archive: EG_ARCH_BLOCK.key, record: 0 });
/** The render's path under the studio. */
export const WEIR_KEY_PICTURE = 'forge/weirkey/38282_0-0.png';
/** Its longest side in texels: wide as a key lies, inside an item cell. */
export const EG_KEY_ART_SIDE = 31;

let _registered = false;
/**
 * The key's picture on the texture door, once: a stand-in of its archive (no TEXTURE file is it) that fetches the render
 * when the archive is first asked. `addVendorTextures` and the fetch are handed in (a test serves the render from the
 * tree). Answers how many were registered (0 the second time).
 * @param {(entries: any[]) => number} addVendorTextures
 * @param {(path: string) => Promise<Uint8Array>} [fetchBytes]
 */
export function registerWeirKeyArt(addVendorTextures, fetchBytes = fetchForgeRender) {
  if (_registered || typeof addVendorTextures !== 'function') return 0;
  _registered = true;
  return addVendorTextures([forgeStandIn({ ...WEIR_KEY_ART, path: WEIR_KEY_PICTURE, fetchBytes })]);
}
/** Test seam: unregistered. */
export function _resetWeirKeyArt() {
  _registered = false;
}
