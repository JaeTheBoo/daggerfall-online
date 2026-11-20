// The set block on a set piece's card (compact): Malacath's Bulwark, none worn, asleep offline.
import { setCard } from '/src/ui/setCard.js';
import { injectEnhancedStyle, injectEnhancedFonts } from '/src/ui/enhanced/enhancedStyle.js';

export async function mount() {
  injectEnhancedStyle(document);
  injectEnhancedFonts(document);
  const item = { group: 'Armor', templateIndex: 102, name: 'Orcish Cuirass', sigil: { party: 1, xp: 0, set: 'malacath' } };
  const card = document.createElement('div');
  card.className = 'card';
  card.style.cssText = 'position:fixed;left:300px;top:150px;width:360px';
  card.append(setCard(item, {}));
  document.body.append(card);
}
