// The transport window on MOVE00I0: a horse owned, no cart, a ship near, a Dwarven Dragon owned.
import { cardsCanvas } from './cards-canvas.js';
import { preloadTransportArt, TransportWindow } from '/src/ui/transportWindow.js';

export async function mount() {
  await cardsCanvas(async (deps) => {
    await preloadTransportArt(deps);
    return new TransportWindow({ hasHorse: true, hasCart: false, shipAvailable: true, hasDragon: true });
  });
}
