// The item maker on its first tab with an empty pack and 1500 gold: nothing picked, no enchantments.
import { cardsCanvas } from './cards-canvas.js';
import { preloadItemMakerArt, ItemMakerWindow } from '/src/ui/item/itemMakerWindow.js';

export async function mount() {
  await cardsCanvas(async (deps) => {
    await preloadItemMakerArt(deps);
    const player = { goldPieces: 1500, items: [] };
    const w = new ItemMakerWindow({ packItems: () => [], player, entity: player });
    // a throw inside the frame loop would only stall the shot: say it instead
    return { draw: (...a) => { try { w.draw(...a); } catch (e) { console.error(String(e.stack).slice(0, 300)); } } };
  });
}
