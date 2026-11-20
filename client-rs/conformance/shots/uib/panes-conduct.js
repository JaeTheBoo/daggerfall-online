// The Code of Conduct card (ui/conductCard.js) shown, as it stands before a player's first line in the shared chat.
import { createConductCard } from '/src/ui/conductCard.js';
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';

export async function mount() {
  injectEnhancedStyle(document);
  const card = createConductCard({ agree() {}, register: () => () => {} });
  card.show();
  document.activeElement?.blur?.();
  await document.fonts?.ready;
}
