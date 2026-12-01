// The service's address, read as the game's page reads it (net/accountClient.js serviceBase), and one read made with
// the tab's staff session. That module's imports weigh about 800 kB bundled, so this page holds its small reads
// itself; test/staff/session.test.js holds the address to the game's own function.

/** Where a device keeps the service's address. */
export const SERVICE_KEY = 'dagger.account.service';
/** The service a device with no address kept talks to. */
export const DEFAULT_ACCOUNT_SERVICE = 'https://daggerfall-accounts.mackcothran.workers.dev';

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
 * One staff read of the service: a GET whose only credential is the tab's staff session in its own header, never
 * the address. Answers `{ ok: true, data }` or `{ ok: false, error, status }`; a request that could not be made is
 * `offline`. Never throws.
 * @param {{ fetch: typeof fetch, base: string, staff?: string | null }} io @param {string} path
 */
export async function ask({ fetch, base, staff = null }, path) {
  /** @type {Record<string, string>} */
  const headers = { accept: 'application/json' };
  if (staff) headers['x-staff-session'] = staff;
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
