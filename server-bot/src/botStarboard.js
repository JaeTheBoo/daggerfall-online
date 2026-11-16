// @ts-check
// Starboard: a message with enough stars is shown again in the starboard channel, its count kept up to date, and taken
// down if it falls below. Discord's own reaction count is the source; the author's own star is left out unless the
// settings count it.

import { embed, emojiOf, escapeText, postTo } from './botKit.js';

/** @param {any} reacted @param {string} text */
const isStar = (reacted, text) => {
  const want = emojiOf(text);
  return !!want && (want.id ? String(reacted?.id) === want.id : reacted?.name === want.name);
};

/**
 * How many stars a message has, by the settings' rules.
 * @param {import('./botKit.js').BotCtx} ctx @param {any} message @param {any} config
 */
async function starsOf(ctx, message, config) {
  const reaction = (message.reactions ?? []).find((/** @type {any} */ candidate) =>
    isStar(candidate.emoji, config.emoji),
  );
  let count = Number(reaction?.count ?? 0);
  if (count && !config.selfStar) {
    const want = emojiOf(config.emoji);
    const key = encodeURIComponent(want?.id ? `${want.name}:${want.id}` : (want?.name ?? ''));
    const who = await ctx.rest.get(`/channels/${message.channel_id}/messages/${message.id}/reactions/${key}`, {
      query: { limit: 100 },
    });
    if (who.ok && (who.json ?? []).some((/** @type {any} */ user) => user.id === message.author?.id)) count--;
  }
  return count;
}

/** @param {any} message @param {number} stars @param {any} config @param {string} guildId */
function starPost(message, stars, config, guildId) {
  const image = (message.attachments ?? []).find((/** @type {any} */ file) =>
    /^image\//.test(String(file.content_type ?? '')),
  );
  return {
    content: `${config.emoji} **${stars}** in <#${message.channel_id}>`,
    embeds: [
      {
        ...embed({
          description: `${escapeText(String(message.content ?? '')).slice(0, 3500)}\n\n[Jump to it](https://discord.com/channels/${guildId}/${message.channel_id}/${message.id})`,
          footer: String(message.author?.global_name || message.author?.username || ''),
          color: 0xd9a33c,
          timestamp: Date.parse(message.timestamp) || undefined,
        }),
        ...(image ? { image: { url: image.url } } : {}),
      },
    ],
  };
}

/** @param {import('./botKit.js').BotCtx} ctx @param {any} data @param {any} config */
async function onReaction(ctx, data, config) {
  if (!config.channel || !isStar(data.emoji, config.emoji)) return;
  const channelId = String(data.channel_id);
  if (channelId === config.channel || (config.ignoreChannels ?? []).includes(channelId)) return;
  const guildId = String(data.guild_id);
  const read = await ctx.rest.get(`/channels/${channelId}/messages/${data.message_id}`);
  if (!read.ok) return;
  const message = read.json;
  const stars = await starsOf(ctx, message, config);
  const shown = await ctx.db
    .prepare('SELECT star_message_id FROM starboard_posts WHERE guild_id = ? AND message_id = ?')
    .bind(guildId, String(message.id))
    .first();
  if (stars < config.threshold) {
    if (shown) {
      await ctx.rest.del(`/channels/${config.channel}/messages/${shown.star_message_id}`);
      await ctx.db
        .prepare('DELETE FROM starboard_posts WHERE guild_id = ? AND message_id = ?')
        .bind(guildId, String(message.id))
        .run();
    }
    return;
  }
  const post = starPost(message, stars, config, guildId);
  if (shown) {
    const edited = await ctx.rest.patch(`/channels/${config.channel}/messages/${shown.star_message_id}`, post);
    if (edited.ok) {
      await ctx.db
        .prepare('UPDATE starboard_posts SET stars = ? WHERE guild_id = ? AND message_id = ?')
        .bind(stars, guildId, String(message.id))
        .run();
      return;
    }
  }
  const posted = await postTo(ctx.rest, config.channel, post);
  if (!posted) return;
  await ctx.db
    .prepare(
      'INSERT OR REPLACE INTO starboard_posts (guild_id, message_id, star_message_id, stars) VALUES (?, ?, ?, ?)',
    )
    .bind(guildId, String(message.id), String(posted.id), stars)
    .run();
}

/** @type {import('./botRegistry.js').ServerModule} */
export const starboardModule = {
  id: 'starboard',
  events: { MESSAGE_REACTION_ADD: onReaction, MESSAGE_REACTION_REMOVE: onReaction },
};
