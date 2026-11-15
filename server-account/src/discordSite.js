// @ts-check
// Discord on the website: an account linked to a Discord account by Discord's own sign-in, a sign-in to the game
// with that link, and the one role the bot gives a linked member. The service never sees a Discord password; it
// keeps the Discord account's id and name, and nothing else of it. Each part is behind a switch of its own.
import { displayName } from './accounts.js';
import { isBanned } from './sanctions.js';
import { siteKey, toBase64Url, fromBase64Url } from './siteKeys.js';
import { deviceOn, deviceCodeOf, deviceHashOf, devicePoll, DISCORD_APPROVER } from './deviceSignIn.js';
import { passwordRefused } from './passwordProof.js';
import { switchOn, switchWarning, settingSet } from './siteSwitches.js';
import { DISCORD_API, DISCORD_USER_AGENT, DISCORD_POST_MS } from './discord.js';
import { DISCORD_CALLBACK_PATH } from '../../src/net/sitePaths.js';

/** Where a person is sent to sign in to Discord. */
export const DISCORD_AUTHORIZE = 'https://discord.com/oauth2/authorize';
/** How long a sign-in at Discord may take before the service forgets it began, seconds. */
export const DISCORD_STATE_S = 600;
/** The use the state's key is drawn for. */
export const DISCORD_STATE_INFO = 'dfo-discord-state-v1';
/** How long the ticket a trip comes back with is good for, seconds, and the use its key is drawn for. */
export const DISCORD_TICKET_S = 120;
export const DISCORD_TICKET_INFO = 'dfo-discord-ticket-v1';
/** The most characters of marked words the service reads. */
const MARKED_MAX = 900;
/** What the site's address says came of it, as `?discord=<word>`. */
export const DISCORD_RESULTS = Object.freeze(['linked', 'signed', 'banned', 'failed']);

const SNOWFLAKE_RE = /^\d{5,25}$/;
const utf8 = (/** @type {string} */ text) => new TextEncoder().encode(text);

/** The site's own address, or null where the service is told none it can send a browser back to. @param {any} env */
export function siteUrl(env) {
  const told = String(env?.SITE_URL ?? '').replace(/\/+$/, '');
  return /^https:\/\/[a-z0-9.-]+(\/[\w./-]*)?$/i.test(told) ? told : null;
}

/** Whether accounts may be linked: the switch, the application's id and secret, and the site's address. @param {any} env */
export function discordLinkOn(env) {
  if (!switchOn(env, 'DISCORD_LINK')) return false;
  if (SNOWFLAKE_RE.test(String(env?.DISCORD_CLIENT_ID ?? '')) && settingSet(env, 'DISCORD_CLIENT_SECRET') && siteUrl(env)) return true;
  switchWarning('DISCORD_LINK', 'it needs DISCORD_CLIENT_ID (the application\'s id), the DISCORD_CLIENT_SECRET secret, and SITE_URL as an https address');
  return false;
}
/** Whether a link signs its account in: its own switch, on top of the link's and the device code's. @param {any} env */
export function discordSignInOn(env) {
  if (!switchOn(env, 'DISCORD_SIGN_IN')) return false;
  if (discordLinkOn(env) && deviceOn(env)) return true;
  switchWarning('DISCORD_SIGN_IN', 'it needs DISCORD_LINK and DEVICE_SIGN_IN on');
  return false;
}
/** Whether the bot gives a linked member a role: the server's id, the role's, and the bot's token. @param {any} env */
export function linkedRoleOn(env) {
  const role = SNOWFLAKE_RE.test(String(env?.DISCORD_LINKED_ROLE ?? ''));
  if (role && SNOWFLAKE_RE.test(String(env?.DISCORD_GUILD_ID ?? '')) && settingSet(env, 'DISCORD_BOT_TOKEN')) return true;
  if (settingSet(env, 'DISCORD_LINKED_ROLE')) switchWarning('DISCORD_LINKED_ROLE', 'it is a role\'s id, and it needs DISCORD_GUILD_ID and the DISCORD_BOT_TOKEN secret');
  return false;
}

