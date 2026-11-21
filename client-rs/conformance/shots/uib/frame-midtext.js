// The mid-screen line, classic face, at its default height with no large HUD, over black (it draws no ground of its
// own, and the renderer clears to sky blue).
import { canvasShot } from './canvas.js';
import { MidScreenText } from '/src/ui/midScreenText.js';

export async function mount() {
  await canvasShot(async () => {
    const t = new MidScreenText();
    t.set('You feel a little more experienced.', 60);
    return {
      draw(renderer, canvas, font) {
        renderer.drawScreenQuad(null, { x: 0, y: 0, w: canvas.width, h: canvas.height }, undefined, [0, 0, 0, 1]);
        t.draw(renderer, canvas, font);
      },
    };
  });
}
