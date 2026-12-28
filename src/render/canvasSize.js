// @ts-check
// The game's canvas, with its size on the page kept between changes. A browser answers `clientWidth` by laying the page
// out first when anything on it was written since, and a frame asks many times, between its own writes to the names and
// the bars. The size moves only with the window, so it is read once and kept until the page says it moved.

/** The two sizes every host reads off the canvas. */
const KEPT_SIZES = Object.freeze(['clientWidth', 'clientHeight']);

/** The browser's own reader of a property, from the element's prototypes.
 *  @param {any} element
 *  @param {string} name
 *  @returns {(() => number) | null} */
function nativeReader(element, name) {
  for (let owner = Object.getPrototypeOf(element); owner; owner = Object.getPrototypeOf(owner)) {
    const reader = Object.getOwnPropertyDescriptor(owner, name)?.get;
    if (reader) return () => reader.call(element);
  }
  return null;
}

/**
 * Keep the canvas's `clientWidth` and `clientHeight` until the page tells of a new size. The window's `resize` comes
 * before that frame's own work, so the frame draws at the new size; the observer hears every other change. A page with
 * no observer keeps the browser's own reading.
 * @param {any} canvas the game's canvas
 * @param {any} [view] the window it stands in
 * @returns {boolean} whether the size is kept
 */
export function keepCanvasSize(canvas, view = globalThis) {
  if (!canvas || typeof view?.ResizeObserver !== 'function' || typeof view.addEventListener !== 'function') return false;
  const readers = KEPT_SIZES.map((name) => nativeReader(canvas, name));
  if (readers.includes(null)) return false;
  /** @type {Map<string, number>} */
  const keptSizes = new Map();
  KEPT_SIZES.forEach((name, index) => {
    const readNow = /** @type {() => number} */ (readers[index]);
    Object.defineProperty(canvas, name, {
      configurable: true,
      get() {
        let size = keptSizes.get(name);
        if (size === undefined) keptSizes.set(name, (size = readNow()));
        return size;
      },
    });
  });
  const forgetSizes = () => keptSizes.clear();
  view.addEventListener('resize', forgetSizes, { capture: true }); // before any listener that reads the size
  new view.ResizeObserver(forgetSizes).observe(canvas);
  return true;
}