/** Words the service marks under the key for `info`, good for `life` seconds. Null where it has no key to mark with. */
async function marked(/** @type {any} */ ctx, /** @type {any} */ env, /** @type {string} */ info, /** @type {object} */ what, /** @type {number} */ life) {
  const key = await siteKey(env, ctx.subtle, info);
  if (!key) return null;
  const said = toBase64Url(utf8(JSON.stringify({ ...what, until: ctx.nowS + life })));
  return `${said}.${toBase64Url(new Uint8Array(await ctx.subtle.sign('HMAC', key, utf8(said))))}`;
}

/** Marked words read back: what they said, or null for ones the key for `info` did not mark or that have lapsed. */
async function unmarked(/** @type {any} */ ctx, /** @type {any} */ env, /** @type {string} */ info, /** @type {unknown} */ text) {
  const [said, mark, more] = typeof text === 'string' && text.length <= MARKED_MAX ? text.split('.') : [];
  const key = await siteKey(env, ctx.subtle, info);
  const bytes = fromBase64Url(mark, 64);
  if (!key || !said || !bytes || more !== undefined || !(await ctx.subtle.verify('HMAC', key, bytes, utf8(said)))) return null;
  try {
    const what = JSON.parse(new TextDecoder().decode(/** @type {Uint8Array} */ (fromBase64Url(said, MARKED_MAX))));
    return what && Number.isSafeInteger(what.until) && what.until > ctx.nowS && (what.kind === 'link' || what.kind === 'login') ? what : null;
  } catch {
    return null;
  }
}

/**
 * A state for one trip to Discord and back, marked by the service: what the trip is for, whose it is, and when it
 * lapses. Null where the service has no key to mark it with.
 * @param {any} ctx @param {any} env @param {{ kind: 'link'|'login', player?: string, code?: string }} what
 */
export const mintState = (ctx, env, what) => marked(ctx, env, DISCORD_STATE_INFO, what, DISCORD_STATE_S);
/** A state read back: what it said, or null for one that is not the service's or has lapsed. @param {any} ctx @param {any} env @param {unknown} state */
export const readState = (ctx, env, state) => unmarked(ctx, env, DISCORD_STATE_INFO, state);

// The address that begins a trip to Discord can be handed to anyone, so the browser that comes back may not be the
// one that began. The door it comes back to therefore changes nothing: it hands that browser a ticket. The trip
// ends only where the ticket is shown with what the beginner alone holds, a device's secret or an account's session.
/**
 * The ticket a trip comes back with: who signed in at Discord, and what the trip was for. Its key is its own, so a
 * state is no ticket and a ticket no state.
 * @param {any} ctx @param {any} env @param {{ kind: 'link'|'login', player: string, discord: string, code?: string, name?: string }} what
 */
export const mintTicket = (ctx, env, what) => marked(ctx, env, DISCORD_TICKET_INFO, what, DISCORD_TICKET_S);
/** A ticket read back, or null. @param {any} ctx @param {any} env @param {unknown} ticket */
export const readTicket = (ctx, env, ticket) => unmarked(ctx, env, DISCORD_TICKET_INFO, ticket);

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

/**
 * Begin linking the signed-in account: the address to send its browser to. A link is a way in, so the account proves
 * its password first, as it does to add a passkey. A guest has no password to prove and links nothing: a way in
 * left on a guest's row would still open it once somebody registered on that row.
 * Answers `{ url }`, or `discord-off`, `not-registered`, `rate`, `bad-login`.
 * @param {any} ctx @param {any} env @param {any} player @param {{ password?: unknown }} body @param {string} origin
 */
export async function discordLinkStart(ctx, env, player, body, origin) {
  if (!discordLinkOn(env)) return { error: 'discord-off' };
  if (!player?.password) return { error: 'not-registered' };
  const refused = await passwordRefused(ctx, player, body?.password);
  if (refused) return { error: refused };
  const state = await mintState(ctx, env, { kind: 'link', player: player.id });
  return state ? { url: authorizeUrl(env, origin, state) } : { error: 'server' };
}

