// Stand-ins for the Staff Panel's pins: a key store, a tab's storage, the channel between the panel and game pages,
// and a game page's window.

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

/** A BroadcastChannel class whose channels of one name hear each other, and never themselves. `settle()` waits for every word to land. */
export function channelHub() {
  const open = new Set();
  let pending = Promise.resolve();
  class Channel {
    constructor(name) {
      this.name = name;
      this.onmessage = null;
      open.add(this);
    }
    postMessage(data) {
      const copy = structuredClone(data);
      for (const other of open) {
        if (other === this || other.name !== this.name) continue;
        pending = pending.then(() => other.onmessage?.({ data: copy }));
      }
    }
    close() {
      open.delete(this);
    }
  }
  return {
    Channel,
    open,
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

/** A game page's window: its origin and address, and messages posted on it heard by its own listeners. */
export function gameWindow({ origin = 'https://play.example.test', search = '', storage = memoryStorage() } = {}) {
  const ears = new Set();
  const heard = [];
  const win = {
    location: { origin, search },
    localStorage: storage,
    heard,
    addEventListener: (type, fn) => type === 'message' && ears.add(fn),
    removeEventListener: (type, fn) => type === 'message' && ears.delete(fn),
    postMessage(data, to) {
      const event = { data: structuredClone(data), source: win, origin: to };
      heard.push(event.data);
      for (const fn of [...ears]) fn(event);
    },
  };
  return win;
}
