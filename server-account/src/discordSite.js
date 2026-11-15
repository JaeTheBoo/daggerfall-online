// @ts-check
// Discord on the website: an account linked to a Discord account by Discord's own sign-in, a sign-in to the game
// with that link, and the one role the bot gives a linked member. The service never sees a Discord password; it
// keeps the Discord account's id and name, and nothing else of it. Each part is behind a switch of its own.
import { displayName } from './accounts.js';
import { isBanned } from './sanctions.js';
import { siteKey, toBase64Url, fromBase64Url } from './siteKeys.js';
import { deviceOn, deviceCodeOf } from './deviceSignIn.js';
import { DISCORD_API, DISCORD_USER_AGENT, DISCORD_POST_MS } from './discord.js';
import { DISCORD_CALLBACK_PATH } from '../../src/net/sitePaths.js';

/** Where a person is sent to sign in to Discord. */
export const DISCORD_AUTHORIZE = 'https://discord.com/oauth2/authorize';
/** How long a sign-in at Discord may take before the service forgets it began, seconds. */
export const DISCORD_STATE_S = 600;
/** The use the state's key is drawn for. */
export const DISCORD_STATE_INFO = 'dfo-discord-state-v1';
/** What the site's address says came of it, as `?discord=<word>`. */
export const DISCORD_RESULTS = Object.freeze(['linked', 'signed', 'taken', 'banned', 'failed']);

const SNOWFLAKE_RE = /^\d{5,25}$/;
const utf8 = (/** @type {string} */ text) => new TextEncoder().encode(text);

/** The site's own address, or null where the service is told none it can send a browser back to. @param {any} env */
export function siteUrl(env) {
  const told = String(env?.SITE_URL ?? '').replace(/\/+$/, '');
  return /^https:\/\/[a-z0-9.-]+(\/[\w./-]*)?$/i.test(told) ? told : null;
}

/** Whether accounts may be linked: the switch, the application's id and secret, and the site's address. @param {any} env */
export const discordLinkOn = (env) =>
  env?.DISCORD_LINK === 'on' && SNOWFLAKE_RE.test(String(env?.DISCORD_CLIENT_ID ?? '')) && typeof env?.DISCORD_CLIENT_SECRET === 'string' && env.DISCORD_CLIENT_SECRET.length > 0 && !!siteUrl(env);
/** Whether a link signs its account in: its own switch, on top of the link's and the device code's. @param {any} env */
export const discordSignInOn = (env) => discordLinkOn(env) && env?.DISCORD_SIGN_IN === 'on' && deviceOn(env);
/** Whether the bot gives a linked member a role: the server's id, the role's, and the bot's token. @param {any} env */
export const linkedRoleOn = (env) =>
  SNOWFLAKE_RE.test(String(env?.DISCORD_GUILD_ID ?? '')) && SNOWFLAKE_RE.test(String(env?.DISCORD_LINKED_ROLE ?? '')) && typeof env?.DISCORD_BOT_TOKEN === 'string' && env.DISCORD_BOT_TOKEN.length > 0;

/**
 * A state for one trip to Discord and back, marked by the service: what the trip is for, whose it is, and when it
 * lapses. Null where the service has no key to mark it with.
 * @param {any} ctx @param {any} env @param {{ kind: 'link'|'login', player?: string, code?: string }} what
 */
export async function mintState(ctx, env, what) {
  const key = await siteKey(env, ctx.subtle, DISCORD_STATE_INFO);
  if (!key) return null;
  const said = toBase64Url(utf8(JSON.stringify({ ...what, until: ctx.nowS + DISCORD_STATE_S })));
  return `${said}.${toBase64Url(new Uint8Array(await ctx.subtle.sign('HMAC', key, utf8(said))))}`;
}

/** A state read back: what it said, or null for one that is not the service's or has lapsed. @param {any} ctx @param {any} env @param {unknown} state */
export async function readState(ctx, env, state) {
  const [said, mark, more] = typeof state === 'string' && state.length <= 600 ? state.split('.') : [];
  const key = await siteKey(env, ctx.subtle, DISCORD_STATE_INFO);
  const bytes = fromBase64Url(mark, 64);
  if (!key || !said || !bytes || more !== undefined || !(await ctx.subtle.verify('HMAC', key, bytes, utf8(said)))) return null;
  try {
    const what = JSON.parse(new TextDecoder().decode(/** @type {Uint8Array} */ (fromBase64Url(said, 600))));
    return what && Number.isSafeInteger(what.until) && what.until > ctx.nowS && (what.kind === 'link' || what.kind === 'login') ? what : null;
  } catch {
    return null;
  }
}

