// The account's session and the service's address, read as the game's page reads them (net/accountClient.js
// storedSession, serviceBase and call). That module's imports weigh about 800 kB bundled, so this page holds the
// three small reads itself; test/staff/session.test.js holds each to the game's own function.

/** Where the game keeps the session and the service's address on a device. */
export const SESSION_KEY = 'dagger.account.session';
export const SERVICE_KEY = 'dagger.account.service';
/** The service a device with no address kept talks to. */
export const DEFAULT_ACCOUNT_SERVICE = 'https://daggerfall-accounts.mackcothran.workers.dev';

/** The session this device signed in with, or null. A shape, not a truth: only the service says whether it holds. */
export function sessionOf(storage) {
  try {
    const raw = storage?.getItem?.(SESSION_KEY);
    if (!raw) return null;
    const v = JSON.parse(raw);
    return typeof v?.secret === 'string' && v.secret ? v : null;
  } catch {
    return null;
  }
}

/** The account service this device talks to. */
export function serviceOf(storage) {
  try {
    const v = storage?.getItem?.(SERVICE_KEY);
    return typeof v === 'string' && /^https:\/\/\S+$/.test(v) ? v : DEFAULT_ACCOUNT_SERVICE;
  } catch {
    return DEFAULT_ACCOUNT_SERVICE;
  }
}

/** A host a developer's own machine serves. */
export const isLocalHost = (host) => host === 'localhost' || host === '127.0.0.1' || host === '[::1]';

/** A service on this machine a local page was pointed at with `?service=`, or null. Never honoured off a local page. */
export function localServiceOf(location) {
  if (!isLocalHost(location?.hostname)) return null;
  let raw = null;
  try {
    raw = new URLSearchParams(location.search ?? '').get('service');
    const u = new URL(raw ?? '');
    return isLocalHost(u.hostname) && /^https?:$/.test(u.protocol) ? u.origin : null;
  } catch {
    return null;
  }
}

/**
 * One signed-in read of the service: a GET whose only credential is the session's secret in the Authorization
 * header. Answers `{ ok: true, data }` or `{ ok: false, error, status }`; a request that could not be made is
 * `offline`. Never throws.
 * @param {{ fetch: typeof fetch, base: string, secret?: string | null }} io @param {string} path
 */
export async function ask({ fetch, base, secret = null }, path) {
  const headers = { accept: 'application/json' };
  if (secret) headers.authorization = `Bearer ${secret}`;
  let res;
  try {
    res = await fetch(`${base}${path}`, { method: 'GET', headers, body: undefined });
  } catch {
    return { ok: false, error: 'offline' };
  }
  let data = null;
  try {
    data = await res.json();
  } catch {
    data = null;
  }
  if (!res.ok) return { ok: false, error: typeof data?.error === 'string' ? data.error : 'server', status: res.status };
  if (!data || typeof data !== 'object') return { ok: false, error: 'offline', status: res.status };
  return { ok: true, data, status: res.status };
}
