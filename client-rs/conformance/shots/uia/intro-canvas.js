// Shared by the intro-* mounts: the game's own WebGL2 renderer on a 960x600 canvas, FONT0003, and a frame loop that
// draws one classic-canvas window (its `draw(renderer, canvas, font)`) until the shot is taken.
import { getBytes } from '/src/scenes/dataSource.js';

export async function canvasWindow(make) {
  const [{ Renderer }, { makeFont }, { FntFile }, { UP_Y }] = await Promise.all([
    import('/src/render/renderer.js'), import('/src/ui/text.js'), import('/src/formats/fntFile.js'), import('/src/world/mat4.js'),
  ]);
  const canvas = document.createElement('canvas');
  canvas.style.cssText = 'position:fixed;left:0;top:0;width:960px;height:600px';
  canvas.width = 960;
  canvas.height = 600;
  document.body.appendChild(canvas);
  canvas.getContext('webgl2', { antialias: false, preserveDrawingBuffer: true });
  const renderer = new Renderer(canvas);
  const font = makeFont(renderer, new FntFile().load(await getBytes('FONT0003.FNT')), 'FONT0003');
  const win = await make(renderer);
  const ID = new Float32Array([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1]);
  let frames = 0;
  await new Promise((done) => {
    const frame = () => {
      renderer.beginFrame(ID, ID, UP_Y);
      win.draw(renderer, canvas, font);
      if (++frames === 10) done();
      requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
  });
  return win;
}
