// @ts-check
// This browser's staff key. Signing in to the panel takes a password and a signature by a key that lives on the
// device: the service knows the key's public half, registered once with an owner's invite. The private half is made
// by the browser as a key that cannot be exported, and kept in the browser's own database, so no script, this one
// included, can read it out; it can only be asked to sign.

/** What a device signs: what it is doing, the handle, and the second it signed at (server-account/src/staff.js staffWords). */
export const staffWords = (/** @type {'login'|'enroll'} */ what, /** @type {string} */ handle, /** @type {number} */ second) =>
  `dfo-staff:v1:${what}:${handle}:${second}`;

const DB_NAME = 'dfo-staff';
const STORE = 'keys';

const toBase64Url = (/** @type {ArrayBuffer} */ buffer) => {
  let text = '';
  for (const byte of new Uint8Array(buffer)) text += String.fromCharCode(byte);
  return btoa(text).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
};

/** @typedef {{ get: (name: string) => Promise<any>, put: (name: string, value: any) => Promise<void>, remove: (name: string) => Promise<void> }} KeyStore */

/**
 * The browser's own database as a store of keys by name. A CryptoKey is kept as itself, never as bytes.
 * @param {IDBFactory} [factory] @returns {KeyStore}
 */
export function browserKeyStore(factory = globalThis.indexedDB) {
  const open = () =>
    new Promise((resolve, reject) => {
      const asked = factory.open(DB_NAME, 1);
      asked.onupgradeneeded = () => asked.result.createObjectStore(STORE);
      asked.onsuccess = () => resolve(asked.result);
      asked.onerror = () => reject(asked.error);
    });
  const run = async (/** @type {IDBTransactionMode} */ mode, /** @type {(store: IDBObjectStore) => IDBRequest} */ ask) => {
    const db = /** @type {IDBDatabase} */ (await open());
    try {
      return await new Promise((resolve, reject) => {
        const asked = ask(db.transaction(STORE, mode).objectStore(STORE));
        asked.onsuccess = () => resolve(asked.result);
        asked.onerror = () => reject(asked.error);
      });
    } finally {
      db.close();
    }
  };
  return {
    get: (name) => run('readonly', (store) => store.get(name)),
    put: async (name, value) => {
      await run('readwrite', (store) => store.put(value, name));
    },
    remove: async (name) => {
      await run('readwrite', (store) => store.delete(name));
    },
  };
}

/** Whether this browser can make the key the panel signs with. @param {SubtleCrypto|undefined} subtle */
export async function keysSupported(subtle) {
  try {
    await /** @type {SubtleCrypto} */ (subtle).generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']);
    return true;
  } catch {
    return false;
  }
}

/** How far a signed second may stand from the service's clock, s (server-account/src/staff.js STAFF_SIG_S). */
export const SIG_WINDOW_S = 5 * 60;

/**
 * The device's key for one staff handle. `held()` says whether there is one; `make()` makes it (a device not yet
 * enrolled); `proof(what)` signs a login or an enrolment, each on a second later than the last, as the service asks.
 * A second signed far ahead of the clock is not counted on from (`SIG_WINDOW_S`).
 * A key made for an enrolment the service refused is kept and used for the next try. `spare` is a second key under a
 * name of its own, for enrolling again: the handle's own key stays until `replaceOwn()` puts the spare in its place.
 * Two tabs of one browser share the store, so what the service answered about a key is written only to the record
 * that still holds that key: `markEnrolled`, `replaceOwn` and `forget` each take the public key they speak of.
 * @param {string} handle @param {{ store: KeyStore, subtle: SubtleCrypto, now?: () => number, spare?: boolean }} via
 */
export function deviceKey(handle, { store, subtle, now = () => Date.now(), spare = false }) {
  const lower = String(handle).trim().toLowerCase();
  const own = `key:${lower}`;
  const name = spare ? `spare:${lower}` : own;
  return {
    handle: lower,
    held: async () => !!(await store.get(name))?.pair,
    /** Whether the service has taken this key: set once an enrolment or a sign-in with it was answered. */
    enrolled: async () => (await store.get(name))?.enrolled === true,
    make: async () => {
      const pair = /** @type {CryptoKeyPair} */ (await subtle.generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']));
      const pub = toBase64Url(await subtle.exportKey('raw', pair.publicKey));
      await store.put(name, { pair, pub, last: 0, enrolled: false });
      return pub;
    },
    /**
     * The service took the proof of `second` by the key `pub`: that key is enrolled, and that second is the last one
     * the service holds. A record that holds another key by now is left as it is.
     * @param {number} second @param {string} pub
     */
    markEnrolled: async (second, pub) => {
      const kept = await store.get(name);
      if (kept?.pair && kept.pub === pub) await store.put(name, { ...kept, enrolled: true, took: second });
    },
    /**
     * Put the key `pub` in the place of the handle's own, as one the service has taken by its proof of `second`.
     * @param {number} second @param {string} pub
     */
    replaceOwn: async (second, pub) => {
      const kept = await store.get(name);
      if (!kept?.pair || kept.pub !== pub) return;
      await store.put(own, { ...kept, enrolled: true, took: second });
      if (name !== own) await store.remove(name);
    },
    /** Forget the key: any the name holds, or only the key `pub` where one is given. @param {string} [pub] */
    forget: async (pub) => {
      if (pub === undefined || (await store.get(name))?.pub === pub) await store.remove(name);
    },
    /** @param {'login'|'enroll'} what */
    proof: async (what) => {
      const kept = await store.get(name);
      if (!kept?.pair) return null;
      const nowS = Math.floor(now() / 1000);
      // A second kept from a clock that ran ahead is past what the service takes, so the service never took it, and
      // counting on from it would sign ahead for as long as the clock had been wrong. The count goes on from the
      // last second the service did take.
      const last = (kept.last ?? 0) > nowS + SIG_WINDOW_S ? (kept.took ?? 0) : (kept.last ?? 0);
      const second = Math.max(nowS, last + 1);
      await store.put(name, { ...kept, last: second });
      const sig = toBase64Url(await subtle.sign({ name: 'Ed25519' }, kept.pair.privateKey, new TextEncoder().encode(staffWords(what, lower, second))));
      return { pub: kept.pub, ts: second, sig };
    },
  };
}
