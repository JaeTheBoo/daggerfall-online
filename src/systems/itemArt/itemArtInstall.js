// @ts-check
// Puts every new item's own picture on the texture door: one stand-in a template, at its address in the item-art
// archives, the item forge's render of its model (itemArtTable.js itemArtPicture), fetched the first time it is asked
// for and snapped to the player's palette as the forge's renders are, with no grain. Importing this file registers them.
import { addVendorTextures } from '../textureReplacement.js';
import { forgeRenderUrl, fetchForgeRender } from '../studioArt/forgeRender.js';
import { ITEM_ART, itemArtAddress, itemArtPicture } from './itemArtTable.js';

/** Template `index`'s render, its address on the site. */
export const itemArtUrl = (index, root = undefined) => forgeRenderUrl(itemArtPicture(index), root);

/** The render's bytes: the site's fetch. */
const fetchRender = (index) => fetchForgeRender(itemArtPicture(index));

let _registered = false;

/**
 * Registers the pictures once; answers how many (0 the second time). `addVendorTextures` and the fetch are handed in
 * so a test can watch what is registered and serve the renders from the tree.
 * @param {(entries: any[]) => number} add
 * @param {(index: number) => Promise<Uint8Array>} [fetchBytes]
 */
export function registerItemArt(add, fetchBytes = fetchRender) {
  if (_registered || typeof add !== 'function') return 0;
  _registered = true;
  return add(
    Object.keys(ITEM_ART).map((key) => {
      const index = Number(key);
      const { archive, record } = itemArtAddress(index);
      return {
        archive,
        record,
        frame: 0,
        standIn: true,
        look: true,   // a render: snapped to the player's palette as it decodes (world/dfLook.js), no grain
        fileName: `item-art-${index}`,
        load: () => fetchBytes(index),
      };
    }),
  );
}
/** Test seam: unregistered. */
export function _resetItemArt() {
  _registered = false;
}

registerItemArt(addVendorTextures);
