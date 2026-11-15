// @ts-check
// What moves as a page rolls: the bar takes its ground once the page has left its top, and the layers of the home
// page's picture part, the far ones slower than the near. A reader who asked for less motion gets the bar alone.

/** How far a page rolls before its bar takes its ground, px. */
export const BAR_STUCK_AFTER = 12;

/**
 * How far the top of the page has rolled through a picture `tall` px high: 0 at the top, 1 once it has passed.
 * @param {number} rolled @param {number} tall
 */
export const rollShare = (rolled, tall) => (tall > 0 ? Math.min(1, Math.max(0, rolled / tall)) : 0);

/**
 * Keep a page's bar and its picture in step with its roll. Answers a stop.
 * @param {any} doc @param {any} win
 */
export function followRoll(doc, win) {
  const bar = doc.getElementById('bar');
  const art = doc.getElementById('hero-art');
  const still = Boolean(win.matchMedia?.('(prefers-reduced-motion: reduce)')?.matches);
  let asked = false;
  const draw = () => {
    asked = false;
    const rolled = win.scrollY ?? 0;
    bar?.toggleAttribute('data-stuck', rolled > BAR_STUCK_AFTER);
    if (art && !still) art.style.setProperty('--roll', rollShare(rolled, art.offsetHeight).toFixed(3));
  };
  const ask = () => {
    if (asked) return;
    asked = true;
    (win.requestAnimationFrame ?? ((/** @type {() => void} */ run) => run()))(draw);
  };
  draw();
  win.addEventListener('scroll', ask, { passive: true });
  return () => win.removeEventListener('scroll', ask);
}
