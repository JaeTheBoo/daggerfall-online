// The staff site's staff session. It is opened by the site's own Discord sign-in: the browser goes to Discord and
// comes back to this page with a one-time pass, which the service trades for a staff session. The session is kept in
// the tab's own session storage, so it ends with the tab, and is sent as `x-staff-session` on each staff request. No
// game sign-in opens it. The service asks the role again on every request; this module only carries the token and
// what the service last said the session may use (its grants, src/net/staffGrants.js), so the page draws only that.

/** The service's Discord sign-in for the staff site (server-account/src/staffDiscordDoor.js) and its header. */
export const DISCORD_START_PATH = '/v1/staff/discord/start';
export const DISCORD_FINISH_PATH = '/v1/staff/discord/finish';
export const STAFF_SESSION_HEADER = 'x-staff-session';
/** Where the tab keeps its staff session: session storage, so a closed tab forgets it. */
export const STAFF_TOKEN_KEY = 'dagger.staff.session';
/** Where the tab keeps a sign-in under way, while the browser is at Discord: its state and its verifier. */
export const DISCORD_PENDING_KEY = 'dagger.staff.discord';
/** The service's renewal of Discord's word on the role (server-account/src/staff.js STAFF_RENEW_PATH), and how often
 *  the open page asks it. The service asks Discord once the word is ten minutes old, so it never reaches the fifteen
 *  past which a request would wait on Discord. */
export const STAFF_RENEW_PATH = '/v1/staff/renew';
export const STAFF_RENEW_EVERY_MS = 5 * 60_000;

import { STAFF_GRANTS } from '../../src/net/staffGrants.js';

