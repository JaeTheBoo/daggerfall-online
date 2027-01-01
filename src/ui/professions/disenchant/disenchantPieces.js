// @ts-check
// The pieces of the pack that the Enchanting Station lists (ui/professions/disenchant/disenchantBench.js). The host wires
// the pack to it (scenes/professionsHost.js) and makes none of the list itself.
import { DISENCHANTER, essenceOf, piecePoints } from '../../../net/alchemyLaw.js';
import { recipeById } from '../../../net/recipeLaw.js';
import { itemLongName } from '../../../systems/item/itemInfo.js';
import { isLocked } from '../../../systems/item/itemLock.js';
import { lostGemLines } from '../../../systems/specialGems/specialGemWords.js';
import { tradeRefusal } from '../../../systems/tradePack.js';

/**
 * A piece the station lists: its `item` in the pack, the `points` it carries, the Arcane `essence` it gives, its `recipe`
 * (the experience's tier), and what goes with it (`loses`, the gems set in it for good).
 * @typedef {{ provenance: string, name: string, item: any, points: number, essence: number, recipe?: string,
 *   loses?: string }} CraftedPiece
 */

/** Whether a piece is crafted, so never loot, and may leave the pack: not worn, bound, a quest's or locked, and with no
 *  market act on it. @param {any} item @param {(provenance: string) => boolean} kept */
const mayLeave = (item, kept) =>
  item?.provenance &&
  typeof item.recipe === 'string' &&
  !tradeRefusal(item) &&
  !isLocked(item) &&
  !kept(item.provenance);

/**
 * The pack's crafted pieces that may leave it. One under one Essence stays listed with `essence` 0, and the page greys it
 * with the reason. A form with no enchantment points at all, a dish or a tool, is left off. `book` is the professions',
 * whose Enchanting choice at 50 doubles the Essence.
 * @param {any[] | null | undefined} items the pack
 * @param {{ kept?: (provenance: string) => boolean, book?: any }} [host] @returns {CraftedPiece[]}
 */
export function disenchantableOf(items, { kept = () => false, book = null } = {}) {
  const isDoubled = book?.track?.('enchanting')?.specs?.[50] === DISENCHANTER;
  return (items ?? [])
    .filter((item) => mayLeave(item, kept))
    .map((item) => {
      const loses = lostGemLines(item).join(' ');
      const points = piecePoints(recipeById(item.recipe), item.hand ?? null);
      return {
        provenance: item.provenance,
        name: itemLongName(item),
        item,
        points,
        essence: essenceOf(points, isDoubled),
        recipe: item.recipe,
        ...(loses ? { loses } : {}),
      };
    })
    .filter((piece) => piece.points > 0);
}
