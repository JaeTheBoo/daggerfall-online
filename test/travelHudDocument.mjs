// @ts-check
// A document big enough for the Overworld's readout (src/ui/travel/travelViewHud.js): elements that keep their
// children and attributes, and one canvas context that records each call made of it with its arguments.

/** The letters' width the fake context measures text by. */
const LETTER_WIDTH = 7;

/** A fresh document, and `calls`: each canvas call as [name, ...arguments]. */
export function travelHudDocument() {
  const calls = /** @type {any[][]} */ ([]);
  const answers = /** @type {Record<string, any>} */ ({
    measureText: (/** @type {string} */ text) => ({ width: String(text).length * LETTER_WIDTH }),
    createLinearGradient: () => ({ addColorStop() {} }),
  });
  const context = new Proxy(/** @type {Record<string, any>} */ ({}), {
    get: (set, /** @type {string} */ key) => set[key] ?? answers[key] ?? ((/** @type {any[]} */ ...args) => void calls.push([key, ...args])),
    set: (set, /** @type {string} */ key, value) => {
      set[key] = value;
      return true;
    },
  });
  const doc = /** @type {any} */ ({
    defaultView: { devicePixelRatio: 1, innerWidth: 1280, innerHeight: 720, addEventListener() {}, removeEventListener() {} },
    fonts: null,
  });
  const element = (/** @type {string} */ tag) => ({
    tagName: tag.toUpperCase(),
    className: '',
    textContent: '',
    id: '',
    children: /** @type {any[]} */ ([]),
    style: { setProperty() {} },
    ownerDocument: doc,
    attrs: /** @type {Record<string, string>} */ ({}),
    setAttribute(/** @type {string} */ key, /** @type {string} */ value) { this.attrs[key] = value; },
    getAttribute(/** @type {string} */ key) { return this.attrs[key]; },
    append(/** @type {any[]} */ ...children) { this.children.push(...children); },
    remove() {},
    addEventListener() {},
    isConnected: true,
    width: 0,
    height: 0,
    getBoundingClientRect: () => ({ width: 0, height: 0 }),
    ...(tag === 'canvas' ? { getContext: () => context } : {}),
  });
  Object.assign(doc, {
    createElement: element,
    createElementNS: (/** @type {string} */ _space, /** @type {string} */ tag) => element(tag),
    getElementById: () => null,
    querySelectorAll: () => [],
    head: element('head'),
    body: element('body'),
  });
  return { doc, calls };
}
