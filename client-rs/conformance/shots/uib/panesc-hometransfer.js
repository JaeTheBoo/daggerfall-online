// The house transfer's questions at the owner's door, walked to the furnishings question: the name Aldric, the price
// 500, then "Leave the furnishings with the house?" in the game's own ChoiceWindow.
import { canvasShot } from './canvas.js';
import { openHomeTransfer } from '/src/ui/homeTransferWindow.js';

export async function mount() {
  await canvasShot(async () => {
    let shown = null;
    const host = { onlineHomes: { transfer: async () => ({ ok: true }) } };
    openHomeTransfer(7, 42, host, () => {}, (c) => c, null, (w) => { shown = w; });
    shown.onSubmit('Aldric');
    shown.onSubmit('500');
    // the game hands the window its UI scale; the harness passes none, so the shot names the Rust example's 3
    return { draw: (renderer, canvas, font) => shown.draw(renderer, canvas, font, 3) };
  });
}
