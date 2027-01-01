// @ts-check
// The logs', the planks', the Resin's and the Heartwood's own pictures, from free photographs under the site's
// `art/wood/` folder. woodPictures.json names each photograph, its author, its licence and the edits.
// systems/worldTick.js installs them. The game server runs that boot too: there they are registered and never fetched.
import { LOGS, PLANKS, RESIN, HEARTWOOD } from '../../net/professionLaw.js';
import { materialPictures } from './materialArt.js';

/** The pictures' archive (world/eliteGates/pseudoArchives.js registers it): a record a picture, in WOOD_ART's order. */
export const WOOD_PICTURE_ARCHIVE = 38393;

/** Every wood with a picture of its own: its key in the Stores, its template and its file. */
export const WOOD_ART = Object.freeze(
  [...LOGS, ...PLANKS, RESIN, HEARTWOOD].map(({ key, templateIndex }) =>
    // `plank:oak` draws plank-oak.png, and `wood:resin` draws resin.png
    Object.freeze({ key, templateIndex, file: `${key.replace(/^wood:/, '').replace(':', '-')}.png` }),
  ),
);

/** Installs the woods' pictures on the texture door, once. */
export const installWoodArt = materialPictures({
  archive: WOOD_PICTURE_ARCHIVE,
  folder: 'art/wood',
  pictures: WOOD_ART,
});
