// The classic loot panel (tooltip face): a chest with four rows, one a stack, one this player's own, row 1 lit,
// two rows above and three more below.
import { cardsCanvas } from './cards-canvas.js';
import { drawLootPanel } from '/src/ui/classicLootPanel.js';
import { nativeMetrics } from '/src/ui/native/nativePanel.js';

export const FRAME = {
  kind: 'items', title: 'Iron Chest', above: 2, rest: 3,
  rows: [{ name: 'Gold Pieces', stack: 140 }, { name: 'Steel Longsword' }, { name: 'Potion of Healing', stack: 3 },
    { name: 'Ruby', mine: true }],
};

export async function mount() {
  await cardsCanvas(async () => ({
    draw: (renderer, canvas, font) => drawLootPanel(renderer, nativeMetrics(canvas), font, FRAME, 1),
  }));
}
