// @ts-check
// The site's calls to the account service that carry a session. One door sends a credential, and only in the
// Authorization header; every answer has the same shape, and a failure is an answer, never a throw.
import { ACCOUNT_SERVICE, SITE_ASK_MS, askLimit } from '../siteApi.js';
import { ACCEPTED } from '../../net/legalLaw.js';
import { provenGuest } from '../../net/admitProof.js';
import {
  SITE_CONFIG_PATH, SESSION_CLOSE_PATH, DEVICE_LOOK_PATH, DEVICE_APPROVE_PATH, PASSKEYS_PATH, PASSKEY_ADD_START_PATH,
  PASSKEY_ADD_FINISH_PATH, PASSKEY_REMOVE_PATH, PASSKEY_LOGIN_START_PATH, PASSKEY_LOGIN_FINISH_PATH, STANDING_PATH, APPEAL_PATH, EXPORT_PATH,
  DELETE_PATH, DELETE_CANCEL_PATH, BANNED_PATH, DISCORD_LINK_PATH, DISCORD_LINK_START_PATH, DISCORD_UNLINK_PATH, DISCORD_LOGIN_START_PATH,
  DEVICE_START_PATH, DEVICE_POLL_PATH, PUBLIC_CHARS_PATH, GIFT_PATH, PUSH_PATH,
} from '../../net/sitePaths.js';

/** How long a call whose answer carries codes shown once may take: its answer lost is the codes lost. */
export const CODES_ASK_MS = 60_000;

/**
 * Ask the service. A `body` makes it a POST; none, a GET. Answers `{ ok: true, data }`, or `{ ok: false, error }`
 * with the service's own word, `offline` when it could not be reached, `server` when its answer could not be read.
 * @param {AccountIo} via @param {string} path @param {object|null} [body] @param {{ method?: string, waitMs?: number }} [how]
 * @returns {Promise<AccountAnswer>}
 */
