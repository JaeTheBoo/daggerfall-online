// A preview build is served on the live game's origin, so the browser would hand it the live game's saves, settings
// and caches, and its doors would reach the live servers. Built with VITE_OFFLINE_ONLY=1 it plays offline only and
// keeps all it stores under a prefix of its own. Vite fills in `import.meta.env` only where those words stand as they
// are, and the type checker does not know Vite's field, so the flag lives in this unchecked file, as localBuild.js's.
export const OFFLINE_ONLY = import.meta.env?.VITE_OFFLINE_ONLY === '1';

/** What this build puts before each storage key, database, cache and channel name it uses. */
export const OFFLINE_PREFIX = 'preview.next.';

/** The URL keys that take a boot online: the lane, a realm character, one born online, and a relay of its own. */
export const ONLINE_PARAMS = Object.freeze(['online', 'realm', 'realmnew', 'server']);

/** A database's, cache's or channel's name for this build. */
export const storeName = (name, on = OFFLINE_ONLY) => (on ? OFFLINE_PREFIX + name : name);

/** The boot's params with every online key taken out on this build; on the live build, untouched. */
export function offlineParams(params, on = OFFLINE_ONLY) {
  if (on) for (const key of ONLINE_PARAMS) params.delete(key);
  return params;
}

/** Storage's shape over the keys of `storage` that start with `prefix`, the prefix out of sight. */
export function prefixedStorage(storage, prefix) {
  // Callers sweep `for (i < length) key(i)`, so the own keys are kept between writes: a sweep reads the real storage
  // once, not twice an index. A write through this view, a change in the real storage's size or another tab's write
  // (the storage event) reads it again.
  let cache = /** @type {string[] | null} */ (null),
    seen = -1;
  const ownKeys = () => {
    const size = storage.length;
    if (cache && size === seen) return cache;
    const keys = [];
    for (let index = 0; index < size; index++) {
      const key = storage.key(index);
      if (typeof key === 'string' && key.startsWith(prefix)) keys.push(key.slice(prefix.length));
    }
    cache = keys;
    seen = size;
    return keys;
  };
  const drop = () => {
    cache = null;
  };
  globalThis.addEventListener?.('storage', drop);
  return {
    get length() {
      return ownKeys().length;
    },
    key: (index) => ownKeys()[index] ?? null,
    getItem: (key) => storage.getItem(prefix + key),
    setItem: (key, value) => {
      drop();
      storage.setItem(prefix + key, value);
    },
    removeItem: (key) => {
      drop();
      storage.removeItem(prefix + key);
    },
    clear: () => {
      for (const key of [...ownKeys()]) storage.removeItem(prefix + key);
      drop();
    },
  };
}

const views = new WeakMap();

/** The browser storage this build may use: a prefixed view of it on this build (one per storage, so callers that
 *  compare get the same object), the storage itself on the live build. Null stays null. */
export function ownStorage(storage, on = OFFLINE_ONLY) {
  if (!on || !storage) return storage ?? null;
  let view = views.get(storage);
  if (!view) {
    view = prefixedStorage(storage, OFFLINE_PREFIX);
    views.set(storage, view);
  }
  return view;
}
