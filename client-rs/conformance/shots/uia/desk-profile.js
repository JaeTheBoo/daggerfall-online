// The Inspect card for Ada: a level 12 Breton Mage's answered card (eight attributes, three vitals, nothing worn).
import { createProfileWindow, profileView } from '/src/ui/profileWindow.js';

export const CARD = { level: 12, attrs: [55, 60, 48, 52, 45, 50, 40, 65], vitals: [90, 140, 120], look: { race: 'Breton', class: 'Mage' } };

export async function mount() {
  document.body.style.background = '#000';
  const w = createProfileWindow({});
  w.show('p1', profileView({ name: 'Ada', card: CARD, state: 'answered' }));
  await document.fonts?.ready;
}
