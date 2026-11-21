// The classic load screen with three mounted slots (no save pictures: the Rust slots carry none either), the second
// one selected.
import { canvasShot } from './canvas.js';
import { LoadClassicWindow, LOAD_CLASSIC_IMG } from '/src/ui/loadClassicWindow.js';
import { loadImg } from '/src/ui/native/nativePanel.js';

export async function mount() {
  await canvasShot(async (deps) => {
    const bg = await loadImg(deps, LOAD_CLASSIC_IMG);
    const art = { bg, font: null };
    const slots = [{ name: 'Before the Mages Guild' }, null, { name: 'Wayrest' }, null, { name: 'Privateer\'s Hold' }, null];
    const w = new LoadClassicWindow(art, slots);
    w.selectedSaveGame = 2;
    const draw = w.draw.bind(w);
    w.draw = (renderer, canvas, font) => { art.font = font; draw(renderer, canvas); };
    return w;
  });
}
