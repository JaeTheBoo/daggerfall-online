// @ts-check
// THE VISTA: the living backdrop of the front door's sections, the character wizard, the Ascension, the loading
// screen and the website. A night over a bay of Tamriel - the two moons and their roads on the water, a castle with
// its lamps, a lighthouse turning, a ship crossing, fog, fireflies - drawn by one shader (vistaShader.js).
//
// It draws in a worker where the browser can hand it an OffscreenCanvas, so a load that holds the page's thread
// cannot stall it; on the page's thread where it cannot; and as the pixel ground (ui/pixelGround.js) where there is
// no WebGL2 at all. Its element keeps `.px-ground`, so every theme's rule for the backdrop still reaches it.
import { createVistaRenderer } from './vistaGl.js';
import { createVistaLoop } from './vistaLoop.js';
import { vistaGrid } from './vistaLayout.js';
import { drawPixelGround } from '../pixelGround.js';
import { VISTA_DEV } from './vistaDev.js';

export const VISTA_STYLE_ID = 'vista-style';
/** The vista's own rules: standalone, so the website, which has no skin sheet, wears it the same. */
export const VISTA_CSS = `.px-vista { position: absolute; inset: 0; overflow: hidden; pointer-events: none; }
.px-ground.px-vista { left: 0; top: 0; width: 100%; height: 100%; animation: none; }
.px-vista > canvas { position: absolute; bottom: 0; display: block; image-rendering: pixelated; opacity: 0;
  transition: opacity 700ms ease-out; }
.px-vista > canvas.on { opacity: 1; }
.px-vista > canvas.px-vista-still { left: -25%; top: -25%; bottom: auto; width: 150%; height: 150%; opacity: 1;
  transition: none; animation: px-drift 160s linear infinite alternate; }
@media (prefers-reduced-motion: reduce) { .px-vista > canvas { transition: none; } .px-vista > canvas.px-vista-still { animation: none; } }`;

/** What draws, by the page's `?vista=`: 'worker', 'main', 'ground' or 'off' to force one; otherwise the best there is. */
export const VISTA_MODES = Object.freeze(['worker', 'main', 'ground', 'off']);
/** The dev server's own doors (`?vistaat`, the probes' handle) - never a shipped page's, as the intro's `?introat`. */
export { VISTA_DEV };

const prefersStill = () =>
  typeof globalThis.matchMedia === 'function' && !!globalThis.matchMedia('(prefers-reduced-motion: reduce)').matches;

/** What the page's URL asks of the vista: a forced `mode`, and on the dev server alone a frozen instant `at` (ms). */
export function vistaAsk(search, dev = VISTA_DEV) {
  try {
    const q = new URLSearchParams(search ?? globalThis.location?.search ?? '');
    const mode = q.get('vista');
    const at = dev && q.has('vistaat') ? Number(q.get('vistaat')) * 1000 : null;
    return { mode: VISTA_MODES.includes(mode ?? '') ? mode : null, at: Number.isFinite(at) ? at : null };
  } catch {
    return { mode: null, at: null };
  }
}

export function injectVistaStyle(doc = globalThis.document) {
  if (!doc?.head || doc.getElementById?.(VISTA_STYLE_ID)) return;
  const s = doc.createElement('style');
  s.id = VISTA_STYLE_ID;
  s.textContent = VISTA_CSS;
  doc.head.append(s);
}

/** Whether this page can hand a canvas to a worker. */
const canTransfer = () =>
  typeof globalThis.Worker === 'function' &&
  typeof globalThis.OffscreenCanvas === 'function' &&
  typeof globalThis.HTMLCanvasElement?.prototype?.transferControlToOffscreen === 'function';

/**
 * A vista for its caller to place: it sizes itself to where it stands, follows a mouse's aim, rests while paused,
 * hidden or styled away, and lets its worker, context and listeners go in `dispose`. `ground` stands in without WebGL2
 * (moving, still or none); `groundFor` is the caller's own kept still; `pageThread: false` never draws on the page's
 * thread, the ground standing in where no worker can; `onReady` is told at the first frame.
 * @param {{ doc?: Document, still?: boolean, ground?: 'moving'|'still'|'none', groundFor?: ((w: number, h: number) => HTMLCanvasElement)|null,
 *   pageThread?: boolean, search?: string, dev?: boolean, onReady?: () => void }} [opts]
 */
