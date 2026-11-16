// @ts-check
// Sign-in to the panel with Discord. The flow is OAuth2's authorization code with PKCE and the `identify` scope alone:
// Discord tells the bot who the person is, and the bot works out what they may do from the server itself, so no
// Discord token is kept. The finished sign-in reaches the panel as a one-use ticket in the URL's fragment (never sent
// to a server or a Referer), which the panel trades for a session token it sends as a bearer header. A bearer header
// carries no ambient credential, so the panel API needs no CSRF defence.

import { pkceChallenge, randomToken, sha256Hex } from './botCrypto.js';
import { fail, json, panelOrigins, readJson, redirect } from './botHttp.js';
import { DISCORD_API, USER_AGENT } from './botRest.js';
import { confirmPage, linkRefused, linkStateOf } from './botLink.js';

export const OAUTH_AUTHORIZE = 'https://discord.com/oauth2/authorize';
export const OAUTH_TOKEN = `${DISCORD_API}/oauth2/token`;
export const OAUTH_REVOKE = `${DISCORD_API}/oauth2/token/revoke`;
export const STATE_TTL_S = 600;
export const TICKET_TTL_S = 120;
export const SESSION_IDLE_S = 7 * 86_400;
export const SESSION_MAX_S = 30 * 86_400;
/** last_seen is written at most this often, so a busy panel does not write on every read. */
export const SEEN_EVERY_S = 300;
/** Sign-ins one address may start a minute, in one isolate. */
export const STARTS_A_MINUTE = 10;
export const CALLBACK_PATH = '/v1/auth/discord/callback';

/**
 * @typedef {{ id: string, username: string, globalName: string, avatar: string | null }} PanelUser
 * @typedef {{ env: any, db: any, fetchFn: (url: string, init: any) => Promise<Response>, nowS: number,
 *   later: (p: Promise<any>) => void, selfOrigin: string, cors: Record<string, string>, ip: string }} AuthCtx
 */

/** @type {Map<string, { n: number, until: number }>} */
const starts = new Map();

/** @param {string} address @param {number} nowS */
function tooManyStarts(address, nowS) {
  const w = starts.get(address);
  if (!w || w.until <= nowS) {
    if (starts.size > 5_000) starts.clear();
    starts.set(address, { n: 1, until: nowS + 60 });
    return false;
  }
  w.n++;
  return w.n > STARTS_A_MINUTE;
}

/** The panel's address: PANEL_URL, an absolute https URL. @param {any} env */
export function panelUrl(env) {
  const raw = String(env?.PANEL_URL ?? '');
  try {
    const url = new URL(raw);
    return url.protocol === 'https:' || url.hostname === 'localhost' ? url : null;
  } catch {
    return null;
  }
}

/** A path a sign-in may come back to. */
const RETURN_PATH = /^\/(?!\/)[A-Za-z0-9/_.~-]{0,200}$/;

/**
 * Where a sign-in comes back to: a path on the panel's own site, or a page on a site the panel also runs on
 * (PANEL_ORIGINS), as its origin and path alone. Anything else comes back to the panel's own path.
 * @param {string | null} to @param {URL} panel @param {string[]} [origins]
 */
export function safeReturn(to, panel, origins = []) {
  if (typeof to !== 'string') return panel.pathname;
  if (RETURN_PATH.test(to)) return to;
  let url;
  try {
    url = new URL(to);
  } catch {
    return panel.pathname;
  }
  const known = url.origin === panel.origin || origins.includes(url.origin);
  const bare = !url.username && !url.password && !url.search && !url.hash;
  return known && bare && RETURN_PATH.test(url.pathname) ? `${url.origin}${url.pathname}` : panel.pathname;
}

/** @param {any} env */
export const loginOn = (env) =>
  typeof env?.DISCORD_CLIENT_SECRET === 'string' &&
  env.DISCORD_CLIENT_SECRET.length > 0 &&
  /^\d{5,25}$/.test(String(env?.DISCORD_APPLICATION_ID ?? ''));