/** The address a person is sent to at Discord. @param {any} env @param {string} origin the service's own @param {string} state */
function authorizeUrl(env, origin, state) {
  const asked = new URLSearchParams({ client_id: String(env.DISCORD_CLIENT_ID), response_type: 'code', scope: 'identify', redirect_uri: `${origin}${DISCORD_CALLBACK_PATH}`, state, prompt: 'consent' });
  return `${DISCORD_AUTHORIZE}?${asked}`;
}

/** Whether an account is linked, and to whom. @param {any} ctx @param {any} env @param {any} player */
export async function discordLinkOf(ctx, env, player) {
  if (!discordLinkOn(env)) return { on: false, signIn: false, linked: null };
  const row = await ctx.db.prepare('SELECT discord_name, linked_at FROM discord_links WHERE player_id = ?').bind(player.id).first();
  return { on: true, signIn: discordSignInOn(env), linked: row ? { name: row.discord_name || null, at: row.linked_at } : null };
}

/** Begin linking the signed-in account: the address to send its browser to. @param {any} ctx @param {any} env @param {any} player @param {string} origin */
export async function discordLinkStart(ctx, env, player, origin) {
  if (!discordLinkOn(env)) return { error: 'discord-off' };
  const state = await mintState(ctx, env, { kind: 'link', player: player.id });
  return state ? { url: authorizeUrl(env, origin, state) } : { error: 'server' };
}

/**
 * Begin signing in with Discord. The page has asked for a device code first; the trip to Discord approves that code
 * for the linked account, and the page then takes its session as any device does. @param {any} ctx @param {any} env
 * @param {{ code?: unknown }} body @param {string} origin
 */
export async function discordLoginStart(ctx, env, body, origin) {
  if (!discordSignInOn(env)) return { error: 'discord-off' };
  const code = deviceCodeOf(body?.code);
  if (!code) return { error: 'device-code' };
  const state = await mintState(ctx, env, { kind: 'login', code });
  return state ? { url: authorizeUrl(env, origin, state) } : { error: 'server' };
}

/** Ask Discord's API as the bot. Answers the status, 0 where it could not be reached. Never throws. */
async function asBot(/** @type {any} */ env, /** @type {any} */ fetchFn, /** @type {string} */ method, /** @type {string} */ path, /** @type {object|null} */ body = null) {
  try {
    const answer = await fetchFn(`${DISCORD_API}${path}`, {
      method,
      headers: { authorization: `Bot ${env.DISCORD_BOT_TOKEN}`, 'user-agent': DISCORD_USER_AGENT, ...(body ? { 'content-type': 'application/json' } : {}) },
      body: body ? JSON.stringify(body) : undefined,
      signal: AbortSignal.timeout(DISCORD_POST_MS),
    });
    return { status: answer.status, data: await answer.json().catch(() => null) };
  } catch {
    return { status: 0, data: null };
  }
}
export { asBot as discordAsBot };

/**
 * Give or take the linked member's role. A member who is not on the server has no role to give; that is no failure.
 * @param {any} env @param {any} fetchFn @param {string} discordId @param {boolean} give
 */
export async function setLinkedRole(env, fetchFn, discordId, give) {
  if (!linkedRoleOn(env)) return false;
  const said = await asBot(env, fetchFn, give ? 'PUT' : 'DELETE', `/guilds/${env.DISCORD_GUILD_ID}/members/${discordId}/roles/${env.DISCORD_LINKED_ROLE}`);
  if (said.status !== 204 && said.status !== 404) console.warn('[discord] the linked role was not set:', said.status);
  return said.status === 204;
}

