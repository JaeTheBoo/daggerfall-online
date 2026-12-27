// A stand-in Discord for the account service's pins, and the two sign-ins that go through it: the game's own
// (/v1/auth/discord/*, on its return page) and the staff site's (/v1/staff/discord/*, on its own page). A code is a
// person, a refresh token is spent at its use, and `refreshes` counts the renewals.
import { DISCORD_TOKEN, DISCORD_API } from '../server-account/src/discordLogin.js';
import { ACCEPTED } from '../src/net/legalLaw.js';

export const DISCORD_GUILD = '900000000000000001';
/** The role that lets a player in, and the role that makes an Admin (on the beta, Project Lead or Lead Developer). */
export const DISCORD_PLAYER_ROLE = '900000000000000011';
export const DISCORD_ADMIN_ROLE = '900000000000000013';
export const SERVICE_BASE = 'https://accounts.invalid';
export const STAFF_PAGE = 'https://staff.invalid/';

/** The service's config where Discord is the one way in, with the game's return page and the staff site's page. */
export const DISCORD_ONLY = Object.freeze({
  DISCORD_LOGIN: 'only',
  DISCORD_CLIENT_ID: '900000000000000002',
  DISCORD_CLIENT_SECRET: 'a-client-secret-of-the-test',
  DISCORD_LOGIN_GUILD: DISCORD_GUILD,
  DISCORD_LOGIN_ROLES: `${DISCORD_PLAYER_ROLE}, ${DISCORD_ADMIN_ROLE}`,
  DISCORD_ADMIN_ROLES: DISCORD_ADMIN_ROLE,
  DISCORD_LOGIN_REDIRECT: `${SERVICE_BASE}/v1/auth/discord/callback`,
  DISCORD_LOGIN_PAGE: 'https://game.invalid/discord/',
  STAFF_DISCORD_PAGE: STAFF_PAGE,
});

const base64url = (/** @type {Uint8Array} */ bytes) => Buffer.from(bytes).toString('base64url');
/** SHA-256 of a word, base64url: a PKCE challenge from its verifier. */
export const hashed = async (/** @type {string} */ word) =>
  base64url(new Uint8Array(await globalThis.crypto.subtle.digest('SHA-256', new TextEncoder().encode(word))));
export const freshVerifier = () => base64url(globalThis.crypto.getRandomValues(new Uint8Array(32)));

/**
 * Stand Discord in for the global fetch until `restore()`. `people[code]` is who signs in with that code:
 * `{ id, username, name, roles }`, with `left` for one off the server and `pending` for one still in its screening;
 * `person(code, roles)` adds one.
 */
export function standInDiscord() {
  const discord = {
    people: /** @type {Record<string, any>} */ ({}),
    live: new Map(),
    access: new Map(),
    sent: /** @type {Record<string, string>} */ ({}),
    refreshes: 0,
    n: 0,
    /** True: Discord answers a member's roles with 429, as it does when asked too often. */
    busy: false,
  };
  const grant = (/** @type {string} */ code) => {
    const n = ++discord.n;
    discord.access.set(`acc-${n}`, code);
    discord.live.set(`ref-${n}`, code);
    return Response.json({ access_token: `acc-${n}`, refresh_token: `ref-${n}`, token_type: 'Bearer', expires_in: 604800 });
  };
  const realFetch = globalThis.fetch;
  globalThis.fetch = async (u, init) => {
    const url = String(u);
    if (url === DISCORD_TOKEN) {
      const form = new URLSearchParams(String(init?.body ?? ''));
      if (form.get('grant_type') === 'refresh_token') {
        discord.refreshes++;
        const code = discord.live.get(form.get('refresh_token') ?? '');
        if (!code) return Response.json({ error: 'invalid_grant' }, { status: 400 });
        discord.live.delete(form.get('refresh_token'));
        return grant(code);
      }
      const code = form.get('code') ?? '';
      const proved = discord.sent[code] === (await hashed(form.get('code_verifier') ?? ''));
      return proved && discord.people[code] ? grant(code) : new Response('{}', { status: 400 });
    }
    if (!url.startsWith(DISCORD_API)) return realFetch(u, init);
    const who = discord.people[discord.access.get(String(init?.headers?.authorization ?? '').replace('Bearer ', '')) ?? ''];
    if (!who) return new Response('{}', { status: 401 });
    if (url === `${DISCORD_API}/users/@me`) return Response.json({ id: who.id, username: who.username, global_name: who.name });
    if (url === `${DISCORD_API}/users/@me/guilds/${DISCORD_GUILD}/member`) {
      if (discord.busy) return Response.json({ message: 'You are being rate limited.', retry_after: 30 }, { status: 429 });
      if (who.left) return new Response('{}', { status: 404 });
      return Response.json({ user: { id: who.id, username: who.username, global_name: who.name }, nick: null, roles: who.roles, pending: who.pending === true });
    }
    throw new Error(`the stand-in Discord was asked ${url}`);
  };
  let made = 0;
  const person = (/** @type {string} */ code, /** @type {string[]} */ roles) => {
    discord.people[code] = { id: `8000000000000${String(++made).padStart(5, '0')}`, username: code, name: code, roles };
    return discord.people[code];
  };
  return { discord, person, restore: () => { globalThis.fetch = realFetch; } };
}

