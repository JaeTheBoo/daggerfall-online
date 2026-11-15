// @ts-check
// Tickets: a button opens a private channel that only the member, the staff roles and the bot can see. Closing it
// posts a transcript of its messages as a file in the log channel, then deletes the channel.

import {
  BOT_PREFIX,
  deferred,
  embed,
  fillTemplate,
  holds,
  optionOf,
  postTo,
  privateReply,
  subcommandOf,
  botUserId,
} from './botKit.js';

const BIT = Object.freeze({
  MANAGE_CHANNELS: 1n << 4n,
  VIEW: 1n << 10n,
  SEND: 1n << 11n,
  MANAGE_MESSAGES: 1n << 13n,
  EMBED: 1n << 14n,
  ATTACH: 1n << 15n,
  HISTORY: 1n << 16n,
});
const MEMBER_BITS = BIT.VIEW | BIT.SEND | BIT.ATTACH | BIT.HISTORY;
/** The most messages a transcript reads, newest first, before it stops. */
export const TRANSCRIPT_MAX = 1000;

/** The channel's overwrites: hidden from everyone, open to the member, staff and the bot. @param {string} guildId @param {string} userId @param {string[]} staff @param {string} botId */
export function ticketOverwrites(guildId, userId, staff, botId) {
  return [
    { id: guildId, type: 0, allow: '0', deny: String(BIT.VIEW) },
    { id: userId, type: 1, allow: String(MEMBER_BITS), deny: '0' },
    ...staff
      .filter(Boolean)
      .map((roleId) => ({ id: roleId, type: 0, allow: String(MEMBER_BITS | BIT.MANAGE_MESSAGES), deny: '0' })),
    ...(botId ? [{ id: botId, type: 1, allow: String(MEMBER_BITS | BIT.MANAGE_CHANNELS | BIT.EMBED), deny: '0' }] : []),
  ];
}

/** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} member @param {any} config */
async function openTicket(ctx, guildId, member, config) {
  const userId = String(member.user?.id ?? '');
  // The count and the claim are one statement, so a double press opens one ticket, not two.
  const row = await ctx.db
    .prepare(
      `INSERT INTO tickets (guild_id, channel_id, user_id, opened_at) SELECT ?, '', ?, ?
       WHERE (SELECT COUNT(*) FROM tickets WHERE guild_id = ? AND user_id = ? AND closed_at = 0) < ? RETURNING id`,
    )
    .bind(guildId, userId, Math.floor(ctx.now() / 1000), guildId, userId, config.maxOpen)
    .first();
  if (!row) return 'You have a ticket open already.';
  const botId = await botUserId(ctx.rest, String(ctx.env.DISCORD_BOT_TOKEN ?? ''));
  const made = await ctx.rest.post(
    `/guilds/${guildId}/channels`,
    {
      name: `ticket-${row.id}`,
      type: 0,
      ...(config.category ? { parent_id: config.category } : {}),
      permission_overwrites: ticketOverwrites(guildId, userId, config.staffRoles ?? [], botId),
    },
    { reason: `Ticket ${row.id}` },
  );
  if (!made.ok) {
    await ctx.db.prepare('DELETE FROM tickets WHERE id = ?').bind(row.id).run();
    return 'The bot could not make the ticket channel. It needs Manage Channels.';
  }
  const channelId = String(made.json.id);
  await ctx.db.prepare('UPDATE tickets SET channel_id = ? WHERE id = ?').bind(channelId, row.id).run();
  await postTo(ctx.rest, channelId, {
    content: fillTemplate(config.openText, { user: `<@${userId}>` }).slice(0, 2000),
    allowed_mentions: { users: [userId] },
    components: [
      { type: 1, components: [{ type: 2, style: 4, label: 'Close', custom_id: `${BOT_PREFIX}tickets:close` }] },
    ],
  });
  return `Your ticket is open: <#${channelId}>`;
}

/** A ticket's messages, oldest first, as text. @param {import('./botKit.js').BotCtx} ctx @param {string} channelId */
export async function transcript(ctx, channelId) {
  const all = [];
  let before = '';
  while (all.length < TRANSCRIPT_MAX) {
    const page = await ctx.rest.get(`/channels/${channelId}/messages`, {
      query: { limit: 100, ...(before ? { before } : {}) },
    });
    if (!page.ok || !(page.json ?? []).length) break;
    all.push(...page.json);
    before = String(page.json[page.json.length - 1].id);
    if (page.json.length < 100) break;
  }
  return all
    .reverse()
    .map((message) => {
      const files = (message.attachments ?? []).map((/** @type {any} */ file) => ` [${file.url}]`).join('');
      return `[${message.timestamp}] ${message.author?.global_name || message.author?.username || '?'}: ${message.content ?? ''}${files}`;
    })
    .join('\n');
}

/** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {string} channelId @param {any} member @param {any} config */
async function closeTicket(ctx, guildId, channelId, member, config) {
  const ticket = await ctx.db
    .prepare('SELECT * FROM tickets WHERE channel_id = ? AND guild_id = ? AND closed_at = 0')
    .bind(channelId, guildId)
    .first();
  if (!ticket) return 'This is not an open ticket.';
  const userId = String(member.user?.id ?? '');
  const roles = (member.roles ?? []).map(String);
  const staff =
    roles.some((/** @type {string} */ role) => (config.staffRoles ?? []).includes(role)) ||
    holds(member.permissions, BIT.MANAGE_CHANNELS);
  if (userId !== ticket.user_id && !staff) return 'Only the member who opened it, or staff, can close a ticket.';
  if (config.logChannel) {
    const form = new FormData();
    form.append(
      'payload_json',
      JSON.stringify({
        embeds: [
          embed({
            title: `Ticket ${ticket.id} closed`,
            description: `Opened by <@${ticket.user_id}>, closed by <@${userId}>.`,
          }),
        ],
        allowed_mentions: { parse: [] },
      }),
    );
    form.append(
      'files[0]',
      new Blob([await transcript(ctx, channelId)], { type: 'text/plain' }),
      `ticket-${ticket.id}.txt`,
    );
    await ctx.rest.call('POST', `/channels/${config.logChannel}/messages`, { form });
  }
  await ctx.db
    .prepare('UPDATE tickets SET closed_at = ?, closed_by = ? WHERE id = ?')
    .bind(Math.floor(ctx.now() / 1000), userId, ticket.id)
    .run();
  await ctx.rest.del(`/channels/${channelId}`, { reason: `Ticket ${ticket.id} closed` });
  return 'Closed.';
}

/** @param {import('./botKit.js').BotCtx} ctx @param {any} interaction @param {string[]} words @param {any} config */
async function onComponent(ctx, interaction, words, config) {
  const guildId = String(interaction.guild_id);
  if (words[0] === 'open')
    return deferred(ctx, interaction, async () => ({
      content: await openTicket(ctx, guildId, interaction.member, config),
    }));
  if (words[0] === 'close')
    return deferred(ctx, interaction, async () => ({
      content: await closeTicket(ctx, guildId, String(interaction.channel_id), interaction.member, config),
    }));
  return privateReply('That is not a ticket button.');
}

/** /ticket close, add or remove, inside a ticket. @param {import('./botKit.js').BotCtx} ctx @param {any} interaction @param {any} config */
async function onCommand(ctx, interaction, config) {
  const guildId = String(interaction.guild_id);
  const channelId = String(interaction.channel_id);
  const sub = subcommandOf(interaction);
  if (sub === 'close')
    return deferred(ctx, interaction, async () => ({
      content: await closeTicket(ctx, guildId, channelId, interaction.member, config),
    }));
  const ticket = await ctx.db
    .prepare('SELECT id FROM tickets WHERE channel_id = ? AND closed_at = 0')
    .bind(channelId)
    .first();
  if (!ticket) return privateReply('Use this inside an open ticket.');
  if (
    !holds(interaction.member?.permissions, BIT.MANAGE_CHANNELS) &&
    !(interaction.member?.roles ?? []).some((/** @type {string} */ role) => (config.staffRoles ?? []).includes(role))
  ) {
    return privateReply('Only staff can change who is in a ticket.');
  }
  const userId = String(optionOf(interaction, 'member') ?? '');
  const done =
    sub === 'add'
      ? await ctx.rest.put(`/channels/${channelId}/permissions/${userId}`, {
          type: 1,
          allow: String(MEMBER_BITS),
          deny: '0',
        })
      : await ctx.rest.del(`/channels/${channelId}/permissions/${userId}`);
  return privateReply(
    done.ok
      ? sub === 'add'
        ? `<@${userId}> can see this ticket now.`
        : `<@${userId}> can no longer see this ticket.`
      : 'The bot could not change that.',
  );
}

/** @type {import('./botRegistry.js').ServerModule} */
export const ticketsModule = {
  id: 'tickets',
  commands: [
    {
      name: 'ticket',
      description: 'Manage this ticket',
      type: 1,
      contexts: [0],
      options: [
        { type: 1, name: 'close', description: 'Close it' },
        {
          type: 1,
          name: 'add',
          description: 'Let a member see it',
          options: [{ type: 6, name: 'member', description: 'Who', required: true }],
        },
        {
          type: 1,
          name: 'remove',
          description: 'Take a member out of it',
          options: [{ type: 6, name: 'member', description: 'Who', required: true }],
        },
      ],
    },
  ],
  command: onCommand,
  component: onComponent,
  views: {
    async open(ctx, guildId) {
      const rows = await ctx.db
        .prepare('SELECT * FROM tickets WHERE guild_id = ? ORDER BY id DESC LIMIT 50')
        .bind(guildId)
        .all();
      return {
        rows: (rows.results ?? []).map((/** @type {any} */ row) => ({
          id: Number(row.id),
          user: String(row.user_id),
          state: row.closed_at ? 'Closed' : 'Open',
          when: Number(row.opened_at),
        })),
      };
    },
  },
  actions: {
    async post(ctx, guildId, input, actor, config) {
      if (!config.panelChannel) return { ok: false, message: 'Choose the channel for the button first.' };
      const posted = await postTo(ctx.rest, config.panelChannel, {
        embeds: [embed({ title: config.panelTitle, description: config.panelText })],
        components: [
          {
            type: 1,
            components: [{ type: 2, style: 1, label: 'Open a ticket', custom_id: `${BOT_PREFIX}tickets:open` }],
          },
        ],
      });
      return posted
        ? { ok: true, message: 'The button is posted.' }
        : { ok: false, message: 'The bot could not post in that channel.' };
    },
  },
};
