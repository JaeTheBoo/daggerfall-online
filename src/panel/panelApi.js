// @ts-check
// The panel's door to the bot: its address, the session token it keeps in this browser, and one call that sends the
// token and turns every answer into { ok, status, body }.

import { appStorage } from '../systems/appStorage.js';

/** The bot's address. A developer can point a local panel elsewhere with the storage key below. */
export const DEFAULT_BOT_SERVICE = 'https://daggerfall-bot.mackcothran.workers.dev';
export const BOT_SERVICE_KEY = 'dagger.bot.service';
export const TOKEN_KEY = 'dagger.bot.panel';
/** A sign-in this tab began (its time, ms), kept for the tab alone: a ticket it did not begin is not traded. */
export const SIGNING_KEY = 'dagger.bot.signing';
/** How long a begun sign-in waits for its ticket. */
export const SIGNING_TTL_MS = 10 * 60_000;
/** A session whose sign-out did not reach the bot, told again at the next load. */
export const PENDING_OUT_KEY = 'dagger.bot.signout';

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

/** This tab's own storage, or null where the browser refuses it. */
function tabStorage() {
  try {
    return globalThis.sessionStorage ?? null;
  } catch {
    return null;
  }
}

/**
 * @param {{ store?: Storage | null, tab?: Storage | null, fetchFn?: typeof fetch, local?: boolean, now?: () => number }} [deps]
 *   `local` lets a panel served from this machine use another bot.
 */
export function createPanelApi(deps = {}) {
  const store = deps.store === undefined ? appStorage() : deps.store;
  const tab = deps.tab === undefined ? tabStorage() : deps.tab;
  const now = deps.now ?? (() => Date.now());
  const fetchFn = deps.fetchFn ?? ((url, init) => fetch(url, init));
  const override = deps.local ? read(store, BOT_SERVICE_KEY) : '';
  const base = /^https?:\/\/[^\s/]+$/.test(override) ? override : DEFAULT_BOT_SERVICE;
  let token = read(store, TOKEN_KEY);

  /**
   * A call to the bot. A body is sent as JSON, or as it is when it is a file.
   * @param {string} method @param {string} path @param {any} [body]
   * @returns {Promise<{ ok: boolean, status: number, body: any }>}
   */
  async function call(method, path, body, { bearer = token } = {}) {
    /** @type {Record<string, string>} */
    const headers = {};
    if (bearer) headers.authorization = `Bearer ${bearer}`;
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
      // only the session this call carried is let go: another tab may have signed in since
      if (res.status === 401 && bearer && bearer === token) {
        token = '';
        if (read(store, TOKEN_KEY) === bearer) write(store, TOKEN_KEY, '');
      }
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
    /** The person pressed Sign in here: this tab will take the ticket that comes back. */
    beginSignIn() {
      write(tab, SIGNING_KEY, String(now()));
    },
    /**
     * Trade the ticket Discord's round trip left in the address for a session, where this tab began that sign-in: a
     * ticket in a link someone else sent is not traded, so no one is signed in as another. It is sent with no session,
     * and a refusal lets go of nothing. @param {string} ticket
     */
    async exchange(ticket) {
      const began = Number(read(tab, SIGNING_KEY));
      write(tab, SIGNING_KEY, '');
      // a browser that keeps no tab storage cannot tell, and signs in as before
      if (tab && !(began > 0 && now() - began < SIGNING_TTL_MS))
        return { ok: false, status: 0, body: { error: 'ticket' } };
      const answer = await call('POST', '/v1/auth/exchange', { ticket }, { bearer: '' });
      if (answer.ok && typeof answer.body?.token === 'string') setToken(answer.body.token);
      return answer;
    },
    /** Sign out. One that cannot reach the bot is kept and told at the next load, so the session does not live on. */
    async signOut() {
      const held = token;
      setToken('');
      if (!held) return;
      const answer = await call('POST', '/v1/auth/logout', undefined, { bearer: held });
      if (answer.status === 0) write(store, PENDING_OUT_KEY, held);
    },
    /** Tell the bot of a sign-out it did not hear. */
    async finishSignOut() {
      const held = read(store, PENDING_OUT_KEY);
      if (!held) return;
      const answer = await call('POST', '/v1/auth/logout', undefined, { bearer: held });
      if (answer.status !== 0) write(store, PENDING_OUT_KEY, '');
    },
  };
}

/** @typedef {ReturnType<typeof createPanelApi>} PanelApi */
