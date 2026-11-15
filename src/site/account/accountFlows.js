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
 * @typedef {{ ok: boolean, codes?: string[], name?: string, error?: string, until?: number, reason?: string|null, unkept?: boolean }} FlowAnswer
 */

const failed = (/** @type {any} */ answer) => ({ ok: false, error: String(answer.error), ...(answer.until !== undefined ? { until: answer.until, reason: answer.reason ?? null } : {}) });

/** A session this browser would not store: the device is not signed in, and saying so beats a silent loop. */
const NOT_KEPT = Object.freeze({ ok: false, error: 'not-kept' });

/** Whether this browser can keep a session at all, asked before the service is made to open one. @param {any} storage */
function canKeep(storage) {
  try {
    storage.setItem(KEEP_PROBE_KEY, '1');
    storage.removeItem(KEEP_PROBE_KEY);
    return true;
  } catch {
    return false;
  }
}

/** The key the probe above writes and removes. */
export const KEEP_PROBE_KEY = 'dagger.site.keep-probe';

/**
 * Sign in with a username and a password. The session is kept on success.
 * @param {AccountIo} via @param {any} storage @param {{ handle: string, password: string, label?: string|null }} form @returns {Promise<FlowAnswer>}
 */
export async function signIn(via, storage, { handle, password, label = null }) {
  const answer = await askSignIn(via, String(handle ?? '').trim(), String(password ?? ''), label);
  if (!answer.ok) return failed(answer);
  if (!keepSiteSession(storage, answer.data)) return NOT_KEPT;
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
    // a browser that keeps nothing is told before a guest is made for it, or each press would leave one behind
    if (!canKeep(storage)) return NOT_KEPT;
    const guest = await askGuest(via, label);
    if (!guest.ok) return failed(guest);
    if (!keepSiteSession(storage, guest.data)) return NOT_KEPT;
    session = readSession(storage);
    if (!session) return NOT_KEPT;
  }
  const named = await askRegister({ ...via, secret: session.secret }, handle.trim(), password);
  if (!named.ok) {
    // a guest the service no longer knows is forgotten, so the next press starts from a new one
    if (named.error === 'auth' || named.error === 'no-account') forgetSiteSession(storage, session.secret);
    return failed(named);
  }
  // The service gives the named account's session a new secret: one copied off this device while it was a guest's
  // opens nothing now. The new one is kept in the old one's place, and the name is laid over whichever is kept.
  const fresh = typeof named.data.secret === 'string' && named.data.secret ? named.data.secret : session.secret;
  const kept = fresh === session.secret || keepSiteSession(storage, { id: session.id ?? '', name: session.name ?? '', kind: session.kind ?? 'guest', sessionId: session.sessionId ?? '', secret: fresh });
  adoptName(storage, { name: named.data.name ?? named.data.handle ?? handle.trim(), kind: 'linked' }, fresh);
  const codes = Array.isArray(named.data.recoveryCodes) ? named.data.recoveryCodes : typeof named.data.recoveryCode === 'string' ? [named.data.recoveryCode] : [];
  // the codes are answered even where the new secret was not kept: they are the only copy there will be
  return { ok: true, codes, name: named.data.name ?? named.data.handle, unkept: !kept };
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
  const kept = keepSiteSession(storage, { id: answer.data.id, name: answer.data.name, kind: 'linked', sessionId: answer.data.sessionId, secret: answer.data.secret });
  const codes = Array.isArray(answer.data.recoveryCodes) ? answer.data.recoveryCodes : typeof answer.data.recoveryCode === 'string' ? [answer.data.recoveryCode] : [];
  // the codes are answered even where the session was not kept: they are the only copy there will be
  return { ok: true, codes, name: answer.data.name, unkept: !kept };
}

/**
 * Sign this device out, or every device. This device is signed out whatever the service answers, and `unsaid` tells
 * the page when the service was not told. Signing out everywhere is the service's act alone: when it cannot be
 * reached nothing is signed out, the session stays, and the refusal is answered.
 * @param {AccountIo} via @param {any} storage @param {boolean} [all]
 * @returns {Promise<{ ok: boolean, unsaid?: string, error?: string }>}
 */
export async function signOut(via, storage, all = false) {
  const session = readSession(storage);
  const answer = session ? await askSignOut({ ...via, secret: session.secret }, all) : { ok: true, data: {} };
  if (all && !answer.ok && answer.error !== 'auth') return failed(answer);
  forgetSiteSession(storage);
  return answer.ok || answer.error === 'auth' ? { ok: true } : { ok: true, unsaid: answer.error };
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
    if (answer.error === 'auth') forgetSiteSession(storage, session.secret);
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
  if (!keepSiteSession(storage, answer.data)) return NOT_KEPT;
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
 * @param {AccountIo} via @param {any} storage @param {string} code @param {boolean} approve @param {string} [password]
 * @returns {Promise<{ ok: boolean, label?: string|null, error?: string }>}
 */
export async function deviceCode(via, storage, code, approve, password = '') {
  const session = readSession(storage);
  if (!session) return { ok: false, error: 'auth' };
  const mine = { ...via, secret: session.secret };
  const answer = approve ? await approveDevice(mine, String(code ?? ''), String(password ?? '')) : await lookDevice(mine, String(code ?? ''));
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
  // without the tab's storage the trip could only come back to a page that cannot end it
  if (!canKeep(tab)) return NOT_KEPT;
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
  const forget = () => {
    try {
      tab?.removeItem?.(DISCORD_DEVICE_KEY);
    } catch {
      // a tab that will not forget keeps a secret the service has already spent
    }
  };
  try {
    device = tab?.getItem?.(DISCORD_DEVICE_KEY) ?? null;
  } catch {
    device = null;
  }
  if (!device || !ticket) {
    forget();
    return { ok: false, error: 'discord-failed' };
  }
  const answer = await pollDevice(via, device, ticket);
  // a call that never reached the service spends nothing: the tab keeps its secret for the next try
  if (!answer.ok && (answer.error === 'offline' || answer.error === 'server')) return failed(answer);
  forget();
  if (!answer.ok) return failed(answer);
  if (!answer.data.secret) return { ok: false, error: 'discord-failed' };
  if (!keepSiteSession(storage, answer.data)) return NOT_KEPT;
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
