// @ts-check
// A document just large enough for the hit numbers (src/ui/hitNumbers.js): their layer, its nodes and their words.

/** A minimal document: the hit numbers' layer and its nodes. `words()` answers each node still shown, its class and its text. */
export function hitNumberDocument() {
  /** @type {any[]} */
  const nodes = [];
  const fakeElement = (/** @type {string} */ tag) => {
    /** @type {any} */
    const element = {
      tag,
      children: [],
      style: { setProperty() {} },
      dataset: {},
      className: '',
      textContent: '',
      isConnected: true,
      append(/** @type {any[]} */ ...children) {
        this.children.push(...children);
        for (const child of children) child.parent = this;
      },
      addEventListener() {},
      remove() {
        this.isConnected = false;
        this.parent?.children.splice(this.parent.children.indexOf(this), 1);
      },
      setAttribute() {},
    };
    nodes.push(element);
    return element;
  };
  const body = fakeElement('body');
  /** @type {any} */ (globalThis).document = { createElement: fakeElement, getElementById: () => null, body };
  const layer = () => body.children.find((/** @type {any} */ child) => child.id === 'enhanced-hitnums');
  return {
    words: () =>
      (layer()?.children ?? []).filter((/** @type {any} */ node) => node.isConnected).map((/** @type {any} */ node) => [node.className, node.textContent]),
  };
}
