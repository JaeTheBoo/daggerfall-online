// @ts-check
// The pictures of the crafting goods that Daggerfall has none for, from free photographs under the site's `art/goods/`
// folder. goodsPictures.json names each photograph, its author, its licence and the edits.
// systems/worldTick.js installs them. The game server runs that boot too: there they are registered and never fetched.
import { ZINC } from '../../net/professionLaw.js';
import { materialPictures } from './materialArt.js';

/** The pictures' archive (world/eliteGates/pseudoArchives.js registers it): a record a picture, in GOODS_ART's order. */
export const GOODS_PICTURE_ARCHIVE = 38394;

/** Every good with a picture of its own: its key in the Stores, its template and its file. */
export const GOODS_ART = Object.freeze(
  [ZINC].map(
    ({ key, templateIndex }) => Object.freeze({ key, templateIndex, file: `${key.replace(':', '-')}.png` }), // `metal:zinc` draws metal-zinc.png
  ),
);

/** Installs the goods' pictures on the texture door, once. */
export const installGoodsArt = materialPictures({
  archive: GOODS_PICTURE_ARCHIVE,
  folder: 'art/goods',
  pictures: GOODS_ART,
});