export function createVista(opts = {}) {
  const doc = opts.doc ?? globalThis.document;
  const still = opts.still ?? prefersStill();
  const want = vistaAsk(opts.search, opts.dev ?? VISTA_DEV);
  const pageThread = opts.pageThread ?? true;
  injectVistaStyle(doc);
  const el = doc.createElement('div');
  el.className = 'px-ground px-vista';
  el.setAttribute?.('aria-hidden', 'true');
  let canvas = null;
  let mode = 'none';
  let worker = null;
  let loop = null;
  let groundTimer = null;
  let grid = null;
  let paused = false;
  let disposed = false;
  let watch = null;
  let aimed = null;
  let aimPending = false;
  let told = false;
  let groundAt = ''; // the size the ground was last drawn for
  const counted = []; // the probes' asks for the frame count, answered by the worker
  const answerCounts = (n) => counted.splice(0).forEach((f) => f(n));
  const shown = (c) => {
    c.classList.add('on');
    if (told || disposed) return;
    told = true;
    opts.onReady?.();
  };

  /** @returns {[number, number]} the box it stands in, in css pixels - the window's until it is placed */
  const view = () => [
    el.clientWidth || globalThis.innerWidth || 1280,
    el.clientHeight || globalThis.innerHeight || 720,
  ];
  const place = (c, g) => {
    c.style.width = `${g.cssW}px`;
    c.style.height = `${g.cssH}px`;
    c.style.left = `${Math.floor((view()[0] - g.cssW) / 2)}px`;
  };
  const fresh = () => {
    canvas?.remove();
    canvas = doc.createElement('canvas');
    el.append(canvas);
    return canvas;
  };
  // a theme that puts the backdrop away (opacity 0, display none) leaves nothing to draw for
  const styledAway = () => {
    const cs = el.isConnected ? globalThis.getComputedStyle?.(el) : null;
    return !!cs && (cs.opacity === '0' || cs.display === 'none' || cs.visibility === 'hidden');
  };
  const awake = () => !paused && !disposed && doc.visibilityState !== 'hidden' && !styledAway();

  function drawGround() {
    stopGround();
    mode = 'ground';
    const [w, h] = view();
    groundAt = `${w}x${h}`;
    let c;
    if (opts.groundFor) {
      canvas?.remove();
      c = canvas = opts.groundFor(w, h);
      el.append(c);
    } else {
      c = fresh();
      drawPixelGround(c, w, h, 0, { keep: (opts.ground ?? 'moving') === 'moving' && !still });
    }
    c.classList.add('px-vista-still');
    if ((opts.ground ?? 'moving') === 'moving' && !still && !opts.groundFor) {
      const t0 = Date.now();
      groundTimer = setInterval(() => {
        if (awake()) drawPixelGround(c, ...view(), (Date.now() - t0) / 1000);
      }, 125);
    }
  }
  function stopGround() {
    if (groundTimer) clearInterval(groundTimer);
    groundTimer = null;
  }
  function fallBack() {
    answerCounts(0);
    worker?.terminate();
    worker = null;
    loop?.dispose();
    loop = null;
    if (disposed) return;
    if (mode === 'worker' && want.mode !== 'worker' && pageThread && startMain()) return;
    if ((opts.ground ?? 'moving') === 'none' || want.mode === 'off') {
      canvas?.remove();
      canvas = null;
      mode = 'none';
      return;
    }
    drawGround();
  }
  function startWorker() {
    const c = fresh();
    grid = vistaGrid(...view(), globalThis.devicePixelRatio);
    c.width = grid.w;
    c.height = grid.h;
    place(c, grid);
    try {
      worker = new Worker(new URL('./vistaWorker.js', import.meta.url), { type: 'module' });
      const off = c.transferControlToOffscreen();
      worker.onmessage = (e) => {
        if (e.data?.t === 'ready') shown(c);
        else if (e.data?.t === 'fail') fallBack();
        else if (e.data?.t === 'count') counted.splice(0).forEach((f) => f(e.data.frames));
      };
      worker.onerror = () => fallBack();
      worker.postMessage({ t: 'init', canvas: off, w: grid.w, h: grid.h, still, at: want.at }, [off]);
    } catch {
      worker?.terminate();
      worker = null;
      return false;
    }
    mode = 'worker';
    if (!awake()) worker.postMessage({ t: 'run', on: false });
    return true;
  }
  function startMain() {
    const c = fresh();
    let r = null;
    try {
      r = createVistaRenderer(c);
    } catch {
      r = null;
    }
    if (!r) return false;
    grid = vistaGrid(...view(), globalThis.devicePixelRatio);
    place(c, grid);
    mode = 'main';
    loop = createVistaLoop(r, {
      still,
      at: want.at,
      raf: globalThis.requestAnimationFrame?.bind(globalThis),
      onReady: () => shown(c),
      onFail: () => fallBack(),
    });
    loop.size(grid.w, grid.h);
    if (!awake()) loop.run(false);
    return true;
  }

  function resize() {
    if (disposed || mode === 'none') return;
    if (mode === 'ground') {
      const [w, h] = view();
      if (groundTimer || `${w}x${h}` === groundAt) return; // the moving ground reads the size every tick
      groundAt = `${w}x${h}`;
      if (opts.groundFor) drawGround();
      else drawPixelGround(canvas, w, h, 0, { keep: false });
      return;
    }
    const [w, h] = view();
    if (!el.isConnected || !w || !h) return;
    setRun(); // placed or restyled: a theme may have put it away, or brought it back
    const g = vistaGrid(w, h, globalThis.devicePixelRatio);
    place(canvas, g);
    if (grid && g.w === grid.w && g.h === grid.h) return;
    grid = g;
    if (worker) worker.postMessage({ t: 'size', w: g.w, h: g.h });
    else loop?.size(g.w, g.h);
  }
  let running = null; // the last word sent, so a resize storm sends none twice
  function setRun() {
    const on = awake();
    if (on === running) return;
    running = on;
    if (worker) worker.postMessage({ t: 'run', on });
    else loop?.run(on);
  }
  const nextFrame = (f) => (globalThis.requestAnimationFrame ?? ((g) => setTimeout(g, 16)))(f);
  const onVisibility = () => setRun();
  const onMove = (e) => {
    if (e.pointerType === 'touch' || still) return;
    aimed = [(e.clientX / (globalThis.innerWidth || 1)) * 2 - 1, (e.clientY / (globalThis.innerHeight || 1)) * 2 - 1];
    if (aimPending) return;
    aimPending = true;
    nextFrame(() => {
      aimPending = false;
      if (!aimed || disposed) return;
      if (worker) worker.postMessage({ t: 'par', x: aimed[0], y: aimed[1] });
      else loop?.aim(aimed[0], aimed[1]);
    });
  };

  if (want.mode === 'off') mode = 'none';
  else if (want.mode === 'ground') drawGround();
  else if ((want.mode === 'worker' || !want.mode) && canTransfer() && startWorker()) {
    /* drawing in its worker */
  } else if (want.mode !== 'worker' && pageThread && startMain()) {
    /* drawing on the page's thread */
  } else fallBack();
  // every caller places it in the task that made it: one frame on, its styles can be read (a theme may hide it)
  nextFrame(() => !disposed && setRun());

  doc.addEventListener?.('visibilitychange', onVisibility);
  globalThis.addEventListener?.('pointermove', onMove, { passive: true });
  if (typeof globalThis.ResizeObserver === 'function') {
    watch = new globalThis.ResizeObserver(() => resize());
    watch.observe(el);
  } else globalThis.addEventListener?.('resize', resize);

  return {
    el,
    /** 'worker', 'main', 'ground' or 'none' - what is drawing it now. */
    get mode() {
      return mode;
    },
    /** Paused, it asks for no frame; a caller pauses it while it is out of the page or covered whole. */
    pause(on = true) {
      paused = !!on;
      setRun();
      if (!paused) {
        resize();
        // placed in the same task it is woken in: its styles are read once it stands in the page
        nextFrame(() => !disposed && !paused && setRun());
      }
    },
    resize,
    /** How many frames of the scene it has drawn - the probes' proof that it moves while the page's thread is held. */
    frames() {
      if (worker) {
        const answer = new Promise((f) => counted.push(f));
        worker.postMessage({ t: 'count' });
        return answer;
      }
      return Promise.resolve(loop?.frames ?? 0);
    },
    dispose() {
      if (disposed) return;
      disposed = true;
      doc.removeEventListener?.('visibilitychange', onVisibility);
      globalThis.removeEventListener?.('pointermove', onMove);
      if (watch) watch.disconnect();
      else globalThis.removeEventListener?.('resize', resize);
      watch = null;
      stopGround();
      answerCounts(0);
      worker?.terminate();
      worker = null;
      loop?.dispose();
      loop = null;
      el.remove();
      mode = 'none';
    },
  };
}
