// The wait page on SPOP.RCI: "Time passes..." with no dots yet (no time has run).
import { cardsCanvas } from './cards-canvas.js';
import { preloadMessageBoxArt } from '/src/ui/messageBox.js';
import { WaitWindow } from '/src/ui/waitWindow.js';

export async function mount() {
  await cardsCanvas(async (deps) => {
    await preloadMessageBoxArt(deps);
    return new WaitWindow({ seconds: 4 });
  });
}
