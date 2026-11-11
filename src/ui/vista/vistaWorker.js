// @ts-check
// The vista's own thread. The page hands it an OffscreenCanvas and it draws there on its own clock, so a load holding
// the page's thread for seconds - the very thing the loading screen covers - never stalls the sky.
//
// In: {t: 'init', canvas, w, h, still, at}, {t: 'size', w, h}, {t: 'par', x, y}, {t: 'run', on}, {t: 'count'}.
// Out: {t: 'ready'} after the first frame lands, {t: 'fail', why} when this thread can draw nothing, {t: 'count', frames}.
import { createVistaRenderer } from './vistaGl.js';
import { createVistaLoop } from './vistaLoop.js';

let loop = null;

globalThis.onmessage = (event) => {
  const m = event.data ?? {};
  if (m.t === 'init') {
    let r = null;
    try {
      r = createVistaRenderer(m.canvas);
    } catch {
      r = null;
    }
    if (!r) {
      globalThis.postMessage({ t: 'fail', why: 'webgl2-unavailable' });
      return;
    }
    loop = createVistaLoop(r, {
      still: !!m.still,
      at: m.at ?? null,
      raf: globalThis.requestAnimationFrame?.bind(globalThis),
      onReady: () => globalThis.postMessage({ t: 'ready' }),
      onFail: (why) => {
        globalThis.postMessage({ t: 'fail', why });
        loop?.dispose();
        loop = null;
      },
    });
    loop.size(m.w, m.h);
    return;
  }
  if (!loop) return;
  if (m.t === 'size') loop.size(m.w, m.h);
  else if (m.t === 'par') loop.aim(m.x, m.y);
  else if (m.t === 'run') loop.run(!!m.on);
  else if (m.t === 'count') globalThis.postMessage({ t: 'count', frames: loop.frames });
};
