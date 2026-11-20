// The armour card's comparison block on the enhanced card: a cuirass that replaces a Leather Cuirass, the overall
// figure up 1.25, chest 6 to 9 and both arms 3 to 2. The comparison is handed in (compareBlock's `wear`), so no entity.
import { compareBlock } from '/src/ui/armourCard.js';
import { injectEnhancedStyle, injectEnhancedFonts } from '/src/ui/enhanced/enhancedStyle.js';

export const WEAR = {
  replaces: [{ name: 'Leather Cuirass' }],
  parts: [{ part: 3, before: 6, after: 9 }, { part: 1, before: 3, after: 2 }, { part: 2, before: 3, after: 2 }],
  damage: null, hands: null, overall: { before: 4.25, after: 5.5 },
};

export async function mount() {
  injectEnhancedStyle(document);
  injectEnhancedFonts(document);
  const card = document.createElement('div');
  card.className = 'card';
  card.style.cssText = 'position:fixed;left:320px;top:200px;width:320px';
  card.append(compareBlock(null, { group: 'Armor', name: 'Steel Cuirass' }, undefined, WEAR));
  document.body.append(card);
}
