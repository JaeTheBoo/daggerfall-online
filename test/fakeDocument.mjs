// @ts-check
// A document just big enough for the windows that build their own elements (the held map's sheet, card and panel):
// every element keeps its children, style, data and attributes, and answers the calls those windows make.

/**
 * A fake element: children appended in order, `remove()` marks it, the rest answers and does nothing.
 * @param {string} [tag] the tag it was made with
 */
function fakeElement(tag = 'div') {
  const element = {
    tagName: tag.toUpperCase(),
    children: /** @type {any[]} */ ([]),
    style: {},
    dataset: {},
    classList: { toggle() {}, add() {}, remove() {} },
    append(/** @type {any[]} */ ...kids) { element.children.push(...kids); },
    removed: false,
    remove() { element.removed = true; },
    addEventListener() {},
    removeEventListener() {},
    setPointerCapture() {},
    querySelectorAll: () => [],
    className: '',
    textContent: '',
    id: '',
    attrs: /** @type {Record<string, string>} */ ({}),
    setAttribute(/** @type {string} */ key, /** @type {string} */ value) { element.attrs[key] = value; },
    set innerHTML(/** @type {string} */ html) { element.children = []; },
    get innerHTML() { return ''; },
  };
  return element;
}

/** A fake document whose every new element is a `fakeElement`, with a head and a body of its own. */
export function fakeDocument() {
  return {
    createElement: (/** @type {string} */ tag) => fakeElement(tag),
    getElementById: () => null,
    head: fakeElement(),
    body: fakeElement(),
    addEventListener() {},
    removeEventListener() {},
  };
}

/**
 * Runs `testBody` with a fake document as the global `document`, and takes it away after, whatever happens.
 * @template T @param {(document: ReturnType<typeof fakeDocument>) => T} testBody @returns {T}
 */
export function withDocument(testBody) {
  const document = fakeDocument();
  /** @type {any} */ (globalThis).document = document;
  try {
    return testBody(document);
  } finally {
    delete (/** @type {any} */ (globalThis).document);
  }
}
