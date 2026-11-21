// The tavern's four-button panel (TVRN00I0) over the black menu backdrop, no box up.
import { canvasShot } from './canvas.js';
import { TavernWindow, preloadTavernArt } from '/src/ui/tavernWindow.js';

export async function mount() {
  await canvasShot(async (deps) => {
    await preloadTavernArt(deps);
    return new TavernWindow({ entity: { items: [] }, onClose() {} });
  });
}
