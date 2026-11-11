// @ts-check
// The website's backdrop: the game's own vista, standing in the page's night. Without script, or without WebGL2, the
// night drawn in CSS (scripts/landingHtml.mjs groundCss) is what stays; with them the vista fades in over it.
import { createVista } from './vista.js';

/** How dark the sky goes behind the page once the reader is a screen down: the windows' words come first there. */
export const SITE_VEIL_MAX = 0.55;

/** The veil's opacity `y` css pixels down a page whose screen is `h` tall: none on the first screen's top, full a screen down. */
export const siteVeil = (y, h) => SITE_VEIL_MAX * Math.min(1, Math.max(0, y / Math.max(1, h * 0.9)));

export function mountSiteVista(doc = globalThis.document) {
  const night = doc?.querySelector?.('.night');
  if (!night) return null;
  const vista = createVista({ doc, ground: 'none', onReady: () => night.classList.add('live') });
  night.prepend(vista.el);
  const veil = /** @type {HTMLElement|null} */ (night.querySelector('.veil'));
  const view = doc.defaultView;
  let queued = false;
  const paint = () => {
    queued = false;
    if (veil) veil.style.opacity = siteVeil(view?.scrollY ?? 0, view?.innerHeight ?? 800).toFixed(3);
  };
  const onScroll = () => {
    if (queued) return;
    queued = true;
    view?.requestAnimationFrame(paint);
  };
  view?.addEventListener('scroll', onScroll, { passive: true });
  paint();
  // the probes' handle, behind the shot gate every probe surface stands behind
  const query = new URLSearchParams(view?.location?.search ?? '');
  if (query.has('shot')) globalThis.__vista = vista;
  return vista;
}

mountSiteVista();
