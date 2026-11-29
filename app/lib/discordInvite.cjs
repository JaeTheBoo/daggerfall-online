// THE LAUNCHER'S DISCORD BUTTON opens the invite the account service names (DISCORD_INVITE_URL, read at
// /v1/discord/url), so a new invite reaches every installed launcher without a release. The service's answer must be a
// Discord invite before the shell opens it: the shell opens what it is given, and a link is never a free URL. A service
// that is down, slow or answers anything else opens the invite built into this release instead.
//
// Pure, no Electron: app/main.cjs passes net.fetch in.
'use strict';

/** The account service, as the game's own client names it (src/net/accountClient.js DEFAULT_ACCOUNT_SERVICE). */
const ACCOUNT_SERVICE = 'https://daggerfall-accounts.mackcothran.workers.dev';
/** The service's read of the invite (server-account/src/discordLink.js DISCORD_URL_PATH). */
const DISCORD_URL_ROUTE = `${ACCOUNT_SERVICE}/v1/discord/url`;
/** The only addresses the button opens: a Discord invite, on either of Discord's own invite hosts. */
const DISCORD_INVITE_SHAPE = /^https:\/\/(?:discord\.com\/invite|discord\.gg)\/[\w-]{1,64}$/;
/** How long a click waits for the service before it opens the built-in invite. */
const DISCORD_ASK_TIMEOUT_MS = 3000;

/**
 * The invite the Discord button opens: the service's, or `builtInInvite` when the service gives no Discord invite in time.
 * @param {(url: string, init: { signal: AbortSignal }) => Promise<Response>} fetchFromService  Electron's net.fetch, or a test's stand-in
 * @param {string} builtInInvite  the invite this release carries (LAUNCHER_LINKS.discord)
 * @returns {Promise<string>}
 */
async function liveDiscordInvite(fetchFromService, builtInInvite) {
  try {
    const response = await fetchFromService(DISCORD_URL_ROUTE, { signal: AbortSignal.timeout(DISCORD_ASK_TIMEOUT_MS) });
    if (!response.ok) return builtInInvite;
    const answer = await response.json();
    const invite = answer?.url;
    return typeof invite === 'string' && DISCORD_INVITE_SHAPE.test(invite) ? invite : builtInInvite;
  } catch {
    return builtInInvite;
  }
}

module.exports = { liveDiscordInvite, ACCOUNT_SERVICE, DISCORD_URL_ROUTE, DISCORD_INVITE_SHAPE, DISCORD_ASK_TIMEOUT_MS };
