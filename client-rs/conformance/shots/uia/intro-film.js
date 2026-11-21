// The intro film's landscape alone at a fixed score time (?t=, default 6): the city and continent built, every pass
// drawn once, no overlay. 960x600 CSS pixels; the film renders its own canvas at 1.25x and the page scales it down.
import { createIntroLandscape } from '/src/ui/intro/introLandscape.js';

export async function mount(params) {
  const t = Number(params.t ?? 6);
  document.body.style.background = '#000';
  const canvas = document.createElement('canvas');
  canvas.style.cssText = 'position:fixed;left:0;top:0;width:960px;height:600px';
  document.body.append(canvas);
  const land = createIntroLandscape(canvas);
  if (!land) throw new Error('no landscape');
  const [ok, map] = await Promise.all([land.ready, land.mapReady]);
  if (!ok || !map) throw new Error(`landscape not ready: city ${ok} map ${map}`);
  land.render(t, 960, 600, false);
  land.render(t, 960, 600, false);
}