/**
 * Begin signing in with Discord. The page has asked for a device code first; the trip to Discord comes back with a
 * ticket for that code, and the page ends it with the code's secret. @param {any} ctx @param {any} env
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
 * Whether Discord refused the bot itself, whatever it was asked: its token (401), its leave in the channel or the
 * server (403), or a channel or a server that is not there (404). Nothing it was asked to post is at fault.
 * @param {number} status
 */
export const botRefused = (status) => status === 401 || status === 403 || status === 404;

/**
 * Say once an isolate that Discord refuses the bot, by the switch whose work it holds up and the status answered.
 * @param {string} name the switch @param {number} status
 */
export function botRefusedSaid(name, status) {
  switchWarning(name, `Discord refuses the bot (status ${status}): its token, its leave there, or the id it was given is wrong, and nothing is sent until it is put right`);
}

/**
 * Ask Discord to give or take the linked member's role. Answers Discord's status: 204 for done, 404 for a member
 * who is not on the server, 0 where Discord could not be reached. Asked only while `linkedRoleOn`.
 * @param {any} env @param {any} fetchFn @param {string} discordId @param {boolean} give @returns {Promise<number>}
 */
export async function linkedRoleStatus(env, fetchFn, discordId, give) {
  const said = await asBot(env, fetchFn, give ? 'PUT' : 'DELETE', `/guilds/${env.DISCORD_GUILD_ID}/members/${discordId}/roles/${env.DISCORD_LINKED_ROLE}`);
  return said.status;
}

/**
 * Give or take the linked member's role. A member who is not on the server has no role to give; that is no failure.
 * @param {any} env @param {any} fetchFn @param {string} discordId @param {boolean} give
 */
