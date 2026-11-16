// A document just large enough for the panel's forms and composer, for tests that draw them in Node.

/** A document just large enough for the panel's form: elements, attributes, children, text, events, one selector. */
export class FakeEl {
  constructor(tag) {
    this.tagName = tag.toUpperCase();
    this.attrs = {};
    this.children = [];
    this.listeners = {};
    this.value = '';
    this.checked = false;
    this.disabled = false;
    this.textOwn = '';
    this.style = {};
    const classes = new Set();
    this.classList = { toggle: (name, on) => (on ? classes.add(name) : classes.delete(name)), contains: (name) => classes.has(name) };
  }
  setAttribute(name, value) {
    this.attrs[name] = String(value);
  }
  append(...nodes) {
    for (const node of nodes) {
      if (node instanceof FakeEl) this.children.push(node);
      else this.children.push(Object.assign(new FakeEl('#text'), { textOwn: String(node) }));
      // A select takes the value of its first option, as a browser's does.
      if (this.tagName === 'SELECT' && this.value === '' && node instanceof FakeEl && node.tagName === 'OPTION') {
        this.value = node.attrs.value;
      }
    }
  }
  replaceChildren(...nodes) {
    this.children = [];
    this.append(...nodes);
  }
  addEventListener(type, fn) {
    (this.listeners[type] ??= []).push(fn);
  }
  click() {
    for (const fn of this.listeners.click ?? []) fn();
  }
  dispatchEvent(event) {
    for (const fn of this.listeners[event.type] ?? []) fn(event);
  }
  focus() {
    this.dispatchEvent({ type: 'focus' });
  }
  /** Type into a box as a person would: its value, then its input event. */
  type(text) {
    this.value = text;
    this.dispatchEvent({ type: 'input' });
  }
  get textContent() {
    return this.textOwn + this.children.map((c) => c.textContent).join('');
  }
  set textContent(text) {
    this.children = [];
    this.textOwn = String(text);
  }
  /** Every descendant, depth first. */
  *walk() {
    for (const c of this.children) {
      yield c;
      yield* c.walk();
    }
  }
  querySelector(sel) {
    return [...this.walk()].find((n) => n.tagName === sel.toUpperCase()) ?? null;
  }
  querySelectorAll(sel) {
    const cls = /^\.([\w-]+)$/.exec(sel)?.[1];
    return [...this.walk()].filter((n) => cls && String(n.attrs.class ?? '').split(/\s+/).includes(cls));
  }
  find(fn) {
    return [...this.walk()].find(fn);
  }
  findAll(fn) {
    return [...this.walk()].filter(fn);
  }
}

export function withDocument(fn) {
  const before = [globalThis.document, globalThis.window];
  globalThis.document = { createElement: (tag) => new FakeEl(tag) };
  globalThis.window = { Event: class { constructor(type) { this.type = type; } } };
  try {
    return fn();
  } finally {
    [globalThis.document, globalThis.window] = before;
  }
}
