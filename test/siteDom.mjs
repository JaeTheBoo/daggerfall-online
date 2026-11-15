// A small DOM for the website's tests: a built page parsed into elements that hold what the site's modules read and
// write (ids, classes, attributes, text, children, listeners). Not a browser: layout and CSS are seen in a real one.
const VOID = new Set(['meta', 'link', 'input', 'br', 'img', 'hr', 'rect', 'polygon']);

class TextNode {
  constructor(text) { this.data = String(text); this.parentNode = null; }
  get textContent() { return this.data; }
}

export class SiteEl {
  constructor(tag, doc) {
    this.tagName = tag.toUpperCase();
    this.ownerDocument = doc;
    this.attrs = new Map();
    this.childNodes = [];
    this.parentNode = null;
    this.listeners = {};
    this.value = '';
    this.checked = false;
    this.style = { props: {}, setProperty(name, value) { this.props[name] = value; } };
    const self = this;
    this.classList = {
      add: (...names) => { self.className = [...new Set([...self.classes(), ...names])].join(' '); },
      remove: (...names) => { self.className = self.classes().filter((name) => !names.includes(name)).join(' '); },
      contains: (name) => self.classes().includes(name),
      toggle: (name, force) => {
        const on = force ?? !self.classes().includes(name);
        if (on) self.classList.add(name); else self.classList.remove(name);
        return on;
      },
    };
  }
  classes() { return String(this.attrs.get('class') ?? '').split(/\s+/).filter(Boolean); }
  get className() { return this.attrs.get('class') ?? ''; }
  set className(value) { this.attrs.set('class', String(value)); }
  get id() { return this.attrs.get('id') ?? ''; }
  set id(value) { this.attrs.set('id', String(value)); }
  get type() { return this.attrs.get('type') ?? ''; }
  get hidden() { return this.attrs.has('hidden'); }
  set hidden(on) { if (on) this.attrs.set('hidden', ''); else this.attrs.delete('hidden'); }
  get attributes() { return [...this.attrs].map(([name, value]) => ({ name, value })); }
  get children() { return this.childNodes.filter((node) => node instanceof SiteEl); }
  get textContent() { return this.childNodes.map((node) => node.textContent).join(''); }
  set textContent(value) { this.childNodes = []; if (String(value)) this.append(new TextNode(value)); }
  getAttribute(name) { return this.attrs.has(name) ? this.attrs.get(name) : null; }
  setAttribute(name, value) { this.attrs.set(name, String(value)); }
  removeAttribute(name) { this.attrs.delete(name); }
  hasAttribute(name) { return this.attrs.has(name); }
  toggleAttribute(name, force) { const on = force ?? !this.attrs.has(name); if (on) this.attrs.set(name, ''); else this.attrs.delete(name); return on; }
  append(...nodes) { for (const node of nodes) { const child = typeof node === 'string' ? new TextNode(node) : node; child.parentNode?.remove?.(child); child.parentNode = this; this.childNodes.push(child); } }
  prepend(node) { node.parentNode?.remove?.(node); node.parentNode = this; this.childNodes.unshift(node); }
  remove(child) {
    if (child) { this.childNodes = this.childNodes.filter((node) => node !== child); child.parentNode = null; return; }
    this.parentNode?.remove(this);
  }
  replaceChildren(...nodes) { for (const node of this.childNodes) node.parentNode = null; this.childNodes = []; this.append(...nodes); }
  addEventListener(type, fn) { (this.listeners[type] ??= []).push(fn); }
  dispatch(type, event = {}) { for (const fn of this.listeners[type] ?? []) fn({ target: this, preventDefault() {}, ...event }); }
  /** Run a type's listeners and wait for each to finish. */
  fire(type, event = {}) { return Promise.all((this.listeners[type] ?? []).map((fn) => fn({ target: this, preventDefault() {}, ...event }))); }
  walk() { const out = []; const visit = (node) => { for (const child of node.children) { out.push(child); visit(child); } }; visit(this); return out; }
  matches(selector) {
    return selector.split(',').some((one) => {
      const steps = one.trim().split(/\s+/);
      if (steps.length > 1) {
        // a descendant selector: the last step is this element's, each one before it some ancestor's, in order
        if (!this.matches(steps.at(-1))) return false;
        let up = this.parentNode;
        for (let i = steps.length - 2; i >= 0; i--) {
          while (up instanceof SiteEl && !up.matches(steps[i])) up = up.parentNode;
          if (!(up instanceof SiteEl)) return false;
          up = up.parentNode;
        }
        return true;
      }
      const parts = one.trim().match(/^([a-zA-Z][a-zA-Z0-9]*)?((?:[.#][\w-]+|\[[^\]]+\])*)$/);
      if (!parts) throw new Error(`siteDom: the selector "${one}" is past this fake`);
      if (parts[1] && parts[1].toUpperCase() !== this.tagName) return false;
      for (const [piece] of parts[2].matchAll(/[.#][\w-]+|\[[^\]]+\]/g)) {
        if (piece[0] === '.') { if (!this.classes().includes(piece.slice(1))) return false; continue; }
        if (piece[0] === '#') { if (this.id !== piece.slice(1)) return false; continue; }
        const [, name, , value] = /^\[([\w-]+)(=(?:"([^"]*)"|'([^']*)'))?\]$/.exec(piece) ?? [];
        if (!name) throw new Error(`siteDom: the selector "${piece}" is past this fake`);
        if (!this.attrs.has(name)) return false;
        if (value !== undefined && this.attrs.get(name) !== value) return false;
      }
      return true;
    });
  }
  querySelectorAll(selector) { return this.walk().filter((node) => node.matches(selector)); }
  querySelector(selector) { return this.querySelectorAll(selector)[0] ?? null; }
}

const unescape = (text) => text.replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&quot;/g, '"').replace(/&amp;/g, '&');

/** A document from HTML: `documentElement`, `body`, `getElementById`, `querySelectorAll`, `createElement`, `createTextNode`. */
export function siteDocument(html = '<html><body></body></html>') {
  const doc = new SiteEl('#document', null);
  doc.createElement = (tag) => new SiteEl(tag, doc);
  doc.createTextNode = (text) => new TextNode(text);
  doc.getElementById = (id) => doc.walk().find((node) => node.id === id) ?? null;
  let at = doc;
  const tokens = String(html).replace(/<!doctype[^>]*>/i, '').replace(/<!--[\s\S]*?-->/g, '').replace(/<(script|style)\b[^>]*>[\s\S]*?<\/\1>/g, '').match(/<\/?[a-zA-Z][^>]*>|[^<]+/g) ?? [];
  for (const token of tokens) {
    if (token.startsWith('</')) { at = at.parentNode ?? doc; continue; }
    if (!token.startsWith('<')) { if (token.trim()) at.append(new TextNode(unescape(token))); continue; }
    const [, tag, rest] = /^<([a-zA-Z][a-zA-Z0-9]*)([\s\S]*?)\/?>$/.exec(token);
    const node = new SiteEl(tag, doc);
    for (const [, name, , value] of rest.matchAll(/([\w:-]+)(=("[^"]*"|'[^']*'))?/g)) node.attrs.set(name, value === undefined ? '' : unescape(value.slice(1, -1)));
    at.append(node);
    if (!VOID.has(tag.toLowerCase()) && !token.endsWith('/>')) at = node;
  }
  doc.documentElement = doc.querySelector('html') ?? doc;
  doc.body = doc.querySelector('body') ?? doc;
  return doc;
}

/** A storage as a browser's: a Map behind getItem, setItem and removeItem. */
export function siteStorageFake(entries = {}) {
  const kept = new Map(Object.entries(entries));
  return { getItem: (key) => (kept.has(key) ? kept.get(key) : null), setItem: (key, value) => kept.set(key, String(value)), removeItem: (key) => kept.delete(key), kept };
}
