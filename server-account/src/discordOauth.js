// @ts-check
// Linking Discord with Discord's own sign-in through the bot, from the launcher. The account proves its password first,
// as on the website (discordSite.js): a link is a way in. The service seals the account into a short-lived state; the
// bot signs the person in with Discord and, once they confirm, hands back the state and Discord's token. The service
// asks Discord itself whose token it is, so neither the bot nor the browser names the Discord user. A state links once
// (its row is spent), only while the session that began it lives, and only the bot, through its binding, can peek at
// it or finish it.

import { openWith, sealWith } from './sealed.js';
import { oauthLinkOn } from './siteSwitches.js';
import { keepLink } from './discordSite.js';
import { accountKind, displayName } from './accounts.js';
import { isBanned } from './sanctions.js';
import { passwordRefused } from './passwordProof.js';
import { DISCORD_API, DISCORD_POST_MS, DISCORD_USER_AGENT } from './pdaDiscordApi.js';

/** How long a link started in the game stays good. */
export const LINK_STATE_TTL_S = 600;
const NONCE_BYTES = 18;
const SALT = 'dfo-discord-link';
const KIND = 'link1';
const STATE_RE = /^[A-Za-z0-9_-]{40,600}$/;

/** @param {any} env */
const secretOf = (env) => String(env?.IDENTITY_PRIVATE_KEY ?? '');

/**
 * POST /v1/discord/link/bot: the address that links this account to whoever signs in to Discord there, once the
 * account has proved its password. Refused: `discord-needs-account`, `banned`, `discord-sign-in-off`, `rate`, `bad-login`.
 * `ctx.sessionId` is the asking session's: the start is good only while it lives.
 * @param {{ db: any, subtle: SubtleCrypto, rand: (b: Uint8Array) => Uint8Array, nowS: number, sessionId?: string|null }} ctx @param {any} env
 * @param {any} player @param {{ password?: unknown }} [body]
 */
export async function startOauthLink(ctx, env, player, body = {}) {
  if (accountKind(player) !== 'linked' || !player?.password || !ctx.sessionId) return { error: 'discord-needs-account' };
  if (isBanned(player, ctx.nowS)) return { error: 'banned' };
  if (!oauthLinkOn(env)) return { error: 'discord-sign-in-off' };
  const refused = await passwordRefused(ctx, player, body?.password);
  if (refused) return { error: refused };
  const expiresAt = ctx.nowS + LINK_STATE_TTL_S;
  const bytes = new Uint8Array(NONCE_BYTES);
  ctx.rand(bytes);
  const nonce = [...bytes].map((b) => b.toString(16).padStart(2, '0')).join('');
  // one live start an account: a new one ends the last, and the stale ones of every account go with it
  await ctx.db.batch([
    ctx.db.prepare('DELETE FROM discord_oauth_links WHERE player_id = ?1 OR expires_at < ?2').bind(player.id, ctx.nowS),
    ctx.db
      .prepare('INSERT INTO discord_oauth_links (nonce, player_id, session_id, expires_at) VALUES (?1, ?2, ?3, ?4)')
      .bind(nonce, player.id, ctx.sessionId, expiresAt),
  ]);
  const state = await sealWith(secretOf(env), SALT, KIND, { p: player.id, x: expiresAt, n: nonce }, ctx);
  return { url: `${env.BOT_URL}/v1/link/discord?state=${state}`, expiresAt };
}

/** A start's row still stands for its account, and the session that began it still lives. */
const SESSION_LIVES = 'EXISTS (SELECT 1 FROM sessions s WHERE s.id = discord_oauth_links.session_id AND s.player_id = discord_oauth_links.player_id)';

/** The claims a state carries, when it is this service's, unexpired, still unspent, and its session lives.
 *  @param {any} ctx @param {any} env @param {unknown} state */
async function claimsOf(ctx, env, state) {
  if (typeof state !== 'string' || !STATE_RE.test(state) || !secretOf(env)) return null;
  const claims = /** @type {any} */ (await openWith(secretOf(env), SALT, KIND, state, ctx));
  if (!claims || Number(claims.x) < ctx.nowS || typeof claims.n !== 'string') return null;
  const live = await ctx.db
    .prepare(`SELECT 1 AS live FROM discord_oauth_links WHERE nonce = ?1 AND player_id = ?2 AND expires_at >= ?3 AND ${SESSION_LIVES}`)
    .bind(claims.n, String(claims.p), ctx.nowS)
    .first();
  return live ? claims : null;
}

/** The account a live state names, and the state's claims, or null. @param {any} ctx @param {any} env @param {unknown} state */
async function playerOfState(ctx, env, state) {
  const claims = await claimsOf(ctx, env, state);
  if (!claims) return null;
  const player = await ctx.db.prepare('SELECT * FROM players WHERE id = ?1').bind(String(claims.p)).first();
  return player && accountKind(player) === 'linked' ? { player, claims } : null;
}

/** POST /v1/discord/link/peek: the name of the account a state would link, for the bot's confirm page. @param {any} ctx @param {any} env @param {unknown} state */
export async function peekOauthLink(ctx, env, state) {
  const found = await playerOfState(ctx, env, state);
  return found ? { name: displayName(found.player) } : { error: 'state' };
}

/**
 * POST /v1/discord/link/finish: link the account the state names to the Discord user the token belongs to, asking
 * Discord whose it is.
 * @param {any} ctx @param {any} env @param {unknown} state @param {unknown} accessToken
 * @param {(url: string, init: any) => Promise<Response>} fetchFn
 */
export async function finishOauthLink(ctx, env, state, accessToken, fetchFn) {
  const found = await playerOfState(ctx, env, state);
  if (!found) return { error: 'state' };
  const { player, claims } = found;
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
  // spent here, once Discord has said whose token it is: of two finishes with one state, one links, and only while
  // the session that began it still lives
  const spent = await ctx.db
    .prepare(`DELETE FROM discord_oauth_links WHERE nonce = ?1 AND ${SESSION_LIVES} RETURNING nonce`)
    .bind(claims.n)
    .first();
  if (!spent) return { error: 'state' };
  const done = await keepLink(ctx, env, player, user, fetchFn);
  if ('error' in done) return done;
  return { ok: true, name: done.name, account: displayName(player) };
}
