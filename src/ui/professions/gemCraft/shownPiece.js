// @ts-check
// A recipe's piece as a station shows it before it is made: its picture in the material chosen, and its enchantment points.
import { jewelHand } from '../../../net/recipeLaw.js';
import { itemEnchantmentPower } from '../../../systems/enchanting.js';
import { templateByIndex } from '../../../systems/item/itemTemplates.js';
import { mintPiece } from '../../../systems/smithItems.js';
import { pictureNode } from '../../menu/menuGlyphs.js';

/** No real piece's record: a piece that is only shown has none. */
const NO_RECORD = '0'.repeat(16);
const PLAIN_QUALITY = 1;

/**
 * The piece itself, or null for a recipe that makes none for the pack.
 * @param {any} recipe @param {{ dye?: number | null, spec50?: string | null }} [how] a garment's dye, and the crafter's choice at 50
 */
export const shownPiece = (recipe, { dye = null, spec50 = null } = {}) =>
  mintPiece({ recipe: recipe.id, quality: PLAIN_QUALITY, seed: 0, dye, hand: jewelHand(recipe, spec50) }, NO_RECORD);

/**
 * The piece's picture as an element, or null while it is made and where the player's files have none.
 * @param {any} recipe
 * @param {{ el: Function, provider: any, wake: () => void, box: number, dye?: number | null }} how `box` the side of the
 *   square it is fitted to, `wake` told when a late picture lands
 */
export function piecePictureNode(recipe, { el, provider, wake, box, dye = null }) {
  const piece = provider.itemPicture ? shownPiece(recipe, { dye }) : null;
  return piece && pictureNode(provider.itemPicture(piece, wake, box) ?? null, el, 'gem-piece-picture');
}

/** What a piece can hold: its points, what its kind of gear has without its material, and the material's share in percent.
 *  @param {any} recipe @param {string | null} spec50 @returns {{ total: number, base: number, percent: number }} */
export function shownPoints(recipe, spec50) {
  const piece = shownPiece(recipe, { spec50 });
  const total = piece ? itemEnchantmentPower(piece) : 0;
  const base = templateByIndex(recipe.templateIndex)?.enchantmentPoints ?? 0;
  return { total, base, percent: base > 0 ? Math.round((100 * total) / base) - 100 : 0 };
}
