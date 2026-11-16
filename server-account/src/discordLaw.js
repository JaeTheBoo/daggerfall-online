// @ts-check
// Facts about Discord that the bot's deploy tool reads without loading the account service: the User-Agent Discord
// asks of every bot, what the moderators' case cards need in their channel, and the journal's channel's name.

/** The User-Agent Discord's API asks of every bot: a request without a valid one may be blocked. */
export const DISCORD_USER_AGENT = 'DiscordBot (https://github.com/Lattymoy/daggerfall-js-source, 1)';

/** What sendCard needs in the moderators' channel, as Discord's permission bits: to see it, post in it, and draw a
 *  card's embed (editing its own message needs nothing more). The deploy turns red on any missing. */
export const MOD_CHANNEL_NEEDS = Object.freeze([
  ['View Channel', 1n << 10n],
  ['Send Messages', 1n << 11n],
  ['Embed Links', 1n << 14n],
]);

/** The journal's channel's name when the service makes it. */
export const TERMINAL_CHANNEL_NAME = 'dfo-courier';

const SNOWFLAKE_RE = /^\d{5,25}$/;

/** A card's buttons: what each does, by its custom id's middle word. */
export const CARD_ACTS = Object.freeze({
  m30: Object.freeze({ label: 'Mute 30 min', minutes: 30 }),
  m1d: Object.freeze({ label: 'Mute 1 day', minutes: 24 * 60 }),
  m7d: Object.freeze({ label: 'Mute 7 days', minutes: 7 * 24 * 60 }),
  b30: Object.freeze({ label: 'Ban 30 days', days: 30 }),
  dis: Object.freeze({ label: 'Dismiss' }),
});

/** DISCORD_MODERATORS read: each Discord id's game handle, lowercased. @param {any} env @returns {Map<string, string>} */
export function discordModerators(env) {
  const out = new Map();
  for (const pair of String(env?.DISCORD_MODERATORS ?? '').split(',')) {
    const [id, handle] = pair.split(':').map((side) => side?.trim() ?? '');
    if (SNOWFLAKE_RE.test(id) && handle) out.set(id, handle.toLowerCase());
  }
  return out;
}

/** A length of mute in words. @param {number} minutes */
export const minutesWord = (minutes) =>
  minutes % 1440 === 0
    ? `${minutes / 1440} day${minutes === 1440 ? '' : 's'}`
    : minutes % 60 === 0
      ? `${minutes / 60} hour${minutes === 60 ? '' : 's'}`
      : `${minutes} min`;
