// @ts-check
// The logs', the planks', the Resin's and the Heartwood's own pictures, from free photographs under the site's
// `art/wood/` folder. woodPictures.json names each photograph, its author, its licence and the edits.
// systems/worldTick.js installs them. The game server runs that boot too: there they are registered and never fetched.
import { LOGS, PLANKS, RESIN, HEARTWOOD } from '../../net/professionLaw.js';
import { registerOwnItemImage } from '../item/itemTemplates.js';
import { fetchSiteArt } from '../siteArt.js';
import { addVendorTextures, vendorTextureCount } from '../textureReplacement.js';

/** The folder under the site's root the pictures are served from. */
const WOOD_ART_DIR = 'art/wood';
/** The pictures' archive (world/eliteGates/pseudoArchives.js registers it): a record a picture, in WOOD_ART's order. */
export const WOOD_PICTURE_ARCHIVE = 38393;

/** Every wood with a picture of its own: its key in the Stores, its template and its file. */
export const WOOD_ART = Object.freeze(
  [...LOGS, ...PLANKS, RESIN, HEARTWOOD].map(({ key, templateIndex }) =>
    // `plank:oak` draws plank-oak.png, and `wood:resin` draws resin.png
    Object.freeze({ key, templateIndex, file: `${key.replace(/^wood:/, '').replace(':', '-')}.png` }),
  ),
);

WOOD_ART.forEach(({ templateIndex }, record) => {
  const picture = Object.freeze({ archive: WOOD_PICTURE_ARCHIVE, record });
  registerOwnItemImage(templateIndex, () => picture);
});

let installed = false;
/**
 * Registers the pictures with the texture door, once: again only after a test clears the door. A picture's bytes are
 * fetched when a slot first draws it, never at boot.
 * @param {{ fetchBytes?: (file: string) => Promise<Uint8Array> }} [options] `fetchBytes` a test's door
 * @returns {number} the entries registered (0 when already done)
 */
export function installWoodArt({ fetchBytes = (file) => fetchSiteArt(`${WOOD_ART_DIR}/${file}`) } = {}) {
  if (installed && vendorTextureCount() > 0) return 0;
  installed = true;
  return addVendorTextures(
    WOOD_ART.map(({ file }, record) => ({
      archive: WOOD_PICTURE_ARCHIVE,
      record,
      frame: 0,
      fileName: file,
      standIn: true,
      load: () => fetchBytes(file),
    })),
  );
}
