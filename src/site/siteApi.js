// @ts-check
// The site's link to the account service: where it is, and one way to ask it a public question.

/** The account service the site asks: the one the game asks (net/accountClient.js DEFAULT_ACCOUNT_SERVICE). */
export const ACCOUNT_SERVICE = 'https://daggerfall-accounts.mackcothran.workers.dev';
/** Where a device keeps another service's address, as the game keeps it (net/accountClient.js SERVICE_KEY). */
export const SERVICE_KEY = 'dagger.account.service';
/** How long a public read is given, ms. */
export const SITE_ASK_MS = 10_000;

/** The service this device asks: the address it was told to use, where it holds one, else the service's own. @param {any} storage */
export function serviceBase(storage) {
  try {
    const kept = storage?.getItem?.(SERVICE_KEY);
    return typeof kept === 'string' && /^https:\/\/\S+$/.test(kept) ? kept : ACCOUNT_SERVICE;
  } catch {
    return ACCOUNT_SERVICE;
  }
}

/**
 * Ask the service a public read. Answers `{ ok: true, data }`, or `{ ok: false, error }` with the service's own word,
 * `offline` when it could not be reached, or `server` when its answer could not be read. Never throws.
 * @param {string} path @param {{ fetch?: typeof fetch, base?: string, timeoutMs?: number }} [io]
 * @returns {Promise<{ ok: boolean, data?: any, error?: string, status?: number }>}
 */
export async function siteGet(path, { fetch: ask = globalThis.fetch, base = ACCOUNT_SERVICE, timeoutMs = SITE_ASK_MS } = {}) {
  let answer;
  try {
    answer = await ask(`${base}${path}`, { headers: { accept: 'application/json' }, signal: AbortSignal.timeout(timeoutMs) });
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