/** GET /v1/auth/discord: send the person to Discord. @param {AuthCtx} ctx @param {URL} url */
export async function startLogin(ctx, url, linkState = '') {
  const panel = panelUrl(ctx.env);
  if (!panel) return fail('panel-url', 500, {}, 'PANEL_URL is not set.');
  const returnTo = safeReturn(url.searchParams.get('to'), panel, panelOrigins(ctx.env));
  /** @param {string} error */
  const refuse = (error) => {
    if (linkState) return linkRefused(error);
    const back = new URL(returnTo, panel);
    back.hash = `error=${error}`;
    return redirect(back.toString());
  };
  if (!loginOn(ctx.env)) return refuse('login-off');
  if (tooManyStarts(ctx.ip, ctx.nowS)) return refuse('rate');
  const state = randomToken(24);
  const verifier = randomToken(48);
  await ctx.db
    .prepare(
      'INSERT INTO oauth_states (state_hash, verifier, return_to, created_at, link_state) VALUES (?, ?, ?, ?, ?)',
    )
    .bind(await sha256Hex(state), verifier, returnTo, ctx.nowS, linkState)
    .run();
  const go = new URL(OAUTH_AUTHORIZE);
  go.searchParams.set('response_type', 'code');
  go.searchParams.set('client_id', String(ctx.env.DISCORD_APPLICATION_ID));
  go.searchParams.set('scope', 'identify');
  go.searchParams.set('redirect_uri', `${ctx.selfOrigin}${CALLBACK_PATH}`);
  go.searchParams.set('state', state);
  go.searchParams.set('code_challenge', await pkceChallenge(verifier));
  go.searchParams.set('code_challenge_method', 'S256');
  go.searchParams.set('prompt', 'none');
  return redirect(go.toString());
}

/**
 * GET /v1/link/discord: a link started in the game. The same sign-in, carrying the account service's sealed state.
 * @param {AuthCtx} ctx @param {URL} url
 */
export async function startLink(ctx, url) {
  const linkState = linkStateOf(url);
  if (!linkState) return linkRefused('state');
  return startLogin(ctx, url, linkState);
}

/** GET /v1/auth/discord/callback: Discord sends the person back here. @param {AuthCtx} ctx @param {URL} url */
export async function finishLogin(ctx, url) {
  const panel = panelUrl(ctx.env);
  if (!panel) return fail('panel-url', 500, {}, 'PANEL_URL is not set.');
  /** @param {string} error @param {string} [path] */
  const back = (error, path = panel.pathname) => {
    const target = new URL(path, panel);
    target.hash = error;
    return redirect(target.toString());
  };
  const state = url.searchParams.get('state') ?? '';
  const code = url.searchParams.get('code') ?? '';
  if (!/^[A-Za-z0-9_-]{20,64}$/.test(state)) return back('error=state');
  const row = await ctx.db
    .prepare('DELETE FROM oauth_states WHERE state_hash = ? RETURNING verifier, return_to, created_at, link_state')
    .bind(await sha256Hex(state))
    .first();
  if (!row || ctx.nowS - Number(row.created_at) > STATE_TTL_S) return back('error=state');
  const returnTo = String(row.return_to);
  /** @param {string} error */
  const refuse = (error) => (row.link_state ? linkRefused(error) : back(`error=${error}`, returnTo));
  if (url.searchParams.get('error')) return refuse('denied');
  if (!/^[A-Za-z0-9]{10,64}$/.test(code)) return refuse('code');
  const signedIn = await identify(ctx, code, String(row.verifier));
  if (!signedIn) return refuse('discord');
  const { user, access } = signedIn;
  // A link keeps Discord's token until the person confirms; a panel sign-in needs only who they are.
  if (row.link_state) return confirmPage(ctx, String(row.link_state), access, user, () => revoke(ctx, access));
  ctx.later(revoke(ctx, access));
  const ticket = randomToken(32);
  await ctx.db
    .prepare('INSERT INTO panel_tickets (ticket_hash, user_id, user, created_at) VALUES (?, ?, ?, ?)')
    .bind(await sha256Hex(ticket), user.id, JSON.stringify(user), ctx.nowS)
    .run();
  return back(`ticket=${ticket}`, returnTo);
}

/**
 * Trade the code for an access token and read who it belongs to. The caller revokes the token when it is done with it.
 * @param {AuthCtx} ctx @param {string} code @param {string} verifier
 * @returns {Promise<{ user: PanelUser, access: string } | null>}
 */
