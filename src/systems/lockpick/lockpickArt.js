// @ts-check
// The Lockpick's own picture: the item forge's render of a hook pick and a tension wrench (tools/sprite-forge/items/
// trinkets.py), under a pseudo-archive of its own (world/eliteGates/pseudoArchives.js). Nothing is read from the player's
// data. It reaches every door an item's picture does as a stand-in of its archive (systems/textureReplacement.js
// addVendorTextures); systems/lockpick/lockpickItem.js registers it at its import. Not a DFU member.
import { forgeStandIn, fetchForgeRender } from '../studioArt/forgeRender.js';

/** The lockpick's pseudo-archive (registered in world/eliteGates/pseudoArchives.js), its one record. */
export const LOCKPICK_ARCHIVE = 38321;
export const LOCKPICK_ART = Object.freeze({ archive: LOCKPICK_ARCHIVE, record: 0 });
/** The render's path under the studio. */
export const LOCKPICK_PICTURE = 'forge/lockpick/38321_0-0.png';
/** Its longest side in texels: inside an item cell (ui/item/itemScroller.js CELL_W x SLOT_H, never enlarged). */
export const LOCKPICK_ART_SIDE = 22;

let _registered = false;
/**
 * The lockpick's picture on the texture door, once: a stand-in of its archive that fetches the render when the archive
 * is first asked. `addVendorTextures` is handed in, keeping this file free of the texture door's imports, and the fetch,
 * so a test serves the render from the tree. Answers how many were registered (0 the second time).
 * @param {(entries: any[]) => number} addVendorTextures
 * @param {(path: string) => Promise<Uint8Array>} [fetchBytes]
 */
export function registerLockpickArt(addVendorTextures, fetchBytes = fetchForgeRender) {
  if (_registered || typeof addVendorTextures !== 'function') return 0;
  _registered = true;
  return addVendorTextures([forgeStandIn({ ...LOCKPICK_ART, path: LOCKPICK_PICTURE, fetchBytes })]);
}
/** Test seam: unregistered. */
export function _resetLockpickArt() {
  _registered = false;
}
