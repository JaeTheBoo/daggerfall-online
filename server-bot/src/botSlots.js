// @ts-check
// The values a message's placeholders are filled with: the member and the server; their game character and rank when
// they linked their account and show their profile; and the address of their welcome card. The game is asked, and
// the card signed, only when the message names them.

import { defaults } from '../../src/bot/botConfigLaw.js';
import { WELCOME_SHAPE } from '../../src/bot/communityShape.js';
import { avatarUrl, fillSlots, serverIconUrl, slotsUsed } from '../../src/bot/messageLaw.js';
import { cardUrl } from './botCard.js';

/** What {rank} says for a member with no rank to show. */
export const NO_RANK = 'Unranked';
/** How long a member's game answer is trusted. */
export const GAME_KEEP_MS = 5 * 60_000;
/** The most game answers an isolate keeps. */
const GAMES_KEPT = 2000;
/** @type {Map<string, { at: number, game: { character: string, rank: string } | null }>} */
const games = new Map();
/** For tests: a fresh isolate. */
export const resetGames = () => games.clear();

/**
 * The placeholder values a message about one member fills in, as plain text: the message law escapes them.
 * @param {import('./botStore.js').Snapshot | null} snap @param {any} user
 * @returns {Record<string, string>}
 */
export const memberVars = (snap, user) => ({
  user: `<@${user?.id}>`,
  name: String(user?.global_name || user?.username || user?.id || 'Member'),
  server: snap?.name || 'the server',
  count: (snap?.memberCount ?? 0).toLocaleString('en'),
  avatar: avatarUrl(user),
  server_icon: serverIconUrl(snap?.guildId, snap?.icon),
});

/**
 * A member's game character and highest rank, from the account service, or null when they have none to show.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {string} userId
 */
export async function gameOf(ctx, guildId, userId) {
  const key = `${guildId}:${userId}`;
  const now = ctx.now();
  const kept = games.get(key);
  if (kept && now - kept.at < GAME_KEEP_MS) return kept.game;
  const base = String(ctx.env?.ACCOUNTS_URL ?? '').replace(/\/+$/, '');
  /** @type {{ character: string, rank: string } | null} */
  let game = null;
  if (typeof ctx.env?.ACCOUNTS?.fetch === 'function' && /^https:\/\//.test(base)) {
    try {
      const res = await ctx.env.ACCOUNTS.fetch(
        new Request(`${base}/v1/discord/member`, {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify({ guildId, discordId: userId }),
        }),
      );
      const body = res.ok ? await res.json() : null;
      if (body?.linked) game = { character: String(body.character ?? ''), rank: String(body.rank ?? '') };
    } catch (e) {
      ctx.log(`[bot] the account service did not answer for a member: ${/** @type {any} */ (e)?.message ?? e}`);
    }
  }
  if (games.size >= GAMES_KEPT) games.clear();
  games.set(key, { at: now, game });
  return game;
}

/**
 * The address of a member's welcome card, in the server's card settings: `given`, where the caller has just read or
 * saved them, else the module's settings as the context holds them.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} user @param {Record<string, string>} vars
 * @param {any} [given]
 */
async function welcomeCard(ctx, guildId, user, vars, given) {
  const saved = given ?? (await ctx.config(guildId, 'welcome'))?.config?.card;
  const card = { ...defaults(/** @type {any} */ (WELCOME_SHAPE.schema.card).fields), ...(saved ?? {}) };
  return cardUrl(ctx.env, {
    t: fillSlots(card.title, vars),
    n: vars.name,
    u: fillSlots(card.subtitle, vars),
    a: avatarUrl(user),
    c: card.accent,
    b: card.background,
  });
}

/**
 * Every value `message` names, for this member in this server, with `extra` (a level, say) over the member's own.
 * `card` is the welcome card's settings where the caller holds them fresh (the panel, which caches settings a while).
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} user @param {any} message
 * @param {Record<string, string>} [extra] @param {any} [card]
 * @returns {Promise<Record<string, string>>}
 */
export async function slotsFor(ctx, guildId, user, message, extra = {}, card = undefined) {
  const vars = { ...memberVars(await ctx.snapshot(guildId), user), ...extra };
  const used = slotsUsed(message);
  if (used.has('rank') || used.has('character')) {
    const game = await gameOf(ctx, guildId, String(user?.id ?? ''));
    vars.character = game?.character || vars.name;
    vars.rank = game?.rank || NO_RANK;
  }
  if (used.has('welcome_card')) vars.welcome_card = await welcomeCard(ctx, guildId, user, vars, card);
  return vars;
}
