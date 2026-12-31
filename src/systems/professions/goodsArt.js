// @ts-check
// The metals', stones', hides', leathers' and cloths' own pictures, from free photographs under the site's `art/goods/`
// folder. goodsPictures.json names each photograph, its author, its licence and the edits.
// systems/worldTick.js installs them. The game server runs that boot too: there they are registered and never fetched.
import { CHARCOAL, HIDE_TEMPLATES, INGOTS, METALS, MORTAR, STONES, ZINC } from '../../net/professionLaw.js';
import { materialPictures } from './materialArt.js';

/** The pictures' archive (world/eliteGates/pseudoArchives.js registers it): a record a picture, in GOODS_ART's order. */
export const GOODS_PICTURE_ARCHIVE = 38394;

/** The metals of Daggerfall's whose picture other goods share there. The rest are drawn as Daggerfall draws them. */
const PICTURED_METALS = new Set(['metal:lodestone', 'metal:lead', 'metal:copper', 'metal:brass', 'metal:platinum']);

/** Every good with a picture of its own: its key in the Stores, its template and its file. */
export const GOODS_ART = Object.freeze(
  [
    ...METALS.filter((metal) => PICTURED_METALS.has(metal.key)),
    ZINC,
    ...INGOTS,
    ...STONES,
    MORTAR,
    CHARCOAL,
    ...HIDE_TEMPLATES,
  ].map(
    ({ key, templateIndex }) => Object.freeze({ key, templateIndex, file: `${key.replace(':', '-')}.png` }), // `metal:zinc` draws metal-zinc.png
  ),
);

/** Installs the goods' pictures on the texture door, once. */
export const installGoodsArt = materialPictures({
  archive: GOODS_PICTURE_ARCHIVE,
  folder: 'art/goods',
  pictures: GOODS_ART,
});