export async function accountAsk({ fetch: ask = globalThis.fetch, base = ACCOUNT_SERVICE, secret = null }, path, body = null, { method = body ? 'POST' : 'GET', waitMs = SITE_ASK_MS } = {}) {
  /** @type {Record<string, string>} */
  const headers = { accept: 'application/json' };
  if (body) headers['content-type'] = 'application/json';
  if (secret) headers.authorization = `Bearer ${secret}`;
  let answer;
  try {
    answer = await ask(`${base}${path}`, { method, headers, body: body ? JSON.stringify(body) : undefined, signal: askLimit(waitMs) });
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

/**
 * @typedef {{ fetch?: typeof fetch, base?: string, secret?: string|null }} AccountIo
 * @typedef {{ ok: boolean, data?: any, error?: string, status?: number, until?: number, reason?: string|null, wait?: number }} AccountAnswer
 */
/** A guest row and the session that owns it. The proof of work a new account pays is found and sent where one is asked. */
export const askGuest = (/** @type {AccountIo} */ via, /** @type {string|null} */ label) =>
  provenGuest((path, body) => accountAsk(via, path, body), { label, ...ACCEPTED });
/** Name the account this session belongs to. Answers its recovery codes, readable this once. */
export const askRegister = (/** @type {AccountIo} */ via, /** @type {string} */ handle, /** @type {string} */ password) =>
  accountAsk(via, '/v1/auth/register', { handle, password, set: true, rotate: true, ...ACCEPTED }, { waitMs: CODES_ASK_MS });
export const askSignIn = (/** @type {AccountIo} */ via, /** @type {string} */ handle, /** @type {string} */ password, /** @type {string|null} */ label) =>
  accountAsk(via, '/v1/auth/login', { handle, password, label });
export const askRecover = (/** @type {AccountIo} */ via, /** @type {string} */ handle, /** @type {string} */ code, /** @type {string} */ password) =>
  accountAsk(via, '/v1/auth/recover', { handle, code, password, set: true }, { waitMs: CODES_ASK_MS });
export const askAccount = (/** @type {AccountIo} */ via) => accountAsk(via, '/v1/account');
export const readCharacters = (/** @type {AccountIo} */ via) => accountAsk(via, '/v1/realm');
export const readSaves = (/** @type {AccountIo} */ via) => accountAsk(via, '/v1/saves');
export const askPassword = (/** @type {AccountIo} */ via, /** @type {string} */ oldPassword, /** @type {string} */ password) =>
  accountAsk(via, '/v1/account/password', { oldPassword, password });
export const askRecoveryCodes = (/** @type {AccountIo} */ via, /** @type {string} */ password, /** @type {string} */ code) =>
  accountAsk(via, '/v1/account/recovery-codes', { password, code }, { waitMs: CODES_ASK_MS });
export const askSignOut = (/** @type {AccountIo} */ via, all = false) => accountAsk(via, '/v1/auth/logout', { all });
export const askPatreonUnlink = (/** @type {AccountIo} */ via) => accountAsk(via, '/v1/patreon/unlink', {});
/** Take one save out of the cloud. The slot is named in the path, each part escaped. */
export const askSaveDelete = (/** @type {AccountIo} */ via, /** @type {string} */ characterId, /** @type {string} */ saveName) =>
  accountAsk(via, `/v1/saves/${encodeURIComponent(characterId)}/${encodeURIComponent(saveName)}`, null, { method: 'DELETE' });

/** Which of the site's features the service has on. */
export const readSiteConfig = (/** @type {AccountIo} */ via) => accountAsk(via, SITE_CONFIG_PATH);
/** Sign one other device out. */
export const closeDevice = (/** @type {AccountIo} */ via, /** @type {string} */ sessionId) => accountAsk(via, SESSION_CLOSE_PATH, { sessionId });
/** What a typed device code is for, and the approval that signs that device in. */
export const lookDevice = (/** @type {AccountIo} */ via, /** @type {string} */ code) => accountAsk(via, DEVICE_LOOK_PATH, { code });
export const approveDevice = (/** @type {AccountIo} */ via, /** @type {string} */ code, /** @type {string} */ password = '') => accountAsk(via, DEVICE_APPROVE_PATH, password ? { code, password } : { code });
/** An account's passkeys, and the two halves of adding one. */
export const readPasskeys = (/** @type {AccountIo} */ via) => accountAsk(via, PASSKEYS_PATH, {});
export const startPasskey = (/** @type {AccountIo} */ via, /** @type {string} */ password) => accountAsk(via, PASSKEY_ADD_START_PATH, { password });
export const finishPasskey = (/** @type {AccountIo} */ via, /** @type {object} */ answer) => accountAsk(via, PASSKEY_ADD_FINISH_PATH, answer);
export const removePasskey = (/** @type {AccountIo} */ via, /** @type {string} */ id) => accountAsk(via, PASSKEY_REMOVE_PATH, { id });
/** The two halves of signing in with a passkey. */
export const startPasskeyLogin = (/** @type {AccountIo} */ via) => accountAsk(via, PASSKEY_LOGIN_START_PATH, {});
export const finishPasskeyLogin = (/** @type {AccountIo} */ via, /** @type {object} */ answer) => accountAsk(via, PASSKEY_LOGIN_FINISH_PATH, answer);

/** What stands against the account, its record and its appeal; and the appeal itself. */
export const askStanding = (/** @type {AccountIo} */ via) => accountAsk(via, STANDING_PATH, {});
export const sendAppeal = (/** @type {AccountIo} */ via, /** @type {string} */ text) => accountAsk(via, APPEAL_PATH, { text });
/** A banned account has no session: its username and password read its standing, and with `text` file its appeal. */
/** @param {AccountIo} via @param {string} handle @param {string} password @param {string} [text] */
export const bannedStanding = (via, handle, password, text) => accountAsk(via, BANNED_PATH, text === undefined ? { handle, password } : { handle, password, text });
/** A copy of the account's data. */
export const exportData = (/** @type {AccountIo} */ via) => accountAsk(via, EXPORT_PATH, {});
/** Ask for the account to be deleted, with its password or a guest's plain yes; and take the request back. */
export const askDelete = (/** @type {AccountIo} */ via, /** @type {string} */ password) => accountAsk(via, DELETE_PATH, password ? { password } : { confirm: true });
export const cancelDelete = (/** @type {AccountIo} */ via) => accountAsk(via, DELETE_CANCEL_PATH, {});

/** The account's Discord link; the address that begins linking, asked with the account's password; and unlinking. */
export const readDiscord = (/** @type {AccountIo} */ via) => accountAsk(via, DISCORD_LINK_PATH, {});
export const startDiscordLink = (/** @type {AccountIo} */ via, /** @type {string} */ password) => accountAsk(via, DISCORD_LINK_START_PATH, { password });
export const unlinkDiscord = (/** @type {AccountIo} */ via) => accountAsk(via, DISCORD_UNLINK_PATH, {});
/** The end of a link: the ticket the trip to Discord came back with, shown by the account that began it. */
export const finishDiscordLink = (/** @type {AccountIo} */ via, /** @type {string} */ ticket) => accountAsk(via, DISCORD_LINK_PATH, { ticket });
/** A device code for this page, the address that signs in with Discord for it, and the ask for its session. */
export const startDevice = (/** @type {AccountIo} */ via, /** @type {string|null} */ label) => accountAsk(via, DEVICE_START_PATH, { label });
export const startDiscordLogin = (/** @type {AccountIo} */ via, /** @type {string} */ code) => accountAsk(via, DISCORD_LOGIN_START_PATH, { code });
/** With a `ticket`, the ask ends a sign-in with Discord: the ticket and the device's secret together open the session. */
/** @param {AccountIo} via @param {string} device @param {string} [ticket] */
export const pollDevice = (via, device, ticket) => accountAsk(via, DEVICE_POLL_PATH, ticket === undefined ? { device } : { device, ticket });

/** The account's characters with whether each has a page; and one turned on or off. */
export const readPublicChars = (/** @type {AccountIo} */ via) => accountAsk(via, PUBLIC_CHARS_PATH, {});
export const setPublicChar = (/** @type {AccountIo} */ via, /** @type {string} */ character, /** @type {boolean} */ open) => accountAsk(via, PUBLIC_CHARS_PATH, { character, open });
/** A gift code redeemed. */
export const redeemGift = (/** @type {AccountIo} */ via, /** @type {string} */ code) => accountAsk(via, GIFT_PATH, { code });
/** Push: whether it is on and the key to subscribe with; a browser's subscription kept; one forgotten. */
export const readPush = (/** @type {AccountIo} */ via) => accountAsk(via, PUSH_PATH, {});
export const keepPush = (/** @type {AccountIo} */ via, /** @type {object} */ sub) => accountAsk(via, PUSH_PATH, { sub });
export const forgetPush = (/** @type {AccountIo} */ via, /** @type {string} */ endpoint) => accountAsk(via, PUSH_PATH, { remove: endpoint });
