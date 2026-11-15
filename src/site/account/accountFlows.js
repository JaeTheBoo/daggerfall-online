// @ts-check
// What the Account page does, apart from drawing it: sign in, make an account, get back in with a recovery code,
// sign out. Each flow asks the service, keeps or forgets the session, and answers what the page should show.
import {
  askGuest, askRegister, askSignIn, askRecover, askSignOut, askAccount, startPasskey, finishPasskey, startPasskeyLogin, finishPasskeyLogin, lookDevice,
  approveDevice, startDevice, startDiscordLogin, pollDevice, finishDiscordLink,
} from './accountApi.js';
import { makePasskey, usePasskey } from './passkeyBrowser.js';
import { readSession, keepSiteSession, forgetSiteSession, adoptName } from './siteSession.js';
import { handleProblem, passwordProblem } from './accountLaw.js';

/**
 * @typedef {import('./accountApi.js').AccountIo} AccountIo
 * @typedef {{ ok: boolean, codes?: string[], name?: string, error?: string, until?: number, reason?: string|null }} FlowAnswer
 */

const failed = (/** @type {any} */ answer) => ({ ok: false, error: String(answer.error), ...(answer.until !== undefined ? { until: answer.until, reason: answer.reason ?? null } : {}) });

/**
 * Sign in with a username and a password. The session is kept on success.
 * @param {AccountIo} via @param {any} storage @param {{ handle: string, password: string, label?: string|null }} form @returns {Promise<FlowAnswer>}
 */
export async function signIn(via, storage, { handle, password, label = null }) {
  const answer = await askSignIn(via, String(handle ?? '').trim(), String(password ?? ''), label);
  if (!answer.ok) return failed(answer);
  keepSiteSession(storage, answer.data);
  return { ok: true, name: answer.data.name };
}

/**
 * Make a registered account. A guest already on this device is the account that is named, so what it has played is
 * kept; with none, a guest is made first. The form's two ticks and its fields are checked before the service is asked.
 * Answers the recovery codes, readable this once.
 * @param {AccountIo} via @param {any} storage
 * @param {{ handle: string, password: string, again: string, terms: boolean, privacy: boolean, label?: string|null }} form @returns {Promise<FlowAnswer>}
 */
export async function createAccount(via, storage, { handle, password, again, terms, privacy, label = null }) {
  if (!terms || !privacy) return { ok: false, error: 'terms-unaccepted' };
  const problem = handleProblem(handle) ?? passwordProblem(password, again);
  if (problem) return { ok: false, error: problem };
  let session = readSession(storage);
  if (session && session.kind !== 'guest') return { ok: false, error: 'already-registered' };
  if (!session) {
    const guest = await askGuest(via, label);
    if (!guest.ok) return failed(guest);
    keepSiteSession(storage, guest.data);
    session = readSession(storage);
    if (!session) return { ok: false, error: 'server' };
  }
  const named = await askRegister({ ...via, secret: session.secret }, handle.trim(), password);
  if (!named.ok) {
    // a guest the service no longer knows is forgotten, so the next press starts from a new one
    if (named.error === 'auth' || named.error === 'no-account') forgetSiteSession(storage);
    return failed(named);
  }
  adoptName(storage, { name: named.data.name ?? named.data.handle ?? handle.trim(), kind: 'linked' }, session.secret);
  const codes = Array.isArray(named.data.recoveryCodes) ? named.data.recoveryCodes : typeof named.data.recoveryCode === 'string' ? [named.data.recoveryCode] : [];
  return { ok: true, codes, name: named.data.name ?? named.data.handle };
}

/**
 * Get back in with a recovery code and set a new password. Every other device is signed out by the service; this
 * one is signed in. Answers the new codes when the service made a new set.
 * @param {AccountIo} via @param {any} storage @param {{ handle: string, code: string, password: string, again: string, label?: string|null }} form @returns {Promise<FlowAnswer>}
 */
export async function recoverAccount(via, storage, { handle, code, password, again }) {
  const problem = passwordProblem(password, again);
  if (problem) return { ok: false, error: problem };
  const answer = await askRecover(via, String(handle ?? '').trim(), String(code ?? '').trim(), password);
  if (!answer.ok) return failed(answer);
  keepSiteSession(storage, { id: answer.data.id, name: answer.data.name, kind: 'linked', sessionId: answer.data.sessionId, secret: answer.data.secret });
  const codes = Array.isArray(answer.data.recoveryCodes) ? answer.data.recoveryCodes : typeof answer.data.recoveryCode === 'string' ? [answer.data.recoveryCode] : [];
  return { ok: true, codes, name: answer.data.name };
}

/**
 * Sign this device out, or every device. The session is forgotten whatever the service answers: a device that asked
 * to be signed out is signed out.
 * @param {AccountIo} via @param {any} storage @param {boolean} [all]
 */
export async function signOut(via, storage, all = false) {
  const session = readSession(storage);
  const answer = session ? await askSignOut({ ...via, secret: session.secret }, all) : { ok: true, data: {} };
  forgetSiteSession(storage);
  return answer.ok ? { ok: true } : { ok: true, unsaid: answer.error };
}

/**
 * The account as the service holds it now, for the desk. A session the service no longer knows is forgotten.
 * @param {AccountIo} via @param {any} storage
 * @returns {Promise<{ ok: boolean, data?: any, secret?: string, error?: string, until?: number, reason?: string|null }>}
 */
