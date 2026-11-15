// @ts-check
// The site's link to the account service: where it is, and one way to ask it a public question.

/** The account service the site asks: the one the game asks (net/accountClient.js DEFAULT_ACCOUNT_SERVICE). */
export const ACCOUNT_SERVICE = 'https://daggerfall-accounts.mackcothran.workers.dev';
/** Where a device keeps another service's address, as the game keeps it (net/accountClient.js SITE_SERVICE_KEY). */
export const SITE_SERVICE_KEY = 'dagger.account.service';
/** How long a public read is given, ms. */
export const SITE_ASK_MS = 10_000;

/** The hosts a developer serves the site from. Only there may a device name another service. */
export const DEV_HOSTS = Object.freeze(['localhost', '127.0.0.1', '[::1]']);

/**
 * The service this page asks: the service's own. A page served from a developer's own machine asks the address
 * the device was told to use, where it holds one. Anywhere else that address is not read: whatever it named would
 * be handed a player's password. @param {any} storage @param {string} [host] the page's own host
 */
export function siteServiceBase(storage, host = globalThis.location?.hostname ?? '') {
  if (!DEV_HOSTS.includes(host)) return ACCOUNT_SERVICE;
  try {
    const kept = storage?.getItem?.(SITE_SERVICE_KEY);
    return typeof kept === 'string' && /^https:\/\/\S+$/.test(kept) ? kept : ACCOUNT_SERVICE;
  } catch {
    return ACCOUNT_SERVICE;
  }
}

/**
 * A signal that ends a call after `span` ms, or none in a browser that has no such signal: there a call waits as
 * long as the browser lets it, which is better than a call that is never made.
 * @param {number} span
 */
export const askLimit = (span) => (typeof AbortSignal !== 'undefined' && typeof AbortSignal.timeout === 'function' ? AbortSignal.timeout(span) : undefined);

/**
 * Ask the service a public read. Answers `{ ok: true, data }`, or `{ ok: false, error }` with the service's own word,
 * `offline` when it could not be reached, or `server` when its answer could not be read. Never throws.
 * @param {string} path @param {{ fetch?: typeof fetch, base?: string, timeoutMs?: number }} [io]
 * @returns {Promise<{ ok: boolean, data?: any, error?: string, status?: number }>}
 */
export async function siteGet(path, { fetch: ask = globalThis.fetch, base = ACCOUNT_SERVICE, timeoutMs = SITE_ASK_MS } = {}) {
  let answer;
  try {
    answer = await ask(`${base}${path}`, { headers: { accept: 'application/json' }, signal: askLimit(timeoutMs) });
  } catch {
    return { ok: false, error: 'offline' };
  }
  let data = null;
  try {
    data = await answer.json();
  } catch {
    data = null;
  }
  if (!answer.ok) return { ok: false, error: typeof data?.error === 'string' ? data.error : 'server', status: answer.status };
  if (data == null || typeof data !== 'object') return { ok: false, error: 'server', status: answer.status };
  return { ok: true, data };
}