/** Who signed in at Discord: `{ id, name }`, or null. The code is spent with Discord; nothing of its answer is kept. */
async function discordUser(/** @type {any} */ env, /** @type {any} */ fetchFn, /** @type {string} */ code, /** @type {string} */ origin) {
  try {
    const form = new URLSearchParams({ client_id: String(env.DISCORD_CLIENT_ID), client_secret: String(env.DISCORD_CLIENT_SECRET), grant_type: 'authorization_code', code, redirect_uri: `${origin}${DISCORD_CALLBACK_PATH}` });
    const token = await fetchFn(`${DISCORD_API}/oauth2/token`, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded', 'user-agent': DISCORD_USER_AGENT }, body: form.toString(), signal: AbortSignal.timeout(DISCORD_POST_MS) });
    const held = token.ok ? await token.json() : null;
    if (typeof held?.access_token !== 'string') return null;
    const me = await fetchFn(`${DISCORD_API}/users/@me`, { headers: { authorization: `Bearer ${held.access_token}`, 'user-agent': DISCORD_USER_AGENT }, signal: AbortSignal.timeout(DISCORD_POST_MS) });
    const user = me.ok ? await me.json() : null;
    if (!SNOWFLAKE_RE.test(String(user?.id ?? ''))) return null;
    return { id: String(user.id), name: String(user.global_name || user.username || '').slice(0, 64) };
  } catch {
    return null;
  }
}

/**
 * Discord sent the browser back. Answers `{ redirect }`: the site's Account page, with what came of it.
 * @param {any} ctx @param {any} env @param {Record<string, string>} query @param {string} origin
 * @param {(url: string, init?: any) => Promise<any>} [fetchFn]
 */
export async function discordCallback(ctx, env, query, origin, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  const site = siteUrl(env);
  if (!discordLinkOn(env) || !site) return { error: 'discord-off' };
  const back = (/** @type {string} */ word, hash = 'overview') => ({ redirect: `${site}/account/?discord=${word}#${hash}` });
  const what = await readState(ctx, env, query?.state);
  if (!what || typeof query?.code !== 'string' || query.code.length > 200) return back('failed');
  const user = await discordUser(env, fetchFn, query.code, origin);
  if (!user) return back('failed', what.kind === 'login' ? 'sign-in' : 'overview');
  const { db, nowS } = ctx;

  if (what.kind === 'login') {
    if (!discordSignInOn(env)) return back('failed', 'sign-in');
    const link = await db.prepare('SELECT p.* FROM discord_links l JOIN players p ON p.id = l.player_id WHERE l.discord_id = ?').bind(user.id).first();
    if (!link) return back('failed', 'sign-in');
    if (isBanned(link, nowS)) return back('banned', 'sign-in');
    const hash = toBase64Url(new Uint8Array(await ctx.subtle.digest('SHA-256', utf8(String(what.code)))));
    const done = await db.prepare('UPDATE auth_device_codes SET player_id = ?, approved_at = ? WHERE code_hash = ? AND player_id IS NULL AND expires_at > ?').bind(link.id, nowS, hash, nowS).run();
    return back(done?.meta?.changes ? 'signed' : 'failed', 'sign-in');
  }

  const player = await db.prepare('SELECT * FROM players WHERE id = ?').bind(String(what.player)).first();
  if (!player) return back('failed');
  const was = await db.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').bind(player.id).first();
  // The account's old link goes only where the new one can stand: a Discord account another player holds moves nothing.
  await db.batch([
    db.prepare('DELETE FROM discord_links WHERE player_id = ?1 AND discord_id != ?2 AND NOT EXISTS (SELECT 1 FROM discord_links WHERE discord_id = ?2 AND player_id != ?1)').bind(player.id, user.id),
    db.prepare('INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING').bind(user.id, player.id, user.name, nowS),
    db.prepare('UPDATE discord_links SET discord_name = ?3 WHERE discord_id = ?1 AND player_id = ?2').bind(user.id, player.id, user.name),
  ]);
  const mine = await db.prepare('SELECT 1 AS one FROM discord_links WHERE discord_id = ? AND player_id = ?').bind(user.id, player.id).first();
  if (!mine) return back('taken');
  if (was?.discord_id && was.discord_id !== user.id) await setLinkedRole(env, fetchFn, was.discord_id, false);
  await setLinkedRole(env, fetchFn, user.id, true);
  return back('linked');
}

/** Unlink the signed-in account, and take the role back. @param {any} ctx @param {any} env @param {any} player @param {any} [fetchFn] */
export async function discordUnlink(ctx, env, player, fetchFn = (/** @type {string} */ url, /** @type {any} */ init) => globalThis.fetch(url, init)) {
  const row = await ctx.db.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').bind(player.id).first();
  if (!row) return { unlinked: 0 };
  await ctx.db.prepare('DELETE FROM discord_links WHERE player_id = ?').bind(player.id).run();
  await setLinkedRole(env, fetchFn, row.discord_id, false);
  return { unlinked: 1, name: displayName(player) };
}
