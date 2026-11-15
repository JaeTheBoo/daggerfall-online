// @ts-check
// The browser's side of web push: the worker that shows a notification, this browser's subscription at its push
// service, and the reader's own words for the worker to show. The page's window is handed in, so a stand-in works
// anywhere else.

/** Where the worker is, from the Account page, and the cache it reads its words from. */
export const PUSH_WORKER = './push-sw.js';
export const PUSH_WORDS_CACHE = 'dfo-push';
export const PUSH_WORDS_KEY = 'push-words';

/** Whether this browser can be told by push. @param {any} scope the page's window */
export const pushHere = (scope) => !!scope?.navigator?.serviceWorker && typeof scope?.PushManager === 'function' && typeof scope?.Notification === 'function';

const keyBytes = (/** @type {string} */ text) => {
  const raw = globalThis.atob(String(text).replace(/-/g, '+').replace(/_/g, '/'));
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
  return bytes;
};

/** This browser's subscription, or null. @param {any} scope */
export async function pushSubscription(scope) {
  try {
    const worker = await scope.navigator.serviceWorker.getRegistration(PUSH_WORKER);
    return (await worker?.pushManager.getSubscription()) ?? null;
  } catch {
    return null;
  }
}

/**
 * Subscribe this browser. The person is asked for leave to notify; the worker is registered for the Account page
 * alone; the words it shows are kept for it. Answers `{ ok: true, sub }`, the subscription as the service takes it,
 * or `push-denied`.
 * @param {any} scope @param {string} key the service's public key @param {Record<string, string>} words
 * @returns {Promise<{ ok: boolean, sub?: any, error?: string }>}
 */
export async function subscribePush(scope, key, words) {
  try {
    if ((await scope.Notification.requestPermission()) !== 'granted') return { ok: false, error: 'push-denied' };
    const worker = await scope.navigator.serviceWorker.register(PUSH_WORKER, { scope: './' });
    await scope.navigator.serviceWorker.ready;
    const made = await worker.pushManager.subscribe({ userVisibleOnly: true, applicationServerKey: keyBytes(key) });
    const store = await scope.caches?.open(PUSH_WORDS_CACHE);
    await store?.put(PUSH_WORDS_KEY, new scope.Response(JSON.stringify(words), { headers: { 'content-type': 'application/json' } }));
    const sub = made.toJSON();
    return sub?.endpoint && sub.keys?.p256dh && sub.keys?.auth ? { ok: true, sub: { endpoint: sub.endpoint, keys: { p256dh: sub.keys.p256dh, auth: sub.keys.auth } } } : { ok: false, error: 'push-denied' };
  } catch {
    return { ok: false, error: 'push-denied' };
  }
}

/** Unsubscribe this browser. Answers the address the service should forget, or null where there was none. @param {any} scope */
export async function unsubscribePush(scope) {
  const held = await pushSubscription(scope);
  if (!held) return null;
  const endpoint = held.endpoint;
  try {
    await held.unsubscribe();
  } catch {
    /* the service forgets it either way */
  }
  return endpoint;
}
