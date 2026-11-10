// @ts-check
// Puts every new item's own picture on the texture door: one stand-in a template, at its address in the item-art
// archives, painted the first time it is asked for, grained and snapped to the player's palette. Importing this file
// registers them.
import { addVendorTextures } from '../textureReplacement.js';
import { DF_GRAIN } from '../../world/dfLook.js';
import { ITEM_ART, itemArtAddress } from './itemArtTable.js';
import { paintItemArt } from './itemArtPaint.js';

let _registered = false;

/**
 * Registers the pictures once; answers how many (0 the second time). `addVendorTextures` is handed in so a test can
 * watch what is registered.
 * @param {(entries: any[]) => number} add
 */
export function registerItemArt(add) {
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
        look: true,   // snapped to the player's palette as it decodes (world/dfLook.js), as the forge's renders are
        grain: DF_GRAIN,   // its light grained first, as Daggerfall's own pictures are
        fileName: `item-art-${index}`,
        build: async () => {
          const pic = /** @type {{ width: number, height: number, colors: Uint8Array }} */ (paintItemArt(index));
          return { width: pic.width, height: pic.height, data: pic.colors };
        },
      };
    }),
  );
}
/** Test seam: unregistered. */
export function _resetItemArt() {
  _registered = false;
}

registerItemArt(addVendorTextures);
