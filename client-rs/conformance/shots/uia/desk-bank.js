// The bank's purchase window on the house market: three houses, the second picked (no preview model).
import { cardsCanvas } from './cards-canvas.js';
import { preloadPurchaseArt, BankPurchaseWindow } from '/src/ui/bankPurchaseWindow.js';

export async function mount() {
  await cardsCanvas(async (deps) => {
    await preloadPurchaseArt(deps);
    const w = new BankPurchaseWindow({ houses: () => [{ meshRadius: 10 }, { meshRadius: 14 }, { meshRadius: 20 }] });
    w.selected = 1;
    return w;
  });
}
