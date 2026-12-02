// @ts-check
// The game's return page for a Discord sign-in (discord/index.html). The account service sends the browser here once
// Discord has answered, with the sign-in's state and a one-time pass in the address's fragment. The game page that
// began the sign-in left its own word on this device (DISCORD_PENDING_KEY); this page collects the session with both
// and leaves the answer for that page to take (DISCORD_DONE_KEY). A sign-in this browser never began collects nothing,
// so a Discord link somebody else began and sent signs nobody in. Kept small: the page loads nothing of the game.

import { t } from '../systems/textManager.js';

/** Where the game page keeps the sign-in it began, and where this page leaves its answer. */
export const DISCORD_PENDING_KEY = 'dagger.discord.pending';
export const DISCORD_DONE_KEY = 'dagger.discord.done';
/** The address the game keeps its account service under (net/accountClient.js SERVICE_KEY). */
const SERVICE_KEY = 'dagger.account.service';
/** How long a sign-in begun on this device stands, ms: the service's own life for one (DISCORD_LOGIN_LIFE_S). */
export const DISCORD_PENDING_MS = 600_000;
const WORD_RE = /^[A-Za-z0-9_-]{32}$/;

/** What the return page says, by how the sign-in went, in the player's language. */
export const RETURN_WORDS = Object.freeze({
  ok: () => t('account.discordReturn.ok', 'Signed in. You can close this tab and go back to the game.'),
  linked: () => t('account.discordReturn.linked', 'Discord is linked. You can close this tab and go back to the game.'),
  create: () => t('account.discordReturn.create', 'This Discord account has no game account yet. Go back to the game to create one.'),
  taken: () => t('account.discordReturn.taken', 'Discord already paired with account'),
  elsewhere: () => t('account.discordReturn.elsewhere', 'This sign-in was not started in this browser, so nothing was signed in. If you did not start it, ignore it.'),
  bad: () => t('account.discordReturn.bad', 'This page only finishes a sign-in Discord sends you back from. Go back to the game and sign in there.'),
  error: () => t('account.discordReturn.error', 'The sign-in did not finish. Go back to the game to see why and try again.'),
});

/** A JSON value kept under `key`, or null. @param {Storage} storage @param {string} key */
const readJson = (storage, key) => {
  try {
    return JSON.parse(storage.getItem(key) ?? 'null');
  } catch {
    return null;
  }
};

/** The state and pass the service sent the browser back with, or null. @param {string} hash */
export function returnOf(hash) {
  const said = new URLSearchParams(String(hash ?? '').replace(/^#/, ''));
  const state = said.get('state') ?? '';
  const pass = said.get('pass') ?? '';
  return WORD_RE.test(state) && WORD_RE.test(pass) ? { state, pass } : null;
}

/**
 * Keeps a sign-in the game page began, for its return page: one at a time, a newer one over an older.
 * @param {Storage} storage @param {string} state @param {string} verifier @param {number} nowMs
 */
export function keepPending(storage, state, verifier, nowMs) {
  storage.setItem(DISCORD_PENDING_KEY, JSON.stringify({ state, verifier, at: nowMs }));
}

/**
 * The answer the return page left for sign-in `state`, taken off the device, or null while there is none.
 * @param {Storage} storage @param {string} state @returns {{ ok: boolean, data?: any, error?: string } | null}
 */
export function takeDone(storage, state) {
  const done = readJson(storage, DISCORD_DONE_KEY);
  if (!done || done.state !== state) return null;
  storage.removeItem(DISCORD_DONE_KEY);
  return done.answer ?? null;
}

/**
 * Collects the sign-in this page was sent back with: `{ said }`, a key of RETURN_WORDS. `finish` asks the service.
 * @param {{ storage: Storage, hash: string, nowMs: number,
 *   finish: (body: { state: string, verifier: string, pass: string }) => Promise<{ ok: boolean, data?: any, error?: string }> }} deps
 */
export async function collectReturn({ storage, hash, nowMs, finish }) {
  const back = returnOf(hash);
  if (!back) return { said: 'bad' };
  const pending = readJson(storage, DISCORD_PENDING_KEY);
  const mine = pending?.state === back.state && typeof pending?.verifier === 'string' && nowMs - Number(pending.at) <= DISCORD_PENDING_MS;
  if (!mine) return { said: 'elsewhere' };
  const answer = await finish({ state: back.state, verifier: pending.verifier, pass: back.pass });
  // a Discord account new here: the service keeps the sign-in for the ticks, and the game card finishes it with this pass
  const asked = answer?.error === 'discord-terms' ? { pass: back.pass } : {};
  const kept = answer?.ok ? { ok: true, data: answer.data } : { ok: false, error: answer?.error ?? 'server', ...asked };
  storage.removeItem(DISCORD_PENDING_KEY);
  storage.setItem(DISCORD_DONE_KEY, JSON.stringify({ state: back.state, answer: kept, at: nowMs }));
  const refused = answer?.error === 'discord-terms' ? 'create' : answer?.error === 'discord-taken' ? 'taken' : 'error';
  return { said: answer?.ok ? (answer.data?.linked === true ? 'linked' : 'ok') : refused };
}

/**
 * The service's finish, asked as the game asks it: `{ ok, data }` or `{ ok: false, error }`.
 * @param {(url: string, init: any) => Promise<Response>} fetchFn @param {string} base @param {object} body
 */
export async function finishAt(fetchFn, base, body) {
  try {
    const response = await fetchFn(`${base}/v1/auth/discord/finish`, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) });
    const data = await response.json().catch(() => null);
    return response.ok ? { ok: true, data } : { ok: false, error: typeof data?.error === 'string' ? data.error : 'server' };
  } catch {
    return { ok: false, error: 'offline' };
  }
}

/**
 * The page itself: reads where it was sent back to, takes the fragment off the address, collects the sign-in and
 * says how it went.
 * @param {{ document: Document, location: Location, history: History, storage: Storage, fetch: typeof fetch, now?: () => number }} page
 */
export async function runDiscordReturn({ document, location, history, storage, fetch: fetchFn, now = Date.now }) {
  const hash = location.hash;
  history.replaceState(null, '', location.pathname);
  const base = storage.getItem(SERVICE_KEY) ?? '';
  const say = (/** @type {keyof typeof RETURN_WORDS} */ said) => {
    const line = document.getElementById('said');
    if (line) line.textContent = RETURN_WORDS[said]();
  };
  if (!/^https:\/\/\S+$/.test(base)) return say(returnOf(hash) ? 'error' : 'bad');
  const { said } = await collectReturn({ storage, hash, nowMs: now(), finish: (body) => finishAt(fetchFn, base, body) });
  say(/** @type {keyof typeof RETURN_WORDS} */ (said));
}
