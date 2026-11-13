// @ts-check
// Starglass's own picture: the item forge's render of a shard of the fallen star's glass, cut in facets, a violet vein
// through it (tools/sprite-forge/items/trinkets.py), under a pseudo-archive of its own (world/eliteGates/
// pseudoArchives.js). Nothing is read from the player's data. It reaches every door an item's picture does as a stand-in
// of its archive (systems/textureReplacement.js addVendorTextures); systems/starfall/starglass.js registers it at its
// import. Not a DFU member.
import { forgeStandIn, fetchForgeRender } from '../../systems/studioArt/forgeRender.js';

/** Starglass's pseudo-archive (registered in world/eliteGates/pseudoArchives.js), its one record. */
export const STARGLASS_ARCHIVE = 38302;
export const STARGLASS_ART = Object.freeze({ archive: STARGLASS_ARCHIVE, record: 0 });
/** The render's path under the studio. */
export const STARGLASS_PICTURE = 'forge/starglass/38302_0-0.png';
/** Its longest side in texels: an upright shard inside an item cell (ui/item/itemScroller.js CELL_W x SLOT_H). */
export const STARGLASS_ART_SIDE = 21;

let _registered = false;
/**
 * Starglass's picture on the texture door, once: a stand-in of its archive that fetches the render when the archive is
 * first asked. `addVendorTextures` and the fetch are handed in (a test serves the render from the tree). Answers how
 * many were registered (0 the second time).
 * @param {(entries: any[]) => number} addVendorTextures
 * @param {(path: string) => Promise<Uint8Array>} [fetchBytes]
 */
export function registerStarglassArt(addVendorTextures, fetchBytes = fetchForgeRender) {
  if (_registered || typeof addVendorTextures !== 'function') return 0;
  _registered = true;
  return addVendorTextures([forgeStandIn({ ...STARGLASS_ART, path: STARGLASS_PICTURE, fetchBytes })]);
}
/** Test seam: unregistered. */
export function _resetStarglassArt() {
  _registered = false;
}
