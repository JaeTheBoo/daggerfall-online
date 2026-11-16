// @ts-check
// Invites: which invite each new member used, found by comparing each invite's use count before and after the join.
// The counts are kept in the Gateway object's cache and read again from Discord on a join.

import { embed, optionOf, postTo, privateReply, userLabel } from './botKit.js';

/** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId */
async function readInvites(ctx, guildId) {
  const answer = await ctx.rest.get(`/guilds/${guildId}/invites`);
  if (!answer.ok) return null;
  return (answer.json ?? []).map((/** @type {any} */ invite) => ({
    code: String(invite.code),
    uses: Number(invite.uses ?? 0),
    inviterId: String(invite.inviter?.id ?? ''),
  }));
}

/** @param {import('./botKit.js').BotCtx} ctx @param {any} data */
async function refresh(ctx, data) {
  const guildId = String(data.guild_id ?? data.id);
  const list = await readInvites(ctx, guildId);
  if (list) ctx.cache?.putInvites(guildId, list);
}

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  GUILD_CREATE: refresh,
  INVITE_CREATE: refresh,
  INVITE_DELETE: refresh,
  async GUILD_MEMBER_ADD(ctx, data, config) {
    const guildId = String(data.guild_id);
    const before = ctx.cache?.invites(guildId) ?? new Map();
    const now = await readInvites(ctx, guildId);
    if (!now) return;
    ctx.cache?.putInvites(guildId, now);
    const used = now.find((/** @type {any} */ invite) => invite.uses > (before.get(invite.code)?.uses ?? 0));
    if (!used) return;
    await ctx.db
      .prepare(
        'INSERT OR REPLACE INTO invite_joins (guild_id, user_id, inviter_id, code, joined_at) VALUES (?, ?, ?, ?, ?)',
      )
      .bind(guildId, String(data.user.id), used.inviterId, used.code, Math.floor(ctx.now() / 1000))
      .run();
    await postTo(ctx.rest, config.channel, {
      embeds: [
        embed({
          title: 'Joined by invite',
          description: `${userLabel(data.user)} used ${used.code}${used.inviterId ? `, made by <@${used.inviterId}>` : ''}.`,
          color: 0x2c7341,
        }),
      ],
    });
  },
};

/** @param {import('./botKit.js').BotCtx} ctx @param {any} interaction */
async function onCommand(ctx, interaction) {
  const userId = String(optionOf(interaction, 'member') ?? interaction.member?.user?.id ?? '');
  const row = await ctx.db
    .prepare('SELECT COUNT(*) AS n FROM invite_joins WHERE guild_id = ? AND inviter_id = ?')
    .bind(String(interaction.guild_id), userId)
    .first();
  const count = Number(row?.n ?? 0);
  return privateReply(`<@${userId}> has brought ${count} member${count === 1 ? '' : 's'}.`);
}

/** @type {import('./botRegistry.js').ServerModule} */
export const invitesModule = {
  id: 'invites',
  commands: [
    {
      name: 'invites',
      description: 'How many members someone has brought',
      type: 1,
      contexts: [0],
      options: [{ type: 6, name: 'member', description: 'Whose', required: false }],
    },
  ],
  command: onCommand,
  events,
  views: {
    async top(ctx, guildId) {
      const rows = await ctx.db
        .prepare(
          "SELECT inviter_id, COUNT(*) AS n FROM invite_joins WHERE guild_id = ? AND inviter_id != '' GROUP BY inviter_id ORDER BY n DESC LIMIT 50",
        )
        .bind(guildId)
        .all();
      return {
        rows: (rows.results ?? []).map((/** @type {any} */ row) => ({
          inviter: String(row.inviter_id),
          joins: Number(row.n),
        })),
      };
    },
  },
};