export async function setLinkedRole(env, fetchFn, discordId, give) {
  if (!linkedRoleOn(env)) return false;
  const status = await linkedRoleStatus(env, fetchFn, discordId, give);
  if (status !== 204 && status !== 404) console.warn('[discord] the linked role was not set:', status);
  return status === 204;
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
 * Discord sent a browser back. Nothing is changed here: the browser is sent on to the site's Account page with what
 * came of the trip and, where it went well, a ticket in the address's fragment, which no server is sent.
 * @param {any} ctx @param {any} env @param {Record<string, string>} query @param {string} origin
 * @param {(url: string, init?: any) => Promise<any>} [fetchFn]
 */
export async function discordCallback(ctx, env, query, origin, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  const site = siteUrl(env);
  if (!discordLinkOn(env) || !site) return { error: 'discord-off' };
  const back = (/** @type {string} */ word, hash = 'overview', /** @type {string|null} */ ticket = null) => ({ redirect: `${site}/account/?discord=${word}#${hash}${ticket ? `&ticket=${ticket}` : ''}` });
  const what = await readState(ctx, env, query?.state);
  if (!what || typeof query?.code !== 'string' || query.code.length > 200) return back('failed');
  const view = what.kind === 'login' ? 'sign-in' : 'overview';
  const user = await discordUser(env, fetchFn, query.code, origin);
  if (!user) return back('failed', view);

  if (what.kind === 'login') {
    if (!discordSignInOn(env)) return back('failed', view);
    const link = await ctx.db.prepare('SELECT p.* FROM discord_links l JOIN players p ON p.id = l.player_id WHERE l.discord_id = ?').bind(user.id).first();
    if (!link) return back('failed', view);
    if (isBanned(link, ctx.nowS)) return back('banned', view);
    const ticket = await mintTicket(ctx, env, { kind: 'login', player: link.id, discord: user.id, code: String(what.code) });
    return ticket ? back('signed', view, ticket) : back('failed', view);
  }
  const ticket = await mintTicket(ctx, env, { kind: 'link', player: String(what.player), discord: user.id, name: user.name });
  return ticket ? back('linked', view, ticket) : back('failed', view);
}

const linkStands = (/** @type {any} */ db, /** @type {string} */ discordId, /** @type {string} */ playerId) =>
  db.prepare('SELECT 1 AS one FROM discord_links WHERE discord_id = ? AND player_id = ?').bind(discordId, playerId).first();

/**
 * The end of a sign-in with Discord: the page shows the ticket its trip came back with and the secret of the device
 * code it began with. The code is approved for the linked account, in the link's own name, and handed over as any
 * device's is. The session is written only while the link still stands (deviceSignIn.js devicePoll), so a code left
 * approved opens nothing once its account is recovered, unlinked or erased.
 * @param {any} ctx @param {any} env @param {{ ticket?: unknown, device?: unknown }} body
 */
export async function discordLoginFinish(ctx, env, body) {
  if (!discordSignInOn(env)) return { error: 'discord-off' };
  const what = await readTicket(ctx, env, body?.ticket);
  const code = what?.kind === 'login' ? deviceCodeOf(what.code) : null;
  if (!what || !code || typeof body?.device !== 'string' || !SNOWFLAKE_RE.test(String(what.discord))) return { error: 'discord-failed' };
  const { db, nowS, subtle } = ctx;
  const approved = await db
    .prepare(
      `UPDATE auth_device_codes SET player_id = ?1, approved_by = ?6, approved_at = ?2 WHERE code_hash = ?3 AND device_hash = ?4 AND player_id IS NULL AND expires_at > ?2
         AND EXISTS (SELECT 1 FROM discord_links WHERE discord_id = ?5 AND player_id = ?1)`,
    )
    .bind(String(what.player), nowS, await deviceHashOf(subtle, code), await deviceHashOf(subtle, body.device), String(what.discord), `${DISCORD_APPROVER}${what.discord}`)
    .run();
  if (!approved?.meta?.changes) return { error: 'discord-failed' };
  const opened = await devicePoll(ctx, body);
  // the link went between the approval and the session: the code is spent, and the trip came to nothing
  return opened.error === 'device-gone' ? { error: 'discord-failed' } : opened;
}

/**
 * The end of a link: the signed-in account shows the ticket its trip came back with. A ticket is for the account
 * that began the trip and no other. Answers the link as `discordLinkOf` does, or `discord-taken` for a Discord
 * account another player holds. @param {any} ctx @param {any} env @param {any} player @param {{ ticket?: unknown }} body
 * @param {(url: string, init?: any) => Promise<any>} [fetchFn]
 */
export async function discordLinkFinish(ctx, env, player, body, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  if (!discordLinkOn(env)) return { error: 'discord-off' };
  if (!player?.password) return { error: 'not-registered' };
  const what = await readTicket(ctx, env, body?.ticket);
  if (!what || what.kind !== 'link' || what.player !== player.id || !SNOWFLAKE_RE.test(String(what.discord))) return { error: 'discord-failed' };
  const user = { id: String(what.discord), name: String(what.name ?? '').slice(0, 64) };
  const { db, nowS } = ctx;
  const was = await db.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').bind(player.id).first();
  // The account's old link goes only where the new one can stand: a Discord account another player holds moves nothing.
  await db.batch([
    db.prepare('DELETE FROM discord_links WHERE player_id = ?1 AND discord_id != ?2 AND NOT EXISTS (SELECT 1 FROM discord_links WHERE discord_id = ?2 AND player_id != ?1)').bind(player.id, user.id),
    db.prepare('INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING').bind(user.id, player.id, user.name, nowS),
    db.prepare('UPDATE discord_links SET discord_name = ?3 WHERE discord_id = ?1 AND player_id = ?2').bind(user.id, player.id, user.name),
  ]);
  if (!(await linkStands(db, user.id, player.id))) return { error: 'discord-taken' };
  if (was?.discord_id && was.discord_id !== user.id) await setLinkedRole(env, fetchFn, was.discord_id, false);
  await setLinkedRole(env, fetchFn, user.id, true);
  return discordLinkOf(ctx, env, player);
}

/** Unlink the signed-in account, and take the role back. @param {any} ctx @param {any} env @param {any} player @param {any} [fetchFn] */
export async function discordUnlink(ctx, env, player, fetchFn = (/** @type {string} */ url, /** @type {any} */ init) => globalThis.fetch(url, init)) {
  const row = await ctx.db.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').bind(player.id).first();
  if (!row) return { unlinked: 0 };
  await ctx.db.prepare('DELETE FROM discord_links WHERE player_id = ?').bind(player.id).run();
  await setLinkedRole(env, fetchFn, row.discord_id, false);
  return { unlinked: 1, name: displayName(player) };
}
