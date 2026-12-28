// @ts-check
// The small moving glyphs, stepped together on one clock. Left to itself the browser animates each such picture on every
// frame it draws, with a style pass of its own for each: a crowd wearing one cost more than all their names together.
// At a name's size a step this short cannot be told from a smooth turn.

/** How often the small glyphs move, a second: the pace the burning name plates burn at. */
export const GLYPH_STEPS_PER_SECOND = 15;
const MS_PER_SECOND = 1000;

/**
 * A clock that moves every glyph handed to it, and stops while it has none.
 * @param {{ now?: () => number, startTimer?: (step: () => void, everyMs: number) => any, stopTimer?: (timer: any) => void }} [clock]
 */
export function createGlyphClock({
  now = () => performance.now(),
  startTimer = (step, everyMs) => setInterval(step, everyMs),
  stopTimer = (timer) => clearInterval(timer),
} = {}) {
  /** Held weakly: a name that left the screen takes its glyph with it, and one that comes back moves on.
   *  @type {Set<WeakRef<any>>} */
  const glyphs = new Set();
  /** @type {any} */
  let timer = null;

  function stepGlyphs() {
    const seconds = now() / MS_PER_SECOND;
    for (const reference of glyphs) {
      const svg = reference.deref();
      if (!svg) glyphs.delete(reference);
      else if (svg.isConnected) svg.setCurrentTime(seconds);
    }
    if (glyphs.size === 0) {
      stopTimer(timer);
      timer = null;
    }
  }

  return {
    /** Take a glyph's motion over from the browser. A page that cannot pause a picture leaves it running.
     *  @param {any} svg the glyph's own `<svg>`
     *  @returns {boolean} whether the clock moves it now */
    keep(svg) {
      if (typeof svg?.pauseAnimations !== 'function' || typeof svg.setCurrentTime !== 'function') return false;
      svg.pauseAnimations();
      svg.setCurrentTime(now() / MS_PER_SECOND);
      glyphs.add(new WeakRef(svg));
      timer ??= startTimer(stepGlyphs, MS_PER_SECOND / GLYPH_STEPS_PER_SECOND);
      return true;
    },
    /** How many glyphs the clock still holds. */
    get size() {
      return glyphs.size;
    },
  };
}

/** The page's own clock, one for every face that draws a small glyph. */
const pageGlyphClock = createGlyphClock();

/** Step a small moving glyph on the page's clock.
 *  @param {any} svg the glyph's own `<svg>`
 *  @returns {boolean} whether the clock moves it now */
export const stepGlyph = (svg) => pageGlyphClock.keep(svg);
