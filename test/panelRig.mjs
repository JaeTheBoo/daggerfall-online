// Stand-ins for the Staff Panel's pins: a key store, a tab's storage, and pages that post to one another as a
// browser's windows do.

/** A key store in memory, as the browser's database is to the panel. */
export function memoryKeyStore() {
  const kept = new Map();
  return { get: async (name) => kept.get(name), put: async (name, value) => void kept.set(name, value), remove: async (name) => void kept.delete(name), kept };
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
  const page = ({ search = '', parent = null, opener = null, at = origin } = {}) => {
    const held = { id: ++made, ears: new Set(), spoken: [], opened: [], self: /** @type {any} */ (null) };
    held.self = {
      location: { origin: at, search },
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