export async function loadAccount(via, storage) {
  const session = readSession(storage);
  if (!session) return { ok: false, error: 'auth' };
  const answer = await askAccount({ ...via, secret: session.secret });
  if (!answer.ok) {
    if (answer.error === 'auth') forgetSiteSession(storage);
    return failed(answer);
  }
  adoptName(storage, answer.data.account, session.secret);
  return { ok: true, data: answer.data, secret: session.secret };
}

/**
 * Sign in with a passkey: the browser asks which, and the service opens a session on its account.
 * @param {AccountIo} via @param {any} storage @param {any} credentials the page's `navigator.credentials` @param {string|null} [label]
 * @returns {Promise<FlowAnswer>}
 */
export async function signInWithPasskey(via, storage, credentials, label = null) {
  const started = await startPasskeyLogin(via);
  if (!started.ok) return failed(started);
  const used = await usePasskey(credentials, started.data, label);
  if (!used.ok) return { ok: false, error: String(used.error) };
  const answer = await finishPasskeyLogin(via, used.body);
  if (!answer.ok) return failed(answer);
  keepSiteSession(storage, answer.data);
  return { ok: true, name: answer.data.name };
}

/**
 * Add a passkey to the signed-in account. An account with a password sends it; a guest has none to send.
 * @param {AccountIo} via @param {any} storage @param {any} credentials @param {{ password?: string, label?: string|null }} form
 * @returns {Promise<FlowAnswer>}
 */
export async function addPasskey(via, storage, credentials, { password = '', label = null }) {
  const session = readSession(storage);
  if (!session) return { ok: false, error: 'auth' };
  const mine = { ...via, secret: session.secret };
  const started = await startPasskey(mine, password);
  if (!started.ok) return failed(started);
  const made = await makePasskey(credentials, started.data, label);
  if (!made.ok) return { ok: false, error: String(made.error) };
  const kept = await finishPasskey(mine, made.body);
  return kept.ok ? { ok: true } : failed(kept);
}

/**
 * Look at a device's code, or approve it. A look answers the device's own label, to be read before the approval.
 * @param {AccountIo} via @param {any} storage @param {string} code @param {boolean} approve
 * @returns {Promise<{ ok: boolean, label?: string|null, error?: string }>}
 */
export async function deviceCode(via, storage, code, approve) {
  const session = readSession(storage);
  if (!session) return { ok: false, error: 'auth' };
  const mine = { ...via, secret: session.secret };
  const answer = approve ? await approveDevice(mine, String(code ?? '')) : await lookDevice(mine, String(code ?? ''));
  return answer.ok ? { ok: true, label: answer.data.label ?? null } : failed(answer);
}

/** Where this tab keeps the secret of the device code its trip to Discord will approve. */
export const DISCORD_DEVICE_KEY = 'dagger.site.discord.device';
/** Whether an address is Discord's own sign-in, the only place the Discord buttons may send a browser. @param {unknown} url */
export const discordAddressOk = (url) => typeof url === 'string' && url.startsWith('https://discord.com/oauth2/authorize?');

/**
 * Begin signing in with Discord: a device code is asked for this page, its secret kept in the tab, and the address
 * of the trip to Discord answered. @param {AccountIo} via @param {any} tab the tab's own storage @param {string|null} [label]
 * @returns {Promise<{ ok: boolean, url?: string, error?: string }>}
 */
export async function beginDiscordSignIn(via, tab, label = null) {
  const device = await startDevice(via, label);
  if (!device.ok) return failed(device);
  const trip = await startDiscordLogin(via, device.data.code);
  if (!trip.ok) return failed(trip);
  if (!discordAddressOk(trip.data.url)) return { ok: false, error: 'server' };
  try {
    tab?.setItem?.(DISCORD_DEVICE_KEY, device.data.device);
  } catch {
    return { ok: false, error: 'server' };
  }
  return { ok: true, url: trip.data.url };
}

/**
 * Back from Discord: the ticket the trip came back with and the secret this tab kept open the session together.
 * A tab that did not begin the trip holds no secret, and a ticket alone opens nothing.
 * @param {AccountIo} via @param {any} storage @param {any} tab @param {string|null} ticket @returns {Promise<FlowAnswer>}
 */
export async function finishDiscordSignIn(via, storage, tab, ticket) {
  let device = null;
  try {
    device = tab?.getItem?.(DISCORD_DEVICE_KEY) ?? null;
    tab?.removeItem?.(DISCORD_DEVICE_KEY);
  } catch {
    device = null;
  }
  if (!device || !ticket) return { ok: false, error: 'discord-failed' };
  const answer = await pollDevice(via, device, ticket);
  if (!answer.ok) return failed(answer);
  if (!answer.data.secret) return { ok: false, error: 'discord-failed' };
  keepSiteSession(storage, answer.data);
  return { ok: true, name: answer.data.name };
}

/**
 * Back from Discord with a link: the signed-in account shows the ticket. Answers the link as the service holds it.
 * @param {AccountIo} via @param {any} storage @param {string|null} ticket
 * @returns {Promise<{ ok: boolean, error?: string }>}
 */
export async function endDiscordLink(via, storage, ticket) {
  const session = readSession(storage);
  if (!session || !ticket) return { ok: false, error: 'discord-failed' };
  const answer = await finishDiscordLink({ ...via, secret: session.secret }, ticket);
  return answer.ok ? { ok: true } : failed(answer);
}

/** The view and the ticket an address's fragment carries back from Discord. @param {string} hash */
export function discordReturn(hash) {
  const [view, ticket] = String(hash ?? '').replace(/^#/, '').split('&ticket=');
  return { view: view ?? '', ticket: ticket && /^[\w.-]{1,900}$/.test(ticket) ? ticket : null };
}
