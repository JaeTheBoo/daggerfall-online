// @ts-check
// Logs: what happened in the server, posted to the channels the settings name. Edits and deletions show the words the
// message had, from the Gateway's cache (`previous` on the event); a message the bot never saw is said to be unseen.

import { embed, escapeText, postTo, snowflakeTime, durationWords, userLabel } from './botKit.js';

const COLOR = Object.freeze({ edit: 0xd9a33c, gone: 0xb91309, join: 0x2c7341, leave: 0x6b7280, change: 0x4e7f72 });
/** How much of a message a log line shows. */
export const QUOTE_MAX = 1000;

/** @param {string} text */
const quote = (text) => (text ? escapeText(text).slice(0, QUOTE_MAX) : '*(no words)*');
/** @param {string} guildId @param {string} channelId @param {string} messageId */
const jump = (guildId, channelId, messageId) => `https://discord.com/channels/${guildId}/${channelId}/${messageId}`;
/** @param {any} config @param {string} channelId */
const ignored = (config, channelId) => (config?.ignoreChannels ?? []).includes(channelId);

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async MESSAGE_UPDATE(ctx, data, config) {
    const before = data.previous;
    if (!before || typeof data.content !== 'string' || before.content === data.content) return;
    if (ignored(config, before.channelId) || (config.ignoreBots && data.author?.bot)) return;
    await postTo(ctx.rest, config.messageChannel, {
      embeds: [
        embed({
          title: 'Message edited',
          color: COLOR.edit,
          description: `By ${escapeText(before.author)} (${before.authorId}) in <#${before.channelId}>. [Jump](${jump(before.guildId, before.channelId, before.id)})`,
          fields: [
            { name: 'Before', value: quote(before.content) },
            { name: 'After', value: quote(data.content) },
          ],
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async MESSAGE_DELETE(ctx, data, config) {
    if (ignored(config, String(data.channel_id))) return;
    const before = data.previous;
    await postTo(ctx.rest, config.messageChannel, {
      embeds: [
        embed({
          title: 'Message deleted',
          color: COLOR.gone,
          description: before
            ? `By ${escapeText(before.author)} (${before.authorId}) in <#${before.channelId}>.`
            : `In <#${data.channel_id}>. The bot did not see this message, so its words are unknown.`,
          fields: before
            ? [
                { name: 'Words', value: quote(before.content) },
                ...(before.files.length ? [{ name: 'Files', value: before.files.join('\n').slice(0, QUOTE_MAX) }] : []),
              ]
            : [],
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async MESSAGE_DELETE_BULK(ctx, data, config) {
    if (ignored(config, String(data.channel_id))) return;
    const seen = /** @type {any[]} */ (data.previous ?? []);
    const lines = seen
      .slice(0, 10)
      .map((message) => `**${escapeText(message.author)}**: ${quote(message.content).slice(0, 150)}`);
    if (seen.length > 10) lines.push(`and ${seen.length - 10} more`);
    await postTo(ctx.rest, config.messageChannel, {
      embeds: [
        embed({
          title: `${data.ids.length} messages deleted at once`,
          color: COLOR.gone,
          description: `In <#${data.channel_id}>.${lines.length ? `\n\n${lines.join('\n')}` : ''}`,
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async GUILD_MEMBER_ADD(ctx, data, config) {
    const ageMs = ctx.now() - snowflakeTime(String(data.user.id));
    await postTo(ctx.rest, config.memberChannel, {
      embeds: [
        embed({
          title: data.user.bot ? 'Bot added' : 'Member joined',
          color: COLOR.join,
          description: userLabel(data.user),
          fields: [{ name: 'Account age', value: durationWords(ageMs / 1000) }],
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async GUILD_MEMBER_REMOVE(ctx, data, config) {
    const roles = /** @type {string[]} */ (data.previous?.roles ?? []);
    await postTo(ctx.rest, config.memberChannel, {
      embeds: [
        embed({
          title: 'Member left',
          color: COLOR.leave,
          description: userLabel(data.user),
          fields: roles.length ? [{ name: 'Roles', value: roles.map((id) => `<@&${id}>`).join(' ') }] : [],
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async GUILD_MEMBER_UPDATE(ctx, data, config) {
    const before = data.previous;
    if (!before) return;
    const nick = String(data.nick ?? '');
    const roles = (data.roles ?? []).map(String);
    const added = roles.filter((/** @type {string} */ id) => !before.roles.includes(id));
    const removed = before.roles.filter((/** @type {string} */ id) => !roles.includes(id));
    const fields = [];
    if (before.nick !== nick)
      fields.push({ name: 'Nickname', value: `${escapeText(before.nick || 'none')} to ${escapeText(nick || 'none')}` });
    if (added.length)
      fields.push({ name: 'Roles given', value: added.map((/** @type {string} */ id) => `<@&${id}>`).join(' ') });
    if (removed.length)
      fields.push({ name: 'Roles taken', value: removed.map((/** @type {string} */ id) => `<@&${id}>`).join(' ') });
    if (!fields.length) return;
    await postTo(ctx.rest, config.memberChannel, {
      embeds: [
        embed({
          title: 'Member changed',
          color: COLOR.change,
          description: userLabel(data.user),
          fields,
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async VOICE_STATE_UPDATE(ctx, data, config) {
    const from = data.previous?.channelId ?? '';
    const to = data.channel_id ? String(data.channel_id) : '';
    if (from === to) return;
    const who = data.member?.user ? userLabel(data.member.user) : `<@${data.user_id}>`;
    const description = !from
      ? `${who} joined <#${to}>.`
      : !to
        ? `${who} left <#${from}>.`
        : `${who} moved from <#${from}> to <#${to}>.`;
    await postTo(ctx.rest, config.voiceChannel, {
      embeds: [embed({ title: 'Voice', color: to ? COLOR.join : COLOR.leave, description, timestamp: ctx.now() })],
    });
  },
  async GUILD_BAN_ADD(ctx, data, config) {
    await postTo(ctx.rest, config.serverChannel, {
      embeds: [
        embed({ title: 'Member banned', color: COLOR.gone, description: userLabel(data.user), timestamp: ctx.now() }),
      ],
    });
  },
  async GUILD_BAN_REMOVE(ctx, data, config) {
    await postTo(ctx.rest, config.serverChannel, {
      embeds: [
        embed({ title: 'Member unbanned', color: COLOR.join, description: userLabel(data.user), timestamp: ctx.now() }),
      ],
    });
  },
  async CHANNEL_CREATE(ctx, data, config) {
    await postTo(ctx.rest, config.serverChannel, {
      embeds: [
        embed({
          title: 'Channel made',
          color: COLOR.join,
          description: `<#${data.id}> (${escapeText(String(data.name ?? ''))})`,
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async CHANNEL_DELETE(ctx, data, config) {
    await postTo(ctx.rest, config.serverChannel, {
      embeds: [
        embed({
          title: 'Channel deleted',
          color: COLOR.gone,
          description: `#${escapeText(String(data.name ?? ''))} (${data.id})`,
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async GUILD_ROLE_CREATE(ctx, data, config) {
    await postTo(ctx.rest, config.serverChannel, {
      embeds: [
        embed({
          title: 'Role made',
          color: COLOR.join,
          description: `<@&${data.role?.id}> (${escapeText(String(data.role?.name ?? ''))})`,
          timestamp: ctx.now(),
        }),
      ],
    });
  },
  async GUILD_ROLE_DELETE(ctx, data, config) {
    await postTo(ctx.rest, config.serverChannel, {
      embeds: [
        embed({ title: 'Role deleted', color: COLOR.gone, description: `Role ${data.role_id}`, timestamp: ctx.now() }),
      ],
    });
  },
};

/** @type {import('./botRegistry.js').ServerModule} */
export const logsModule = { id: 'logs', events };
