// @ts-check
// Welcome: a message when a member joins, a direct message, a goodbye, and roles on joining. Roles wait for a set
// delay, or for a member to pass Discord's rules screening, since Discord refuses roles to a member still pending.

import { messagePayload, payloadEmpty } from '../../src/bot/messageLaw.js';
import { directMessage, postTo } from './botKit.js';
import { slotsFor } from './botSlots.js';

/** The welcome rows the clock gives roles for, at most, a tick. */
export const GIVES_A_TICK = 50;

/**
 * One of the welcome's messages as Discord is sent it, for this member: with the values a join already filled for
 * both its messages, or filled for this one alone.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} user @param {any} message
 * @param {Record<string, string>} [vars]
 */
async function built(ctx, guildId, user, message, vars) {
  return messagePayload(message, vars ?? (await slotsFor(ctx, guildId, user, message)), ctx.now());
}

/** Give a member each of the roles. @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {string} userId @param {string[]} roleIds */
export async function giveRoles(ctx, guildId, userId, roleIds) {
  for (const roleId of roleIds.filter(Boolean)) {
    await ctx.rest.put(`/guilds/${guildId}/members/${userId}/roles/${roleId}`, undefined, { reason: 'Welcome roles' });
  }
}

/** @param {any} config @param {any} user */
const rolesFor = (config, user) => (user?.bot ? config.botRoles : config.joinRoles) ?? [];

/**
 * Post the welcome for one member: whether there was anything to post, and what Discord made of it (null if refused).
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} user @param {any} config
 * @param {Record<string, string>} [vars]
 */
async function welcome(ctx, guildId, user, config, vars) {
  const payload = await built(ctx, guildId, user, config.joinMessage, vars);
  if (payloadEmpty(payload)) return { empty: true, posted: null };
  const posted = await postTo(ctx.rest, config.joinChannel, {
    ...payload,
    allowed_mentions: config.joinPing ? { users: [String(user.id)] } : { parse: [] },
  });
  return { empty: false, posted };
}

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async GUILD_MEMBER_ADD(ctx, data, config) {
    const guildId = String(data.guild_id);
    const user = data.user;
    // one fill for both messages: one snapshot read, and one ask of the game when either names it
    const vars = await slotsFor(
      ctx,
      guildId,
      user,
      user.bot ? config.joinMessage : [config.joinMessage, config.dmMessage],
    );
    await welcome(ctx, guildId, user, config, vars);
    if (!user.bot) {
      const payload = await built(ctx, guildId, user, config.dmMessage, vars);
      if (!payloadEmpty(payload)) await directMessage(ctx.rest, String(user.id), payload);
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
    const payload = await built(ctx, guildId, data.user, config.leaveMessage);
    if (!payloadEmpty(payload)) await postTo(ctx.rest, config.leaveChannel, payload);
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
      const user = { id: actor.id, global_name: actor.name, avatar: actor.avatar ?? null };
      const { empty, posted } = await welcome(ctx, guildId, user, { ...config, joinPing: false });
      if (empty) return { ok: false, message: 'The welcome message is empty.' };
      return posted
        ? { ok: true, message: 'A test welcome was posted.' }
        : { ok: false, message: 'The bot could not post in that channel.' };
    },
  },
};