async function identify(ctx, code, verifier) {
  const form = new URLSearchParams({
    client_id: String(ctx.env.DISCORD_APPLICATION_ID),
    client_secret: String(ctx.env.DISCORD_CLIENT_SECRET),
    grant_type: 'authorization_code',
    code,
    redirect_uri: `${ctx.selfOrigin}${CALLBACK_PATH}`,
    code_verifier: verifier,
  });
  try {
    const tokenRes = await ctx.fetchFn(OAUTH_TOKEN, {
      method: 'POST',
      headers: { 'content-type': 'application/x-www-form-urlencoded', 'user-agent': USER_AGENT },
      body: form.toString(),
      signal: AbortSignal.timeout(8_000),
    });
    if (!tokenRes.ok) {
      console.warn(`[bot] Discord refused the sign-in code: ${tokenRes.status}`);
      return null;
    }
    const tok = /** @type {any} */ (await tokenRes.json());
    const access = typeof tok?.access_token === 'string' ? tok.access_token : '';
    if (!access) return null;
    const meRes = await ctx.fetchFn(`${DISCORD_API}/users/@me`, {
      headers: { authorization: `Bearer ${access}`, 'user-agent': USER_AGENT },
      signal: AbortSignal.timeout(8_000),
    });
    const me = meRes.ok ? /** @type {any} */ (await meRes.json()) : null;
    if (!/^\d{5,25}$/.test(String(me?.id ?? ''))) {
      ctx.later(revoke(ctx, access));
      return null;
    }
    const user = {
      id: String(me.id),
      username: String(me.username ?? '').slice(0, 64),
      globalName: String(me.global_name ?? me.username ?? '').slice(0, 64),
      avatar: typeof me.avatar === 'string' ? me.avatar : null,
    };
    return { user, access };
  } catch (e) {
    console.warn(`[bot] the sign-in did not reach Discord: ${/** @type {any} */ (e)?.name ?? 'error'}`);
    return null;
  }
}

/** Revoke a Discord token the bot holds. @param {{ env: any, fetchFn: AuthCtx['fetchFn'] }} ctx @param {string} access */
export async function revoke(ctx, access) {
  try {
    await ctx.fetchFn(OAUTH_REVOKE, {
      method: 'POST',
      headers: { 'content-type': 'application/x-www-form-urlencoded', 'user-agent': USER_AGENT },
      body: new URLSearchParams({
        client_id: String(ctx.env.DISCORD_APPLICATION_ID),
        client_secret: String(ctx.env.DISCORD_CLIENT_SECRET),
        token: access,
        token_type_hint: 'access_token',
      }).toString(),
      signal: AbortSignal.timeout(8_000),
    });
  } catch {
    // The token expires by itself within a week; a failed revoke leaves nothing the bot holds.
  }
}

/** POST /v1/auth/exchange: the panel collects its sign-in. @param {AuthCtx} ctx @param {Request} request */
export async function exchange(ctx, request) {
  const body = await readJson(request);
  const ticket = typeof body?.ticket === 'string' ? body.ticket : '';
  if (!/^[A-Za-z0-9_-]{40,64}$/.test(ticket)) return fail('ticket', 400, ctx.cors);
  const row = await ctx.db
    .prepare('DELETE FROM panel_tickets WHERE ticket_hash = ? RETURNING user_id, user, created_at')
    .bind(await sha256Hex(ticket))
    .first();
  if (!row || ctx.nowS - Number(row.created_at) > TICKET_TTL_S) return fail('ticket', 401, ctx.cors);
  const token = randomToken(32);
  await ctx.db
    .prepare('INSERT INTO panel_sessions (token_hash, user_id, user, created_at, last_seen) VALUES (?, ?, ?, ?, ?)')
    .bind(await sha256Hex(token), String(row.user_id), String(row.user), ctx.nowS, ctx.nowS)
    .run();
  return json({ token, user: JSON.parse(String(row.user)) }, 200, ctx.cors);
}

/**
 * The panel user a bearer token belongs to, or null when it is unknown, idle too long or too old.
 * @param {{ db: any, nowS: number }} ctx @param {string} token
 * @returns {Promise<{ user: PanelUser, tokenHash: string } | null>}
 */
export async function sessionOf(ctx, token) {
  if (!token) return null;
  const tokenHash = await sha256Hex(token);
  const row = await ctx.db
    .prepare('SELECT user, created_at, last_seen FROM panel_sessions WHERE token_hash = ?')
    .bind(tokenHash)
    .first();
  if (!row) return null;
  if (ctx.nowS - Number(row.last_seen) > SESSION_IDLE_S || ctx.nowS - Number(row.created_at) > SESSION_MAX_S) {
    await ctx.db.prepare('DELETE FROM panel_sessions WHERE token_hash = ?').bind(tokenHash).run();
    return null;
  }
  if (ctx.nowS - Number(row.last_seen) > SEEN_EVERY_S) {
    await ctx.db
      .prepare('UPDATE panel_sessions SET last_seen = ? WHERE token_hash = ?')
      .bind(ctx.nowS, tokenHash)
      .run();
  }
  return { user: JSON.parse(String(row.user)), tokenHash };
}

/** POST /v1/auth/logout. @param {{ db: any, cors: Record<string, string> }} ctx @param {string} tokenHash */
export async function logout(ctx, tokenHash) {
  await ctx.db.prepare('DELETE FROM panel_sessions WHERE token_hash = ?').bind(tokenHash).run();
  return json({ ok: true }, 200, ctx.cors);
}

/** For tests: forget the per-isolate sign-in counts. */
export const resetStarts = () => starts.clear();
