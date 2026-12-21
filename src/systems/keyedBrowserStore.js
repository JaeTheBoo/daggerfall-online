// @ts-check
// A keyed store kept in this browser: one IndexedDB database with one object store, values by key. Where IndexedDB
// will not open (a private window, a refusal), the store falls back to memory for the life of the tab, so a caller
// never handles the refusal itself. A memory store stands in for the tests.

/**
 * A store held in memory.
 * @returns {KeyedStore}
 */
export function memoryKeyedStore() {
  const rows = new Map();
  return {
    get: async (key) => rows.get(key) ?? null,
    put: async (key, value) => {
      rows.set(key, value);
    },
    remove: async (key) => {
      rows.delete(key);
    },
    entries: async () => [...rows.entries()],
  };
}

/**
 * A store over an IndexedDB factory: the database opens on the first call and is opened again after it closes.
 * @param {{ database: string, store: string, factory: IDBFactory }} options
 * @returns {KeyedStore}
 */
function indexedDbKeyedStore({ database, store, factory }) {
  /** @type {Promise<IDBDatabase> | null} */
  let opening = null;
  const open = () =>
    (opening ??= new Promise((resolve, reject) => {
      const request = factory.open(database, 1);
      request.onupgradeneeded = () => {
        if (!request.result.objectStoreNames.contains(store)) request.result.createObjectStore(store);
      };
      request.onsuccess = () => {
        const opened = request.result;
        opened.onclose = () => {
          opening = null;
        };
        opened.onversionchange = () => {
          opened.close();
          opening = null;
        };
        resolve(opened);
      };
      request.onerror = () => {
        opening = null;
        reject(Object.assign(new Error(`${database} would not open: ${request.error?.message}`), { openFailed: true }));
      };
    }));
  /** @param {IDBTransactionMode} mode @param {(objectStore: IDBObjectStore) => IDBRequest} work */
  const transact = (mode, work) =>
    open().then(
      (opened) =>
        new Promise((resolve, reject) => {
          const transaction = opened.transaction(store, mode);
          const request = work(transaction.objectStore(store));
          transaction.oncomplete = () => resolve(request.result);
          transaction.onerror = () => reject(transaction.error);
          transaction.onabort = () => reject(transaction.error ?? new Error('the transaction aborted'));
        }),
    );
  return {
    get: (key) => transact('readonly', (objectStore) => objectStore.get(key)).then((value) => value ?? null),
    put: (key, value) => transact('readwrite', (objectStore) => objectStore.put(value, key)).then(() => undefined),
    remove: (key) => transact('readwrite', (objectStore) => objectStore.delete(key)).then(() => undefined),
    entries: () =>
      open().then(
        (opened) =>
          new Promise((resolve, reject) => {
            /** @type {[string, any][]} */
            const rows = [];
            const transaction = opened.transaction(store, 'readonly');
            const request = transaction.objectStore(store).openCursor();
            request.onsuccess = () => {
              const cursor = request.result;
              if (!cursor) return;
              rows.push([String(cursor.key), cursor.value]);
              cursor.continue();
            };
            transaction.oncomplete = () => resolve(rows);
            transaction.onerror = () => reject(transaction.error);
          }),
      ),
  };
}

/**
 * A keyed store in IndexedDB that falls back to memory from the first open that fails.
 * @param {{ database: string, store: string, label: string, factory?: IDBFactory | null }} options
 *   `label` names the store in the warning a fallback writes
 * @returns {KeyedStore}
 */
export function browserKeyedStore({ database, store, label, factory = globalThis.indexedDB ?? null }) {
  const memory = memoryKeyedStore();
  /** @type {KeyedStore} */
  let active = factory ? indexedDbKeyedStore({ database, store, factory }) : memory;
  /** @param {keyof KeyedStore} call */
  const resilient =
    (call) =>
    async (/** @type {any[]} */ ...args) => {
      if (active !== memory) {
        try {
          return await /** @type {Function} */ (active[call])(...args);
        } catch (e) {
          if (!e?.openFailed) throw e;
          console.warn(`[${label}] IndexedDB refused - kept for this tab only:`, e.message);
          active = memory;
        }
      }
      return /** @type {Function} */ (memory[call])(...args);
    };
  return { get: resilient('get'), put: resilient('put'), remove: resilient('remove'), entries: resilient('entries') };
}

/**
 * A keyed store's four calls.
 * @typedef {{ get: (key: string) => Promise<any>, put: (key: string, value: any) => Promise<void>,
 *   remove: (key: string) => Promise<void>, entries: () => Promise<[string, any][]> }} KeyedStore
 */
