// @ts-check
// A set of crafting materials' own pictures, served beside the game under `art/`: each is hung on its item's template,
// and installed on the texture door as a mod's pictures are. woodArt.js and goodsArt.js each hold one set.
import { registerOwnItemImage } from '../item/itemTemplates.js';
import { fetchSiteArt } from '../siteArt.js';
import { addVendorTextures, isVendorArchive } from '../textureReplacement.js';

/**
 * Hangs a set of pictures on their items, a record each in the set's order, and answers the set's installer. That
 * registers them with the texture door once, again only after a test clears it, and answers how many it registered. A
 * picture's bytes are fetched when a slot first draws it, never at boot.
 * @param {{ archive: number, folder: string, pictures: readonly { templateIndex: number, file: string }[] }} set
 *   `folder` under the site's root, and each picture's file with its item's template
 * @returns {(options?: { fetchBytes?: (file: string) => Promise<Uint8Array> }) => number} `fetchBytes` a test's door
 */
export function materialPictures({ archive, folder, pictures }) {
  pictures.forEach(({ templateIndex }, record) => {
    const picture = Object.freeze({ archive, record });
    registerOwnItemImage(templateIndex, () => picture);
  });
  return ({ fetchBytes = (file) => fetchSiteArt(`${folder}/${file}`) } = {}) => {
    if (isVendorArchive(archive)) return 0;
    return addVendorTextures(
      pictures.map(({ file }, record) => ({
        archive,
        record,
        frame: 0,
        fileName: file,
        standIn: true,
        load: () => fetchBytes(file),
      })),
    );
  };
}
