// @ts-check
// Which game sessions carry a Discord role's staff power: only one a Discord sign-in opened (`sessions.via_discord`).

/**
 * Whether a Discord sign-in opened this game session, or a device such a session admitted (accounts.js openSession).
 * @param {{ via_discord?: unknown } | null | undefined} session the session row, as resolveSession answers it @returns {boolean}
 */
export const openedByDiscord = (session) => session?.via_discord === 1;

/**
 * The account a game request acts as. Live also signs in with a password, and the service renews a linked account's
 * word on its roles with the Discord token it keeps, so a session no Discord sign-in opened holds no Discord admin or
 * staff word (titles.js discordAdmin, holdsDiscordPosition): a password, a recovery code or a stolen session holds no
 * staff power. The tester title stays. Answers the account itself for a Discord session, else a copy.
 * @param {any} player the account the session belongs to
 * @param {{ via_discord?: unknown } | null | undefined} session the session the request came with @returns {any}
 */
export function actingAccount(player, session) {
  if (openedByDiscord(session)) return player;
  return { ...player, discord_admin: 0, discord_staff: '' };
}
