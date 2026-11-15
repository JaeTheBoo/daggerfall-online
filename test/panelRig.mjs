// Stand-ins for the Staff Panel's pins: a key store, the browser's database, a tab's storage, pages that post to one
// another as a browser's windows do, the window the panel starts on, and the panel's import graph as a browser loads it.
import { readFileSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { parse } from 'acorn';
import { pageHas } from '../src/systems/pageQuery.js';

/** A key store in memory, as the browser's database is to the panel. */
export function memoryKeyStore() {
  const kept = new Map();
  return { get: async (name) => kept.get(name), put: async (name, value) => void kept.set(name, value), remove: async (name) => void kept.delete(name), kept };
}

/**
 * The browser's database as the panel's key store asks it: one store of values by name, each request answered later
 * as a browser answers. `kept` is what it holds.
 */
export function indexedDbFake() {
  const kept = new Map();
  const asked = (run) => {
    const request = { result: undefined, error: null, onsuccess: null, onerror: null, onupgradeneeded: null };
    queueMicrotask(() => {
      try {
        request.result = run(request);
        request.onsuccess?.();
      } catch (err) {
        request.error = err;
        request.onerror?.();
      }
    });
    return request;
  };
  const store = { get: (name) => asked(() => kept.get(name)), put: (value, name) => asked(() => void kept.set(name, value)), delete: (name) => asked(() => void kept.delete(name)) };
  const db = { createObjectStore: () => store, transaction: () => ({ objectStore: () => store }), close: () => {} };
  let made = false;
  const open = () => asked((request) => {
    if (!made) {
      made = true;
      request.result = db;
      request.onupgradeneeded?.();
    }
    return db;
  });
  return { open, kept };
}

/** A storage as a browser's. */
export function memoryStorage(entries = {}) {
  const kept = new Map(Object.entries(entries));
  return { getItem: (key) => (kept.has(key) ? kept.get(key) : null), setItem: (key, value) => void kept.set(key, String(value)), removeItem: (key) => void kept.delete(key), kept };
}

/**
 * Pages that post to one another as a browser's windows do: a message arrives with the window that sent it, as its
 * receiver knows that window (its parent, its opener, a frame's window or a tab it opened). `page(how)` makes one,
 * framed by `parent` or opened by `opener`; `view(of, by)` is the page `of` as the page `by` holds it;
 * `settle()` waits for every message to land. A page keeps what was spoken on its own window in `spoken`.
 * A window has a `name`, empty for a tab a page opened, and kept when `goTo(search)` moves the tab to another address.
 */
export function pagesFake(origin = 'https://play.example.test') {
  const views = new Map();
  let pending = Promise.resolve();
  const deliver = (to, data, target, source, from) => {
    const copy = structuredClone(data);
    pending = pending.then(async () => {
      if (target !== '*' && target !== to.self.location.origin) return;
      if (source === to.self) to.spoken.push(copy);
      for (const fn of [...to.ears]) await fn({ data: copy, origin: from, source });
    });
  };
  const view = (of, by) => {
    if (of === by) return of.self;
    const key = `${of.id}>${by.id}`;
    if (!views.has(key)) {
      views.set(key, {
        postMessage: (data, target) => deliver(of, data, target, view(by, of), by.self.location.origin),
        get closed() {
          return of.self.closed;
        },
      });
    }
    return views.get(key);
  };
  let made = 0;
  const copyOf = (opener) => {
    try {
      return Object.fromEntries(opener.self.sessionStorage.kept);
    } catch {
      return {};
    }
  };
  // a frame shares its tab's storage with the page that frames it; a tab a page opened starts with a copy of that
  // page's, as it stands when the tab is opened
  const page = ({ search = '', parent = null, opener = null, at = origin, session = {}, name = '' } = {}) => {
    const held = { id: ++made, ears: new Set(), spoken: [], opened: [], self: /** @type {any} */ (null) };
    held.self = {
      name,
      location: { origin: at, search },
      sessionStorage: parent ? parent.self.sessionStorage : memoryStorage({ ...(opener ? copyOf(opener) : {}), ...session }),
      closed: false,
      addEventListener: (type, fn) => type === 'message' && held.ears.add(fn),
      removeEventListener: (type, fn) => type === 'message' && held.ears.delete(fn),
      postMessage: (data, target) => deliver(held, data, target, held.self, at),
      open: (url) => {
        const tab = page({ search: new URL(url, `${at}/staff/`).search, opener: held });
        held.opened.push(tab);
        return view(tab, held);
      },
    };
    held.self.self = held.self;
    held.self.parent = parent ? view(parent, held) : held.self;
    held.self.top = parent ? view(parent, held) : held.self;
    held.self.opener = opener ? view(opener, held) : null;
    held.goTo = (next) => void (held.self.location.search = next);
    return held;
  };
  return {
    page,
    view,
    async settle() {
      for (let i = 0; i < 20; i++) {
        const was = pending;
        await was;
        await new Promise((go) => setTimeout(go, 0));
        if (was === pending) return;
      }
    },
  };
}

/**
 * The window the panel starts on: an address whose hash can be set (a `hashchange` follows, as in a browser), the
 * tab's and the browser's storage, and timers that are kept and never run by themselves. `move(hash)` is the address
 * changed from outside the panel; `timers` holds what the panel set, to be run by a pin. `indexedDB` is the browser's
 * database, for a pin that signs in through the panel's own form.
 */
export function panelWindowFake({ hash = '', session = {}, local = {}, indexedDB = null } = {}) {
  const ears = new Map();
  const timers = [];
  let at = hash;
  const fire = async (type, event = {}) => {
    for (const fn of [...(ears.get(type) ?? [])]) await fn(event);
  };
  const win = /** @type {any} */ ({
    location: {
      origin: 'https://play.example.test',
      get hash() {
        return at;
      },
      set hash(value) {
        const next = String(value).startsWith('#') ? String(value) : `#${value}`;
        if (next === at) return;
        at = next;
        fire('hashchange');
      },
    },
    name: '',
    sessionStorage: memoryStorage(session),
    localStorage: memoryStorage(local),
    indexedDB,
    crypto: globalThis.crypto,
    addEventListener: (type, fn) => void (ears.get(type) ?? ears.set(type, new Set()).get(type)).add(fn),
    removeEventListener: (type, fn) => void ears.get(type)?.delete(fn),
    setInterval: (fn, ms) => timers.push({ fn, ms }),
    clearInterval: () => {},
    open: () => null,
  });
  win.top = win;
  win.self = win;
  return { win, timers, fire, move: (next) => void (win.location.hash = next) };
}

/** The relative modules a file imports as it is read: an import or a re-export, and never an `import()` that waits. */
function staticSpecifiers(file) {
  if (!/\.m?js$/.test(file)) return [];
  const tree = parse(readFileSync(new URL(`../${file}`, import.meta.url), 'utf8'), { ecmaVersion: 'latest', sourceType: 'module' });
  return tree.body
    .filter((node) => ['ImportDeclaration', 'ExportAllDeclaration', 'ExportNamedDeclaration'].includes(node.type) && typeof node.source?.value === 'string')
    .map((node) => node.source.value)
    .filter((spec) => spec.startsWith('.'));
}

/** Every module a page loads before it can run its entry: the entry's static imports, to any depth, each file once. */
export function staticGraph(entry) {
  const seen = [];
  const walk = (file) => {
    if (seen.includes(file)) return;
    seen.push(file);
    for (const spec of staticSpecifiers(file)) walk(relative('.', join(dirname(file), spec)).split('\\').join('/'));
  };
  walk(entry);
  return seen;
}

const ENTRY = readFileSync(new URL('../src/main.js', import.meta.url), 'utf8');

/**
 * The game entry's own lines that drop a copied staff session, as its `boot` holds them. `lines` is their text,
 * `before` is what `boot` runs ahead of them, and `run(win)` runs them on a stand-in window: the page's query read
 * from that window's address, the tab's storage that window's own.
 */
export function gameEntryDrop() {
  const boot = ENTRY.slice(ENTRY.indexOf('async function boot() {'));
  const from = boot.indexOf("  if (pageHas('staff')");
  const lines = from < 0 ? '' : boot.slice(from, boot.indexOf('\n  }\n', from) + 4);
  const body = new Function('window', 'pageHas', 'tabStorage', lines);
  return { lines, before: boot.slice(boot.indexOf('\n') + 1, Math.max(from, 0)), run: (win) => body(win, (name) => pageHas(name, win.location.search), () => win.sessionStorage) };
}
