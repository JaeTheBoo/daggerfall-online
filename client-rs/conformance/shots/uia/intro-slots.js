// The character slots on the profile card, Plus dress: the Crown of the Burning Door worn and held, nothing else; the
// Head slot open. No stage handed in, so the figure stands empty (the Rust draws no body either). At (20,20), 600 wide.
import { injectEnhancedStyle } from '/src/ui/enhanced/enhancedStyle.js';
import { characterSlots } from '/src/ui/characterSlots.js';

export async function mount() {
  injectEnhancedStyle(document);
  const flow = {
    wardrobe: { armory: 'a0000', armoryHeld: ['burningcrown'], titles: [], auras: [], icons: [], glyphs: [] },
    busy: false,
  };
  const card = document.createElement('div');
  card.className = 'card';
  card.style.cssText = 'position:absolute;left:20px;top:20px;width:600px;margin:0;padding:0;border:0;background:none;box-shadow:none';
  card.append(characterSlots(document, flow, {}).node());
  document.body.style.background = '#000';
  document.body.append(card);
}
