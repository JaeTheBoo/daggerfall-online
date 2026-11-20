// Shared by the cards-* mounts (not a shot of its own): the game's WebGL2 renderer on a 960x600 canvas, FONT0003,
// ART_PAL.COL and the classic skin, then a frame loop that draws one window until the shot is taken. `make` gets the
// art deps ({ renderer, fetchBytes, palette }) so a window can preload its IMG or CIF art.
import { getBytes } from '/src/scenes/dataSource.js';

export async function cardsCanvas(make) {
  if (!/[?&]skin=/.test(location.search)) history.replaceState(null, '', `${location.pathname}${location.search}&skin=classic`);
  const [{ Renderer }, { makeFont }, { FntFile }, { UP_Y }, { DFPalette }] = await Promise.all([
    import('/src/render/renderer.js'), import('/src/ui/text.js'), import('/src/formats/fntFile.js'),
    import('/src/world/mat4.js'), import('/src/formats/dfPalette.js'),
  ]);
  const canvas = document.createElement('canvas');
  canvas.style.cssText = 'position:fixed;left:0;top:0;width:960px;height:600px';
  canvas.width = 960;
  canvas.height = 600;
  document.body.appendChild(canvas);
  canvas.getContext('webgl2', { antialias: false, preserveDrawingBuffer: true });
  const renderer = new Renderer(canvas);
  const font = makeFont(renderer, new FntFile().load(await getBytes('FONT0003.FNT')), 'FONT0003');
  const palette = new DFPalette();
  palette.load(await getBytes('ART_PAL.COL'), 'ART_PAL.COL');
  const win = await make({ renderer, fetchBytes: getBytes, palette });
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
