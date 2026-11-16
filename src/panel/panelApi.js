// @ts-check
// The panel's door to the bot: its address, the session token it keeps in this browser, and one call that sends the
// token and turns every answer into { ok, status, body }.

import { appStorage } from '../systems/appStorage.js';

/** The bot's address. A developer can point a local panel elsewhere with the storage key below. */
export const DEFAULT_BOT_SERVICE = 'https://daggerfall-bot.mackcothran.workers.dev';
export const BOT_SERVICE_KEY = 'dagger.bot.service';
export const TOKEN_KEY = 'dagger.bot.panel';

/** @param {Storage | null} store @param {string} key */
function read(store, key) {
  try {
    return store?.getItem(key) ?? '';
  } catch {
    return '';
  }
}

/** @param {Storage | null} store @param {string} key @param {string} value */
function write(store, key, value) {
  try {
    if (value) store?.setItem(key, value);
    else store?.removeItem(key);
  } catch {
    // A browser that refuses storage keeps the session for this page only.
  }
}

/**
 * @param {{ store?: Storage | null, fetchFn?: typeof fetch, local?: boolean }} [deps]
 *   `local` lets a panel served from this machine use another bot.
 */
export function createPanelApi(deps = {}) {
  const store = deps.store === undefined ? appStorage() : deps.store;
  const fetchFn = deps.fetchFn ?? ((url, init) => fetch(url, init));
  const override = deps.local ? read(store, BOT_SERVICE_KEY) : '';
  const base = /^https?:\/\/[^\s/]+$/.test(override) ? override : DEFAULT_BOT_SERVICE;
  let token = read(store, TOKEN_KEY);

  /**
   * A call to the bot. A body is sent as JSON, or as it is when it is a file.
   * @param {string} method @param {string} path @param {any} [body]
   * @returns {Promise<{ ok: boolean, status: number, body: any }>}
   */
  async function call(method, path, body) {
    /** @type {Record<string, string>} */
    const headers = {};
    if (token) headers.authorization = `Bearer ${token}`;
    const file = typeof Blob !== 'undefined' && body instanceof Blob;
    if (body !== undefined)
      headers['content-type'] = file ? body.type || 'application/octet-stream' : 'application/json';
    try {
      const res = await fetchFn(`${base}${path}`, {
        method,
        headers,
        ...(body !== undefined ? { body: file ? body : JSON.stringify(body) } : {}),
      });
      const parsed = await res.json().catch(() => null);
      if (res.status === 401) setToken('');
      return { ok: res.ok, status: res.status, body: parsed };
    } catch {
      return { ok: false, status: 0, body: { error: 'offline', message: 'The bot could not be reached.' } };
    }
  }

  /** @param {string} next */
  function setToken(next) {
    token = next;
    write(store, TOKEN_KEY, next);
  }

  return {
    base,
    call,
    signedIn: () => token.length > 0,
    /**
     * Where the sign-in starts: the bot sends the person to Discord and back to `back`, this page's address or a path.
     * @param {string} back
     */
    signInUrl: (back) => `${base}/v1/auth/discord?to=${encodeURIComponent(back)}`,
    /** Trade the ticket Discord's round trip left in the address for a session. @param {string} ticket */
    async exchange(ticket) {
      const answer = await call('POST', '/v1/auth/exchange', { ticket });
      if (answer.ok && typeof answer.body?.token === 'string') setToken(answer.body.token);
      return answer;
    },
    async signOut() {
      await call('POST', '/v1/auth/logout');
      setToken('');
    },
  };
}

/** @typedef {ReturnType<typeof createPanelApi>} PanelApi */
