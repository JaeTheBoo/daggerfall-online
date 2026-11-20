// The witches coven's popup (DAED00I0) over the cleared backdrop, no box up.
import { canvasShot } from './canvas.js';
import { CovenWindow, preloadCovenArt } from '/src/ui/covenWindow.js';

export async function mount() {
  await canvasShot(async (deps) => {
    await preloadCovenArt(deps);
    return new CovenWindow({ rows: () => [], onClose() {} });
  });
}
