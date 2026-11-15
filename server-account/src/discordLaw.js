// @ts-check
// Two facts about Discord that the bot's deploy tool reads without loading the account service: the User-Agent
// Discord asks of every bot, and what the moderators' case cards need in their channel.

/** The User-Agent Discord's API asks of every bot: a request without a valid one may be blocked. */
export const DISCORD_USER_AGENT = 'DiscordBot (https://github.com/Lattymoy/daggerfall-js-source, 1)';

/** What sendCard needs in the moderators' channel, as Discord's permission bits: to see it, post in it, and draw a
 *  card's embed (editing its own message needs nothing more). The deploy turns red on any missing. */
export const MOD_CHANNEL_NEEDS = Object.freeze([
  ['View Channel', 1n << 10n],
  ['Send Messages', 1n << 11n],
  ['Embed Links', 1n << 14n],
]);
