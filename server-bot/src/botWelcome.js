// @ts-check
// Welcome: a message when a member joins, a direct message, a goodbye, and roles on joining. Roles wait for a set
// delay, or for a member to pass Discord's rules screening, since Discord refuses roles to a member still pending.

import { directMessage, escapeText, fillTemplate, postTo } from './botKit.js';

/** The welcome rows the clock gives roles for, at most, a tick. */
export const GIVES_A_TICK = 50;

/** The slots a template can use, for this member. @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} user */
async function slotsFor(ctx, guildId, user) {
  const snap = await ctx.snapshot(guildId);
  return {
    user: `<@${user.id}>`,
    name: escapeText(String(user.global_name || user.username || user.id)),
    server: escapeText(snap?.name ?? 'the server'),
    count: snap?.memberCount ?? 0,
  };
}

/** Give a member each of the roles. @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {string} userId @param {string[]} roleIds */
export async function giveRoles(ctx, guildId, userId, roleIds) {
  for (const roleId of roleIds.filter(Boolean)) {
    await ctx.rest.put(`/guilds/${guildId}/members/${userId}/roles/${roleId}`, undefined, { reason: 'Welcome roles' });
  }
}

/** @param {any} config @param {any} user */
const rolesFor = (config, user) => (user?.bot ? config.botRoles : config.joinRoles) ?? [];

/** Post the welcome for one member. @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} user @param {any} config */
async function welcome(ctx, guildId, user, config) {
  const slots = await slotsFor(ctx, guildId, user);
  if (config.joinMessage) {
    await postTo(ctx.rest, config.joinChannel, {
      content: fillTemplate(config.joinMessage, slots).slice(0, 2000),
      allowed_mentions: config.joinPing ? { users: [String(user.id)] } : { parse: [] },
    });
  }
}

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async GUILD_MEMBER_ADD(ctx, data, config) {
    const guildId = String(data.guild_id);
    const user = data.user;
    await welcome(ctx, guildId, user, config);
    if (config.dmMessage && !user.bot) {
      await directMessage(ctx.rest, String(user.id), {
        content: fillTemplate(config.dmMessage, await slotsFor(ctx, guildId, user)).slice(0, 2000),
      });
    }
    const roles = rolesFor(config, user);
    if (!roles.length) return;
    const nowS = Math.floor(ctx.now() / 1000);
    if (data.pending || config.delayMinutes > 0) {
      const due = data.pending ? -1 : nowS + config.delayMinutes * 60;
      await ctx.db
        .prepare('INSERT OR REPLACE INTO welcome_pending (guild_id, user_id, due_at) VALUES (?, ?, ?)')
        .bind(guildId, String(user.id), due)
        .run();
      return;
    }
    await giveRoles(ctx, guildId, String(user.id), roles);
  },
  async GUILD_MEMBER_UPDATE(ctx, data, config) {
    if (data.pending !== false || !data.user?.id) return;
    const guildId = String(data.guild_id);
    const userId = String(data.user.id);
    const waiting = await ctx.db
      .prepare('SELECT due_at FROM welcome_pending WHERE guild_id = ? AND user_id = ? AND due_at = -1')
      .bind(guildId, userId)
      .first();
    if (!waiting) return;
    if (config.delayMinutes > 0) {
      const due = Math.floor(ctx.now() / 1000) + config.delayMinutes * 60;
      await ctx.db
        .prepare('UPDATE welcome_pending SET due_at = ? WHERE guild_id = ? AND user_id = ?')
        .bind(due, guildId, userId)
        .run();
      return;
    }
    await ctx.db.prepare('DELETE FROM welcome_pending WHERE guild_id = ? AND user_id = ?').bind(guildId, userId).run();
    await giveRoles(ctx, guildId, userId, rolesFor(config, data.user));
  },
  async GUILD_MEMBER_REMOVE(ctx, data, config) {
    const guildId = String(data.guild_id);
    await ctx.db
      .prepare('DELETE FROM welcome_pending WHERE guild_id = ? AND user_id = ?')
      .bind(guildId, String(data.user.id))
      .run();
    if (config.leaveMessage) {
      await postTo(ctx.rest, config.leaveChannel, {
        content: fillTemplate(config.leaveMessage, await slotsFor(ctx, guildId, data.user)).slice(0, 2000),
      });
    }
  },
};

/** Give the roles whose delay is over. @param {import('./botKit.js').BotCtx} ctx */
async function minute(ctx) {
  const due = await ctx.db
    .prepare('SELECT guild_id, user_id FROM welcome_pending WHERE due_at > 0 AND due_at <= ? LIMIT ?')
    .bind(Math.floor(ctx.now() / 1000), GIVES_A_TICK)
    .all();
  for (const row of due.results ?? []) {
    const guildId = String(row.guild_id);
    const found = await ctx.config(guildId, 'welcome');
    await ctx.db
      .prepare('DELETE FROM welcome_pending WHERE guild_id = ? AND user_id = ?')
      .bind(guildId, row.user_id)
      .run();
    if (!found?.enabled) continue;
    const member = await ctx.rest.get(`/guilds/${guildId}/members/${row.user_id}`);
    if (!member.ok) continue;
    await giveRoles(ctx, guildId, String(row.user_id), rolesFor(found.config, member.json?.user));
  }
}

/** @type {import('./botRegistry.js').ServerModule} */
export const welcomeModule = {
  id: 'welcome',
  events,
  minute,
  actions: {
    async test(ctx, guildId, input, actor, config) {
      if (!config.joinChannel) return { ok: false, message: 'Choose a welcome channel first.' };
      await welcome(ctx, guildId, { id: actor.id, username: actor.name }, { ...config, joinPing: false });
      return { ok: true, message: 'A test welcome was posted.' };
    },
  },
};
