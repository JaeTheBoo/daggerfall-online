// @ts-check
// THE AURUM COFFER'S PICTURES: a chest of dark oak planks bound in gold, the Aurum coin's sun struck on its lock plate,
// shut and full, or open and heaped with glowing gold. Each is the sprite forge's render of the coffer's model
// (tools/sprite-forge/items/coffer.py), a stand-in of AURUM_COFFER_ARCHIVE (world/eliteGates/pseudoArchives.js), so a
// billboard asks getTexture as it asks any of Daggerfall's. A billboard stands as big as its picture, so each render
// keeps its canvas: the body lies on the same rows of both, and the open one only adds the lid standing behind it.
import { forgeStandIn } from '../systems/studioArt/forgeRender.js';

/** The coffer's archive (world/eliteGates/pseudoArchives.js registers it) and its two pictures' records. */
export const AURUM_COFFER_ARCHIVE = 38351;
export const AURUM_COFFER_ART = Object.freeze({ shut: 0, open: 1 });
/** Each picture's size in texels: shut, 33 x 24 stands 0.83 m by 0.6 m; open, the lid stands up behind it. Odd wide, so
 *  the coin's sun has a middle texel. */
export const AURUM_COFFER_SIZE = Object.freeze({ shut: Object.freeze({ w: 33, h: 24 }), open: Object.freeze({ w: 33, h: 32 }) });

/** A record's render, its path under the studio. @param {number} record */
export const aurumCofferPath = (record) => `forge/coffer/${AURUM_COFFER_ARCHIVE}_${record}-0.png`;

let _registered = false;
/** THE PICTURES ON THE TEXTURE DOOR, once: each a stand-in of the coffer's archive, its render fetched when first asked.
 *  Answers how many registered. `fetchBytes` is the test's seam: it serves the renders from the tree.
 *  @param {(entries: any[]) => number} addVendorTextures @param {(path: string) => Promise<Uint8Array>} [fetchBytes] */
export function registerAurumCofferArt(addVendorTextures, fetchBytes = undefined) {
  if (_registered || typeof addVendorTextures !== 'function') return 0;
  _registered = true;
  return addVendorTextures(Object.values(AURUM_COFFER_ART).map((record) =>
    forgeStandIn({ archive: AURUM_COFFER_ARCHIVE, record, path: aurumCofferPath(record), fetchBytes })));
}
/** Test seam: unregistered. */
export function _resetAurumCofferArt() { _registered = false; }
