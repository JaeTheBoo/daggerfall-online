// THE ONE DISCORD LINK. Every Discord link a player sees goes through this service: the site's plaque, the Terms and
// Privacy contacts, and the launcher's button. Each one points here, and this answers with DISCORD_INVITE_URL (the
// setting the frozen player's Staff tab reads too, staffFreeze.js discordInvite). So a new invite is one setting on this
// Worker, live within seconds, with no site deploy and no launcher release.
//
// It is answered before the maintenance hold and before any credential: a player who needs the Discord most is often a
// player the game cannot serve.

import { discordInvite } from './staffFreeze.js';

/** The link the site and the legal pages point at: a redirect to the invite. */
export const DISCORD_LINK_PATH = '/v1/discord';
/** The launcher's read of the same invite, as JSON, so it can check the address before the shell opens it. */
export const DISCORD_URL_PATH = '/v1/discord/url';

/**
 * A redirect for the link, `{ url }` for the launcher's read, `{ error }` with no invite set, null for another path.
 * @param {string} path  the request's path
 * @param {string} method  the request's method
 * @param {any} env  the Worker's settings
 * @param {string} origin  the CORS origin every answer of this service carries
 * @returns {Response|null}
 */
export function discordLinkAnswer(path, method, env, origin) {
  if (path !== DISCORD_LINK_PATH && path !== DISCORD_URL_PATH) return null;
  const headers = { 'access-control-allow-origin': origin, 'cache-control': 'no-store' };
  if (method !== 'GET' && method !== 'HEAD') return Response.json({ error: 'method' }, { status: 405, headers });
  const invite = discordInvite(env);
  if (!invite) return Response.json({ error: 'no-invite' }, { status: 404, headers });
  if (path === DISCORD_URL_PATH) return Response.json({ url: invite }, { headers });
  return new Response(null, { status: 302, headers: { ...headers, location: invite } });
}
