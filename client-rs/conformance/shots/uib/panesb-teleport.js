// The teleport popup over TELE00I0.IMG with a pinned destination; ?layer=bare draws the no-art fallback panel.
import { canvasShot } from './canvas.js';
import { TeleportPopUpWindow, preloadTeleportPopUpArt, _setTeleportPopUpArtForTests } from '/src/ui/teleportPopUp.js';

export async function mount(params) {
  await canvasShot(async (deps) => {
    if (params.layer === 'bare') _setTeleportPopUpArtForTests(null);
    else await preloadTeleportPopUpArt(deps);
    return new TeleportPopUpWindow({ pixel: null, name: 'Daggerfall' });
  });
}
