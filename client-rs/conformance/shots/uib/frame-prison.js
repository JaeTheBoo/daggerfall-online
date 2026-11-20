// The prison screen, classic face: PRIS00I0 and "12 days until freedom." under it.
import { canvasShot } from './canvas.js';
import { PrisonScreenWindow, preloadPrisonScreenArt } from '/src/ui/prisonScreen.js';

export async function mount() {
  await canvasShot(async (deps) => {
    await preloadPrisonScreenArt(deps);
    return new PrisonScreenWindow({ daysInPrison: 12 });
  });
}
