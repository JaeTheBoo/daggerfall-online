// @ts-check
// The chat panel headless: a document whose elements keep their children, listeners and focus, and a window that keeps
// its keydown listeners so a test can press a key on any element. Shared by the chat panel's tests.

/**
 * A fake element: children in order, listeners by type, `fire` runs them with an event aimed at it.
 * @param {string} tag @param {{ activeElement: any }} doc
 */
function fakeNode(tag, doc) {
  /** @type {any} */
  const node = {
    tagName: tag.toUpperCase(), children: [], parent: null, className: '', textContent: '', id: '', value: '', title: '', placeholder: '',
    style: {}, dataset: {}, attrs: {}, listeners: new Map(), scrollTop: 0, scrollHeight: 100, clientHeight: 100, checked: false, disabled: false,
    append(/** @type {any[]} */ ...kids) { for (const kid of kids) { kid.parent = node; node.children.push(kid); } },
    replaceChildren(/** @type {any[]} */ ...kids) { node.children = []; node.append(...kids); },
    setAttribute(/** @type {string} */ key, /** @type {string} */ value) { node.attrs[key] = value; },
    addEventListener(/** @type {string} */ type, /** @type {Function} */ listener) {
      if (!node.listeners.has(type)) node.listeners.set(type, []);
      node.listeners.get(type).push(listener);
    },
    removeEventListener() {},
    fire(/** @type {string} */ type, extra = {}) {
      const event = { type, target: node, defaultPrevented: false, preventDefault() { event.defaultPrevented = true; }, stopPropagation() {}, stopImmediatePropagation() {}, ...extra };
      for (const listener of node.listeners.get(type) ?? []) listener(event);
      return event;
    },
    focus() { doc.activeElement = node; },
    blur() {},
    remove() { if (node.parent) { node.parent.children.splice(node.parent.children.indexOf(node), 1); node.parent = null; } },
  };
  return node;
}

/** A document of fake elements, with a head, a body and the element in focus. */
export function fakeDocument() {
  /** @type {any} */
  const doc = { activeElement: null };
  doc.createElement = (/** @type {string} */ tag) => fakeNode(tag, doc);
  doc.head = fakeNode('head', doc);
  doc.body = fakeNode('body', doc);
  const byId = (/** @type {any} */ node, /** @type {string} */ id) => {
    if (node.id === id) return node;
    for (const kid of node.children) {
      const found = byId(kid, id);
      if (found) return found;
    }
    return null;
  };
  doc.getElementById = (/** @type {string} */ id) => byId(doc.head, id) ?? byId(doc.body, id);
  return doc;
}

/** A window that keeps its keydown listeners; `key(target, code, extra)` presses a key on `target` and answers the event. */
export function fakeWindow() {
  /** @type {Function[]} */
  const keyListeners = [];
  return {
    addEventListener(/** @type {string} */ type, /** @type {Function} */ listener) { if (type === 'keydown') keyListeners.push(listener); },
    removeEventListener() {},
    key(/** @type {any} */ target, /** @type {string} */ code, extra = {}) {
      const event = { type: 'keydown', target, code, isTrusted: true, prevented: false, stopped: false,
        preventDefault() { event.prevented = true; }, stopPropagation() { event.stopped = true; }, stopImmediatePropagation() { event.stopped = true; }, ...extra };
      for (const listener of keyListeners) listener(event);
      return event;
    },
  };
}

/** Every element under `node` (itself too) wearing the class `className`, in document order. */
export const findAll = (/** @type {any} */ node, /** @type {string} */ className, /** @type {any[]} */ out = []) => {
  if (String(node.className).split(/\s+/).includes(className)) out.push(node);
  for (const kid of node.children) findAll(kid, className, out);
  return out;
};
/** The first element under `node` wearing the class `className`. */
export const findOne = (/** @type {any} */ node, /** @type {string} */ className) => findAll(node, className)[0];
