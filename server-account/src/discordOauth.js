// @ts-check
// Linking Discord with Discord's own sign-in, from the game, the launcher or the website. The service seals the
// account into a short-lived state; the bot signs the person in with Discord and, once they confirm, hands back the
// state and Discord's token. The service asks Discord itself whose token it is, so neither the bot nor the browser
// names the Discord user, and only the account that asked can be linked.

import { openWith, sealWith } from './sealed.js';
import { writeLink } from './pdaLink.js';
import { accountKind, displayName } from './accounts.js';
import { isBanned } from './sanctions.js';
import { DISCORD_API, DISCORD_POST_MS, DISCORD_USER_AGENT } from './pdaDiscordApi.js';

/** How long a link started in the game stays good. */
export const LINK_STATE_TTL_S = 600;
const SALT = 'dfo-discord-link';
const KIND = 'link1';
const STATE_RE = /^[A-Za-z0-9_-]{40,600}$/;

/** @param {any} env */
const secretOf = (env) => String(env?.IDENTITY_PRIVATE_KEY ?? '');
/** @param {any} env */
export const oauthLinkOn = (env) => secretOf(env).length > 0 && /^https:\/\/[^\s/]+$/.test(String(env?.BOT_URL ?? ''));

/**
 * POST /v1/discord/link/start: the address that links this account to whoever signs in to Discord there.
 * @param {{ db: any, subtle: SubtleCrypto, rand: (b: Uint8Array) => Uint8Array, nowS: number }} ctx @param {any} env
 * @param {any} player
 */
export async function startOauthLink(ctx, env, player) {
  if (accountKind(player) !== 'linked') return { error: 'guest' };
  if (isBanned(player, ctx.nowS)) return { error: 'banned' };
  if (!oauthLinkOn(env)) return { error: 'off' };
  const expiresAt = ctx.nowS + LINK_STATE_TTL_S;
  const state = await sealWith(secretOf(env), SALT, KIND, { p: player.id, x: expiresAt }, ctx);
  return { url: `${env.BOT_URL}/v1/link/discord?state=${state}`, expiresAt };
}

/** The account a state names, or null. @param {any} ctx @param {any} env @param {unknown} state */
async function playerOfState(ctx, env, state) {
  if (typeof state !== 'string' || !STATE_RE.test(state) || !secretOf(env)) return null;
  const claims = /** @type {any} */ (await openWith(secretOf(env), SALT, KIND, state, ctx));
  if (!claims || Number(claims.x) < ctx.nowS) return null;
  const player = await ctx.db.prepare('SELECT * FROM players WHERE id = ?1').bind(String(claims.p)).first();
  return player && accountKind(player) === 'linked' ? player : null;
}

/** POST /v1/discord/link/peek: the name of the account a state would link, for the bot's confirm page. @param {any} ctx @param {any} env @param {unknown} state */
export async function peekOauthLink(ctx, env, state) {
  const player = await playerOfState(ctx, env, state);
  return player ? { name: displayName(player) } : { error: 'state' };
}

/**
 * POST /v1/discord/link/finish: link the account the state names to the Discord user the token belongs to, asking
 * Discord whose it is.
 * @param {any} ctx @param {any} env @param {unknown} state @param {unknown} accessToken
 * @param {(url: string, init: any) => Promise<Response>} fetchFn
 */
export async function finishOauthLink(ctx, env, state, accessToken, fetchFn) {
  const player = await playerOfState(ctx, env, state);
  if (!player) return { error: 'state' };
  if (isBanned(player, ctx.nowS)) return { error: 'banned' };
  if (typeof accessToken !== 'string' || !/^[\w.-]{10,200}$/.test(accessToken)) return { error: 'token' };
  let user = null;
  try {
    const res = await fetchFn(`${DISCORD_API}/users/@me`, {
      headers: { authorization: `Bearer ${accessToken}`, 'user-agent': DISCORD_USER_AGENT },
      signal: AbortSignal.timeout(DISCORD_POST_MS),
    });
    user = res.ok ? await res.json() : null;
  } catch {
    user = null;
  }
  if (!user || !/^\d{5,25}$/.test(String(user.id ?? ''))) return { error: 'discord' };
  const done = await writeLink(ctx, player, user);
  return { ok: true, name: done.name, account: displayName(player) };
}