const base64url = (/** @type {Uint8Array} */ bytes) => globalThis.btoa(String.fromCharCode(...bytes)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');

/** A PKCE pair: a random verifier the tab keeps, and its SHA-256 the service is told. @param {Crypto} [crypto] */
export async function pkcePair(crypto = globalThis.crypto) {
  const verifier = base64url(crypto.getRandomValues(new Uint8Array(32)));
  const challenge = base64url(new Uint8Array(await crypto.subtle.digest('SHA-256', new globalThis.TextEncoder().encode(verifier))));
  return { verifier, challenge };
}

/** The state and pass Discord's way back put in this page's fragment, or null. @param {string} hash */
export function discordReturnOf(hash) {
  const said = new URLSearchParams(String(hash ?? '').replace(/^#/, ''));
  const state = said.get('state');
  const pass = said.get('pass');
  return state && pass ? { state, pass } : null;
}

/**
 * One POST of JSON to the service. Answers `{ ok: true, data, status }` or `{ ok: false, error, status }`; a request
 * that could not be made is `offline`. Never throws.
 * @param {{ fetch: typeof fetch, base: string, headers?: Record<string, string> }} io @param {string} path @param {object} body
 */
export async function postJson({ fetch, base, headers = {} }, path, body) {
  let response;
  try {
    response = await fetch(`${base}${path}`, {
      method: 'POST',
      headers: { accept: 'application/json', 'content-type': 'application/json', ...headers },
      body: JSON.stringify(body ?? {}),
    });
  } catch {
    return { ok: false, error: 'offline' };
  }
  let data = null;
  try {
    data = await response.json();
  } catch {
    data = null;
  }
  if (!response.ok) return { ok: false, error: typeof data?.error === 'string' ? data.error : 'server', status: response.status };
  if (!data || typeof data !== 'object') return { ok: false, error: 'offline', status: response.status };
  return { ok: true, data, status: response.status };
}

/** A JSON record a tab kept under `key`, or null. A shape, not a truth. @param {any} tabStorage @param {string} key */
function keptRecord(tabStorage, key) {
  try {
    const kept = JSON.parse(tabStorage?.getItem?.(key) ?? 'null');
    return kept && typeof kept === 'object' ? kept : null;
  } catch {
    return null;
  }
}

/** The staff session a tab kept, or null. Only the service says whether it holds. @param {any} tabStorage */
export function keptSession(tabStorage) {
  const kept = keptRecord(tabStorage, STAFF_TOKEN_KEY);
  return typeof kept?.session === 'string' && kept.session ? kept : null;
}

/** The answer for a tab that holds no staff session the service still holds: sign in again. */
const SIGNED_OUT = Object.freeze({ ok: false, error: 'auth', status: 401 });
/** The service's refusals that only a new Discord sign-in mends: the staff session ended, or Discord's word on the
 *  role can no longer be renewed (server-account/src/staff.js staffDiscordRefusal). */
export const LAPSE_ERRORS = Object.freeze(new Set(['staff-session', 'discord-again']));

/**
 * The tab's door to the staff routes.
 * @param {{
 *   fetch: typeof fetch, base: string, tabStorage: any,
 *   go?: (url: string) => void, crypto?: Crypto, now?: () => number,
 *   mockAnswer?: (path: string, body: any) => any,
 * }} deps `go` sends the browser to Discord; `mockAnswer` answers for the service while the page shows made-up
 * numbers, and null otherwise
 */
export function createStaffDoor({ fetch, base, tabStorage, go = (url) => globalThis.location.assign(url), crypto = globalThis.crypto, now = () => Date.now(), mockAnswer = () => null }) {
  let held = keptSession(tabStorage);

  const store = (/** @type {string} */ key, /** @type {any} */ value) => {
    try {
      if (value) tabStorage?.setItem?.(key, JSON.stringify(value));
      else tabStorage?.removeItem?.(key);
    } catch {
      // a tab that keeps nothing signs in again on its next load
    }
  };
  const keep = (/** @type {any} */ session) => {
    held = session;
    store(STAFF_TOKEN_KEY, session);
  };
  const fresh = () => !!held && Number.isFinite(held.expiresAt) && held.expiresAt * 1000 > now();
  /** Who hears that the session lapsed, so the page can ask for a new sign-in without leaving. */
  const lapseListeners = new Set();
  const lapsed = () => {
    for (const listener of lapseListeners) {
      try {
        listener();
      } catch {
        // one listener's fault never keeps the others from hearing
      }
    }
  };
  /** Hears each lapse of the session. Answers the function that stops hearing. @param {() => void} listener */
  const onLapse = (listener) => {
    lapseListeners.add(listener);
    return () => lapseListeners.delete(listener);
  };
  /** Whether this tab began the sign-in a way back names. @param {unknown} state */
  const pendingFor = (state) => typeof state === 'string' && keptRecord(tabStorage, DISCORD_PENDING_KEY)?.state === state;

  /** The session the tab holds, as the tabs ask for it: `{ ok, data }`, or `auth` where the tab must sign in. */
  async function open() {
    const mocked = mockAnswer('/v1/staff/me', {});
    if (mocked) {
      keep(mocked.data);
      return { ok: true, data: held };
    }
    return fresh() ? { ok: true, data: held } : SIGNED_OUT;
  }

  /**
   * Discord's sign-in begun: the state and verifier kept in this tab, and the browser sent on to Discord. `goTo`
   * sends a sign-in window there instead, so this page stays as it is.
   * @param {{ goTo?: (url: string) => void }} [where]
   */
  async function begin({ goTo = go } = {}) {
    const { verifier, challenge } = await pkcePair(crypto);
    const answer = await postJson({ fetch, base }, DISCORD_START_PATH, { challenge });
    if (!answer.ok) return answer;
    const { state, url } = answer.data;
    if (typeof state !== 'string' || typeof url !== 'string' || !url.startsWith('https://')) return { ok: false, error: 'server' };
    store(DISCORD_PENDING_KEY, { state, verifier });
    goTo(url);
    return { ok: true, data: null };
  }

  /**
   * The sign-in Discord sent this tab back from, finished once: the staff session kept. The tab's pending record is
   * spent first, so a reload never sends the pass again.
   * @param {{ state: string, pass: string }} back
   */
  async function collect({ state, pass }) {
    const pending = keptRecord(tabStorage, DISCORD_PENDING_KEY);
    store(DISCORD_PENDING_KEY, null);
    if (!pending || pending.state !== state || typeof pending.verifier !== 'string') return { ok: false, error: 'discord-state', status: 404 };
    const answer = await postJson({ fetch, base }, DISCORD_FINISH_PATH, { state, verifier: pending.verifier, pass });
    if (!answer.ok) return answer;
    if (answer.data.pending || typeof answer.data.session !== 'string') return { ok: false, error: 'discord-state', status: 404 };
    const { session, expiresAt } = answer.data;
    keep({ session, expiresAt, ...memberOf(answer.data) });
    return { ok: true, data: held };
  }

  /**
   * Who the service says this session's member is now, kept with the session: a role or a position may have
   * changed since sign-in. Answers `{ ok, data }`, or the refusal (`auth` where the tab must sign in again).
   */
  async function refreshWho() {
    const mocked = mockAnswer('/v1/staff/me', {});
    if (mocked) return open();
    const answer = await call('/v1/staff/me');
    if (!answer.ok) return answer;
    keep({ ...held, ...memberOf(answer.data) });
    return { ok: true, data: held };
  }

  /** Whether the session's member may see or use a part the grant names: an Admin every part, anyone else their grants. @param {string} grant */
  const may = (grant) => !!held && (held.role === 'admin' || (Array.isArray(held.grants) && held.grants.includes(grant)));

  /**
   * One staff request with the tab's session. One the service has ended is forgotten, and the tab signs in again.
   * A session that ran out, or one Discord no longer vouches for, is told to the lapse listeners.
   */
  async function call(/** @type {string} */ path, body = {}) {
    const mocked = mockAnswer(path, body);
    if (mocked) return mocked;
    if (!fresh()) {
      // a session signed out on purpose is no lapse
      if (held) lapsed();
      return SIGNED_OUT;
    }
    const answer = await postJson({ fetch, base, headers: { [STAFF_SESSION_HEADER]: held.session } }, path, body);
    if (!answer.ok && LAPSE_ERRORS.has(answer.error)) lapsed();
    if (!answer.ok && answer.error === 'staff-session') {
      keep(null);
      return SIGNED_OUT;
    }
    return answer;
  }

  /**
   * Asks the service to renew Discord's word every `every` ms while this tab holds a session, as a poll, so the
   * renewal never keeps an idle session awake. Answers the function that stops it.
   * @param {{ every?: number, repeat?: (run: () => void, ms: number) => any, stopRepeat?: (timer: any) => void }} [timers]
   */
  function keepRenewed({ every = STAFF_RENEW_EVERY_MS, repeat = (run, ms) => setInterval(run, ms), stopRepeat = (timer) => clearInterval(timer) } = {}) {
    const timer = repeat(() => {
      if (fresh()) call(STAFF_RENEW_PATH, { poll: true });
      else if (held) lapsed();
    }, every);
    return () => stopRepeat(timer);
  }

  /** Ends this tab's staff session at the service and forgets it here. */
  async function signOut() {
    const session = held?.session;
    keep(null);
    if (session && !mockAnswer('/v1/staff/logout', {})) await postJson({ fetch, base, headers: { [STAFF_SESSION_HEADER]: session } }, '/v1/staff/logout', {});
  }

  return {
    open, begin, collect, call, refreshWho, may, signOut, keepRenewed, onLapse, pendingFor,
    signedIn: fresh, session: () => (fresh() ? held.session : null), who: () => held,
  };
}

/**
 * The member a session answer names, as the tab keeps it: the role, the positions, the grants (only the ones the
 * page knows), the handle and whether an owner. @param {any} said
 */
function memberOf(said) {
  return {
    role: said?.role,
    positions: Array.isArray(said?.positions) ? said.positions.filter((position) => typeof position === 'string') : [],
    grants: Array.isArray(said?.grants) ? said.grants.filter((grant) => STAFF_GRANTS.includes(grant)) : null,
    handle: said?.handle,
    owner: !!said?.owner,
  };
}
