// @ts-check
// How a special gem's tile looks in the status row: the gem's own picture, framed in its rarity's colour, and its
// effect's sentence on the card over it.
import { GEM_PICTURE_ARCHIVE, specialGemPictureRecord } from '../../systems/loot/gemPicture.js';
import { SPECIAL_GEMS } from '../../net/specialGemLaw.js';
import { effectSentence } from '../../systems/specialGems/effectWords.js';
import { SPECIAL_GEM_RINGS } from '../socketWells.js';
import { requestFittedIcon } from '../textureCanvas.js';

/** @typedef {import('../../net/specialGemLaw.js').SpecialGem} SpecialGem */

/** The frame's colour. @param {SpecialGem} gem */
export const gemTileShade = (gem) => SPECIAL_GEM_RINGS[gem.rarity];
/** The gem's picture for the tile, or null until it is in. @param {SpecialGem} gem
 *  @param {{ box: number, dpr: number, onReady: () => void }} how */
export const gemTilePicture = (gem, how) =>
  requestFittedIcon(GEM_PICTURE_ARCHIVE, specialGemPictureRecord(SPECIAL_GEMS.indexOf(gem)), how);
/** What the card over the tile says. @param {SpecialGem} gem */
export const gemTileLine = (gem) => effectSentence(gem.effect);