/**
 * Discord's answer for `code` on a sign-in begun at `url`: the browser's way back, read for its state and pass. The
 * stand-in learns the challenge the link carried, as Discord does.
 * @param {any} service @param {any} discord @param {string} url @param {string} state @param {string} code
 */
async function answered(service, discord, url, state, code) {
  discord.sent[code] = new URL(url).searchParams.get('code_challenge') ?? '';
  const res = await service.fetch(`${SERVICE_BASE}/v1/auth/discord/callback?state=${state}&code=${code}`);
  const location = new URL(res.headers.get('location') ?? '');
  return { location, pass: new URLSearchParams(location.hash.slice(1)).get('pass') };
}

/** The game's own Discord sign-in, as its return page makes it: the account signed in, made on the first. */
export async function gameSignIn(/** @type {any} */ service, /** @type {any} */ discord, /** @type {string} */ code) {
  const verifier = freshVerifier();
  const { state, url } = (await service.call('/v1/auth/discord/start', { challenge: await hashed(verifier), back: 'page', ...ACCEPTED })).body;
  const { pass } = await answered(service, discord, url, state, code);
  return (await service.call('/v1/auth/discord/finish', { state, verifier, label: 'test', pass })).body;
}

/**
 * Link Discord, begun by the game account `secret` opens and answered by Discord account `code`: the finish's
 * `{ status, body }`, or the start's where it refused.
 * @param {any} service @param {any} discord @param {string} secret @param {string} code
 */
export async function linkDiscord(service, discord, secret, code) {
  return linkedAt(service, discord, '/v1/account/discord/link', secret, code);
}

/**
 * Change Discord, begun by the game account `secret` opens and answered by Discord account `code`: the finish's
 * `{ status, body }`, or the start's where it refused.
 * @param {any} service @param {any} discord @param {string} secret @param {string} code
 */
export async function changeDiscord(service, discord, secret, code) {
  return linkedAt(service, discord, '/v1/account/discord/change', secret, code);
}

/**
 * A link or a change begun at `path` and answered by Discord account `code`, as linkDiscord says.
 * @param {any} service @param {any} discord @param {string} path @param {string} secret @param {string} code
 */
async function linkedAt(service, discord, path, secret, code) {
  const verifier = freshVerifier();
  const begun = await service.call(path, { challenge: await hashed(verifier), back: 'page' }, secret);
  if (begun.status !== 200) return begun;
  const { pass } = await answered(service, discord, begun.body.url, begun.body.state, code);
  return service.call('/v1/auth/discord/finish', { state: begun.body.state, verifier, pass });
}

/** POST a staff route with a JSON body, as the staff site asks: `{ status, body }`. */
export async function staffCall(/** @type {any} */ service, /** @type {string} */ path, body = {}, session = '') {
  const headers = { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.21', ...(session ? { 'x-staff-session': session } : {}) };
  const response = await service.fetch(`${SERVICE_BASE}${path}`, { method: 'POST', headers, body: JSON.stringify(body) });
  return { status: response.status, body: await response.json().catch(() => null) };
}

/**
 * The staff site's Discord sign-in, begun and finished: `{ status, body }` of the finish, and where Discord sent the
 * browser back. `pass: false` finishes without the pass the browser was given.
 * @param {any} service @param {any} discord @param {string} code @param {{ pass?: boolean }} [how]
 */
export async function staffSignIn(service, discord, code, { pass = true } = {}) {
  const verifier = freshVerifier();
  const begun = await staffCall(service, '/v1/staff/discord/start', { challenge: await hashed(verifier) });
  if (begun.status !== 200) return { ...begun, location: null };
  const { state, url } = begun.body;
  const back = await answered(service, discord, url, state, code);
  const finished = await staffCall(service, '/v1/staff/discord/finish', { state, verifier, ...(pass ? { pass: back.pass } : {}) });
  return { ...finished, location: back.location, state, verifier };
}
