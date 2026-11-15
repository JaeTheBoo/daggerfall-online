// @ts-check
// The site's calls to the account service that carry a session. One door sends a credential, and only in the
// Authorization header; every answer has the same shape, and a failure is an answer, never a throw.
import { ACCOUNT_SERVICE, SITE_ASK_MS } from '../siteApi.js';
import { TERMS_VERSION, PRIVACY_VERSION } from '../../net/legalLaw.js';

/**
 * @typedef {{ fetch?: typeof fetch, base?: string, secret?: string|null }} AccountIo
 * @typedef {{ ok: boolean, data?: any, error?: string, status?: number, until?: number, reason?: string|null, wait?: number }} AccountAnswer
 */

/** What a request that makes an account carries: the versions of the two documents its player ticked. */
export const ACCEPTED = Object.freeze({ terms: TERMS_VERSION, privacy: PRIVACY_VERSION });

/**
 * Ask the service. A `body` makes it a POST; none, a GET. Answers `{ ok: true, data }`, or `{ ok: false, error }`
 * with the service's own word, `offline` when it could not be reached, `server` when its answer could not be read.
 * @param {AccountIo} via @param {string} path @param {object|null} [body] @param {{ method?: string }} [how]
 * @returns {Promise<AccountAnswer>}
 */
export async function accountAsk({ fetch: ask = globalThis.fetch, base = ACCOUNT_SERVICE, secret = null }, path, body = null, { method = body ? 'POST' : 'GET' } = {}) {
  /** @type {Record<string, string>} */
  const headers = { accept: 'application/json' };
  if (body) headers['content-type'] = 'application/json';
  if (secret) headers.authorization = `Bearer ${secret}`;
  let answer;
  try {
    answer = await ask(`${base}${path}`, { method, headers, body: body ? JSON.stringify(body) : undefined, signal: AbortSignal.timeout(SITE_ASK_MS) });
  } catch {
    return { ok: false, error: 'offline' };
  }
  let data = null;
  try {
    data = await answer.json();
  } catch {
    data = null;
  }
  if (answer.ok && data && typeof data === 'object') return { ok: true, data };
  const failed = { ok: false, error: typeof data?.error === 'string' ? data.error : 'server', status: answer.status };
  if (failed.error === 'banned') return { ...failed, until: Number.isSafeInteger(data?.until) ? data.until : 0, reason: typeof data?.reason === 'string' ? data.reason.slice(0, 200) : null };
  if (failed.error === 'queue') return { ...failed, wait: Number.isSafeInteger(data?.wait) ? data.wait : 0 };
  return failed;
}

/** A guest row and the session that owns it. */
export const openGuest = (/** @type {AccountIo} */ via, /** @type {string|null} */ label) => accountAsk(via, '/v1/auth/guest', { label, ...ACCEPTED });
/** Name the account this session belongs to. Answers its recovery codes, readable this once. */
export const register = (/** @type {AccountIo} */ via, /** @type {string} */ handle, /** @type {string} */ password) =>
  accountAsk(via, '/v1/auth/register', { handle, password, set: true, ...ACCEPTED });
export const login = (/** @type {AccountIo} */ via, /** @type {string} */ handle, /** @type {string} */ password, /** @type {string|null} */ label) =>
  accountAsk(via, '/v1/auth/login', { handle, password, label });
export const recover = (/** @type {AccountIo} */ via, /** @type {string} */ handle, /** @type {string} */ code, /** @type {string} */ password) =>
  accountAsk(via, '/v1/auth/recover', { handle, code, password, set: true });
export const readAccount = (/** @type {AccountIo} */ via) => accountAsk(via, '/v1/account');
export const readCharacters = (/** @type {AccountIo} */ via) => accountAsk(via, '/v1/realm');
export const readSaves = (/** @type {AccountIo} */ via) => accountAsk(via, '/v1/saves');
export const changePassword = (/** @type {AccountIo} */ via, /** @type {string} */ oldPassword, /** @type {string} */ password) =>
  accountAsk(via, '/v1/account/password', { oldPassword, password });
export const newRecoveryCodes = (/** @type {AccountIo} */ via, /** @type {string} */ password, /** @type {string} */ code) =>
  accountAsk(via, '/v1/account/recovery-codes', { password, code });
export const logout = (/** @type {AccountIo} */ via, all = false) => accountAsk(via, '/v1/auth/logout', { all });
export const unlinkPatreon = (/** @type {AccountIo} */ via) => accountAsk(via, '/v1/patreon/unlink', {});
/** Take one save out of the cloud. The slot is named in the path, each part escaped. */
export const deleteSave = (/** @type {AccountIo} */ via, /** @type {string} */ characterId, /** @type {string} */ saveName) =>
  accountAsk(via, `/v1/saves/${encodeURIComponent(characterId)}/${encodeURIComponent(saveName)}`, null, { method: 'DELETE' });
