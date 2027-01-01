// The enhanced pack's pages. DFU's window has four tabs (Weapons & Armor, Magic, Clothing & Misc, Ingredients), and the
// classic pack keeps them (nativeInventory.js filterByTab); the enhanced pack has the ten a player looks for.
// An enchanted piece is on Magic whatever it is, as DFU files it, and that is asked first. Gems holds the gems, though DFU
// counts them as ingredients, and what goes with them: Unknown Gems, imprint gems and Socket Kits. Valuables holds the
// jewellery, the deeds, the paintings, the wallet and the gates' stones, and Misc the rest, the horse and the cart too.
// The pages are a partition: every item not worn is on exactly one, and together they hold what DFU's four tabs hold.

import { isEquipped } from '../systems/equip.js';
import { isEnchanted, LETTER_OF_CREDIT_TEMPLATE } from '../systems/inventory.js';
import { isIngredientTemplate } from './native/nativeInventory.js';
import { SPELLBOOK_TEMPLATE_INDEX } from '../systems/spell/spellMaker.js';
import { POTION_TEMPLATE_INDEX } from '../systems/loot/loot.js';
import { isCardBinder, isIliacCard } from '../systems/iliac/iliacItems.js'; // CARDS8: the binder and its cards
import { isWalletItem } from '../systems/walletItem.js'; // WALLET1: the wallet is a valuable
import { gemKindOf } from '../systems/loot/lootRarity.js';
import { isUnknownGem } from '../net/unknownGemLaw.js';
import { specialGemOf } from '../net/specialGemLaw.js';
import { isSocketKit } from '../systems/socketKitItems.js';
import { isImprintGem } from '../systems/loot/imprintGem.js';

/** The pages, in the order the spine shows them: [id, label]. */
export const PACK_PAGES = Object.freeze([
  ['weapons', 'Weapons'],
  ['armor', 'Armor'],
  ['clothing', 'Clothing'],
  ['magic', 'Magic'],
  ['potions', 'Potions'],
  ['ingredients', 'Ingredients'],
  ['gems', 'Gems'],
  ['books', 'Books'],
  ['valuables', 'Valuables'],
  ['misc', 'Misc'],
]);
export const PAGE_IDS = Object.freeze(PACK_PAGES.map(([id]) => id));

const VALUABLES = new Set(['Gems', 'Jewellery', 'Currency', 'Paintings', 'Deeds', 'Artifacts']);
const CLOTHING = new Set(['MensClothing', 'WomensClothing']);

/** The page an item lives on. Total: every item answers one page. */
export function pageOf(it) {
  if (!it) return 'misc';
  // DFU's Magic page first, as AddLocalItem asks it (nativeInventory.js
  // filterByTab): enchanted anything, and the spellbook.
  if (isEnchanted(it) || it.templateIndex === SPELLBOOK_TEMPLATE_INDEX) return 'magic';
  const g = it.group;
  if (g === 'Weapons') return 'weapons';
  if (g === 'Armor') return 'armor';
  if (CLOTHING.has(g)) return 'clothing';
  if (g === 'UselessItems1' && it.templateIndex === POTION_TEMPLATE_INDEX) return 'potions';
  if (gemKindOf(it) || isUnknownGem(it) || specialGemOf(it) || isImprintGem(it) || isSocketKit(it)) return 'gems'; // before the ingredient test: DFU's gem is one
  // WALLET1: the wallet and the letter of credit, though both are DFU's miscellany (UselessItems2; MiscItems 275) - the
  // letter's group alone filed it under misc while this page's own words promised it here
  if (VALUABLES.has(g) || isWalletItem(it) || (g === 'MiscItems' && it.templateIndex === LETTER_OF_CREDIT_TEMPLATE))
    return 'valuables';
  if (isIngredientTemplate(it.templateIndex)) return 'ingredients';
  if (g === 'Books' || g === 'Maps' || isCardBinder(it) || isIliacCard(it)) return 'books'; // CARDS8: the binder and its cards with the books
  return 'misc';
}

/** FilterLocalItems' first line (a worn item leaves the list), then
 *  the page. */
export const filterByPage = (items, page) => items.filter((it) => !isEquipped(it) && pageOf(it) === page);
