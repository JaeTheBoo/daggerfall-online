// @ts-check
// Levels: experience for messages and for time in voice, a level-up said where the settings say, role rewards, /rank
// and /leaderboard, and a public leaderboard the website reads. Each level needs 5L² + 50L + 100 more experience than
// the one before. A member earns from one message a cooldown, held in the Gateway object's memory so most messages
// cost no database read at all.

import { messagePayload, payloadEmpty } from '../../src/bot/messageLaw.js';
import { embed, escapeText, directMessage, optionOf, postTo, privateReply, publicReply } from './botKit.js';
import { slotsFor } from './botSlots.js';
import { ROLE_REFUSALS } from '../../src/bot/botAccessLaw.js';

/** The most minutes one stay in voice can earn: a member who idles all night earns a night's cap, not a fortune. */
export const VOICE_CAP_MIN = 360;
export const BOARD_PAGE = 25;

/** Experience from level `level` to the next. @param {number} level */
export const xpToNext = (level) => 5 * level * level + 50 * level + 100;

/** The level a total of experience reaches, and how far into the next. @param {number} total */
export function levelOf(total) {
  let level = 0;
  let left = Math.max(0, Math.floor(total));
  while (left >= xpToNext(level)) {
    left -= xpToNext(level);
    level++;
  }
  return { level, into: left, need: xpToNext(level) };
}

/**
 * The reward roles a member at `level` should hold and the ones to take.
 * @param {Array<{ level: number, role: string }>} rewards @param {number} level @param {boolean} keep
 */
export function rewardRoles(rewards, level, keep) {
  const earned = rewards.filter((reward) => reward.role && reward.level <= level).sort((a, b) => a.level - b.level);
  const hold = keep ? earned.map((reward) => reward.role) : earned.slice(-1).map((reward) => reward.role);
  const take = rewards.map((reward) => reward.role).filter((role) => role && !hold.includes(role));
  return { hold, take };
}

/** @param {number} into @param {number} need */
const bar = (into, need) => {
  const full = Math.round((10 * into) / Math.max(1, need));
  return `${'▰'.repeat(full)}${'▱'.repeat(10 - full)}`;
};

/**
 * Add experience and answer the member's row after it. A level reached is announced and rewarded once.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} user @param {number} amount
 * @param {any} config @param {{ messages?: number, voice?: number, channelId?: string, quiet?: boolean }} how
 */
export async function award(ctx, guildId, user, amount, config, how = {}) {
  const nowS = Math.floor(ctx.now() / 1000);
  const name = String(user.global_name || user.username || user.id).slice(0, 64);
  const row = await ctx.db
    .prepare(
      `INSERT INTO levels (guild_id, user_id, xp, level, messages, voice_minutes, last_at, name, avatar)
       VALUES (?, ?, MAX(0, ?), 0, ?, ?, ?, ?, ?)
       ON CONFLICT (guild_id, user_id) DO UPDATE SET xp = MAX(0, xp + ?), messages = messages + excluded.messages,
         voice_minutes = voice_minutes + excluded.voice_minutes, last_at = excluded.last_at, name = excluded.name,
         avatar = excluded.avatar
       RETURNING xp, level`,
    )
    .bind(
      guildId,
      String(user.id),
      Math.round(amount),
      how.messages ?? 0,
      how.voice ?? 0,
      nowS,
      name,
      String(user.avatar ?? ''),
      Math.round(amount),
    )
    .first();
  const reached = levelOf(Number(row?.xp ?? 0)).level;
  const told = Number(row?.level ?? 0);
  if (reached === told) return row;
  await ctx.db
    .prepare('UPDATE levels SET level = ? WHERE guild_id = ? AND user_id = ?')
    .bind(reached, guildId, String(user.id))
    .run();
  const { hold, take } = rewardRoles(config.rewards ?? [], reached, config.keepRewards !== false);
  for (const role of hold)
    await ctx.rest.put(`/guilds/${guildId}/members/${user.id}/roles/${role}`, undefined, {
      reason: `Level ${reached}`,
    });
  for (const role of take)
    await ctx.rest.del(`/guilds/${guildId}/members/${user.id}/roles/${role}`, { reason: `Level ${reached}` });
  if (reached > told && !how.quiet) {
    const vars = await slotsFor(ctx, guildId, user, config.levelMessage, { name, level: String(reached) });
    const payload = messagePayload(config.levelMessage, vars, ctx.now());
    // the member is pinged only where the server's setting says so
    const mentions = { users: config.levelUpPing === false ? [] : [String(user.id)] };
    if (payloadEmpty(payload)) return row;
    if (config.announce === 'dm') await directMessage(ctx.rest, String(user.id), payload);
    else if (config.announce === 'channel')
      await postTo(ctx.rest, config.announceChannel, { ...payload, allowed_mentions: mentions });
    else if (config.announce === 'same' && how.channelId)
      await postTo(ctx.rest, how.channelId, { ...payload, allowed_mentions: mentions });
  }
  return row;
}

/** A boost of the highest matching role, as a multiplier. @param {any} config @param {string[]} roles */
const boostOf = (config, roles) =>
  1 +
  Math.max(0, ...(config.boosts ?? []).filter((boost) => roles.includes(boost.role)).map((boost) => boost.percent)) /
    100;

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async MESSAGE_CREATE(ctx, data, config) {
    if (!data.guild_id || data.author?.bot || data.webhook_id || !data.member) return;
    const roles = (data.member.roles ?? []).map(String);
    if ((config.noXpChannels ?? []).includes(String(data.channel_id))) return;
    if (roles.some((/** @type {string} */ role) => (config.noXpRoles ?? []).includes(role))) return;
    const memory = ctx.memory ?? new Map();
    const key = `levels:${data.guild_id}:${data.author.id}`;
    const now = ctx.now();
    if (now - Number(memory.get(key) ?? 0) < config.cooldownSeconds * 1000) return;
    memory.set(key, now);
    const low = Math.min(config.xpMin, config.xpMax);
    const high = Math.max(config.xpMin, config.xpMax);
    const amount = Math.round((low + Math.floor(Math.random() * (high - low + 1))) * boostOf(config, roles));
    await award(ctx, String(data.guild_id), data.author, amount, config, {
      messages: 1,
      channelId: String(data.channel_id),
    });
  },
  async VOICE_STATE_UPDATE(ctx, data, config) {
    const before = data.previous;
    if (!before || !config.voiceXp || before.channelId === (data.channel_id ? String(data.channel_id) : '')) return;
    if (data.member?.user?.bot) return;
    const minutes = Math.min(VOICE_CAP_MIN, Math.floor((ctx.now() - before.since) / 60_000));
    if (minutes <= 0) return;
    const roles = (data.member?.roles ?? []).map(String);
    if (roles.some((/** @type {string} */ role) => (config.noXpRoles ?? []).includes(role))) return;
    const user = data.member?.user ?? { id: data.user_id };
    await award(ctx, String(data.guild_id), user, minutes * config.voiceXp * boostOf(config, roles), config, {
      voice: minutes,
    });
  },
};

/** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {number} offset @param {number} limit */
async function boardPage(ctx, guildId, offset, limit) {
  const page = await ctx.db
    .prepare(
      'SELECT user_id, name, avatar, xp, messages, voice_minutes FROM levels WHERE guild_id = ? AND xp > 0 ORDER BY xp DESC, user_id LIMIT ? OFFSET ?',
    )
    .bind(guildId, limit, offset)
    .all();
  return (page.results ?? []).map((/** @type {any} */ row, index) => ({
    rank: offset + index + 1,
    userId: String(row.user_id),
    name: String(row.name),
    avatar: row.avatar ? `https://cdn.discordapp.com/avatars/${row.user_id}/${row.avatar}.png?size=64` : '',
    level: levelOf(Number(row.xp)).level,
    xp: Number(row.xp),
    messages: Number(row.messages),
    voice: Number(row.voice_minutes),
  }));
}

/** @param {import('./botKit.js').BotCtx} ctx @param {any} interaction @param {any} config */
async function onCommand(ctx, interaction, config) {
  const guildId = String(interaction.guild_id);
  if (interaction.data?.name === 'leaderboard') {
    const rows = await boardPage(ctx, guildId, 0, 10);
    if (!rows.length) return privateReply('No one has earned experience yet.');
    const lines = rows.map((row) => `**${row.rank}.** ${escapeText(row.name)}: level ${row.level} (${row.xp} xp)`);
    const panel = String(ctx.env.PANEL_URL ?? '');
    const link = config.publicBoard && panel ? `\n[The whole leaderboard](${panel}#lb=${guildId})` : '';
    return publicReply({ embeds: [embed({ title: 'Leaderboard', description: `${lines.join('\n')}${link}` })] });
  }
  const userId = String(optionOf(interaction, 'member') ?? interaction.member?.user?.id ?? '');
  const row = await ctx.db
    .prepare('SELECT * FROM levels WHERE guild_id = ? AND user_id = ?')
    .bind(guildId, userId)
    .first();
  if (!row) return privateReply('No experience yet. Chat a little first.');
  const above = await ctx.db
    .prepare('SELECT COUNT(*) AS n FROM levels WHERE guild_id = ? AND xp > ?')
    .bind(guildId, row.xp)
    .first();
  const where = levelOf(Number(row.xp));
  return publicReply({
    embeds: [
      embed({
        title: `${row.name}: level ${where.level}`,
        description: `${bar(where.into, where.need)} ${where.into} / ${where.need} xp`,
        fields: [
          { name: 'Rank', value: `#${Number(above?.n ?? 0) + 1}`, inline: true },
          { name: 'Messages', value: String(row.messages), inline: true },
          { name: 'Voice', value: `${row.voice_minutes} min`, inline: true },
        ],
      }),
    ],
  });
}

/** The deepest the public leaderboard pages: past it, a page answers nothing. */
export const BOARD_OFFSET_MAX = 100_000;

/**
 * The public leaderboard the website shows, where the settings allow it: names, levels and experience, no ids.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {number} offset
 */
export async function publicBoard(ctx, guildId, offset) {
  const found = await ctx.config(guildId, 'levels');
  if (!found?.enabled || !found.config.publicBoard) return null;
  const snap = await ctx.snapshot(guildId);
  // Names and standing only: a public page carries no user id, and Discord's avatar addresses each hold one.
  const at = Number.isSafeInteger(offset) && offset > 0 ? Math.min(offset, BOARD_OFFSET_MAX) : 0;
  const rows = (await boardPage(ctx, guildId, at, 100)).map((row) => ({
    rank: row.rank,
    name: row.name,
    level: row.level,
    xp: row.xp,
  }));
  return {
    guild: {
      name: snap?.name ?? '',
      icon: snap?.icon ? `https://cdn.discordapp.com/icons/${guildId}/${snap.icon}.png?size=128` : '',
    },
    rows,
  };
}

/** @type {import('./botRegistry.js').ServerModule} */
export const levelsModule = {
  id: 'levels',
  commands: [
    {
      name: 'rank',
      description: "Your level, or a member's",
      type: 1,
      contexts: [0],
      options: [{ type: 6, name: 'member', description: 'Whose', required: false }],
    },
    { name: 'leaderboard', description: 'The top ten in this server', type: 1, contexts: [0] },
  ],
  command: onCommand,
  events,
  views: {
    async board(ctx, guildId, query) {
      const offset = Math.max(0, Number(query.get('offset')) || 0);
      const rows = await boardPage(ctx, guildId, offset, BOARD_PAGE);
      return {
        rows: rows.map((row) => ({
          rank: row.rank,
          name: `${row.name} (${row.userId})`,
          level: row.level,
          xp: row.xp,
          messages: row.messages,
          voice: row.voice,
        })),
        next: rows.length === BOARD_PAGE ? `offset=${offset + BOARD_PAGE}` : '',
      };
    },
  },
  actions: {
    async give(ctx, guildId, input, actor, config) {
      // a level reached here gives its reward roles, so the giver must be able to give them in Discord
      const amount = Number(input.amount);
      if (amount > 0) {
        const had = await ctx.db
          .prepare('SELECT xp FROM levels WHERE guild_id = ? AND user_id = ?')
          .bind(guildId, String(input.user))
          .first();
        const from = levelOf(Number(had?.xp ?? 0)).level;
        const to = levelOf(Number(had?.xp ?? 0) + amount).level;
        const roles = (config.rewards ?? [])
          .filter((reward) => reward.role && reward.level > from && reward.level <= to)
          .map((reward) => String(reward.role));
        const refused = !roles.length ? null : actor?.mayGive ? actor.mayGive(roles) : { why: 'permission' };
        if (refused)
          return {
            ok: false,
            message:
              `That reaches a reward role you cannot give. ${ROLE_REFUSALS[/** @type {keyof typeof ROLE_REFUSALS} */ (refused.why)] ?? ''}`.trim(),
          };
      }
      const user = await ctx.rest.get(`/users/${input.user}`);
      const row = await award(ctx, guildId, user.ok ? user.json : { id: input.user }, Number(input.amount), config, {
        quiet: true,
      });
      return { ok: true, message: `They now have ${row?.xp ?? 0} experience.` };
    },
    async reset(ctx, guildId, input, actor, config) {
      await ctx.db
        .prepare('DELETE FROM levels WHERE guild_id = ? AND user_id = ?')
        .bind(guildId, String(input.user))
        .run();
      const { take } = rewardRoles(config.rewards ?? [], 0, true);
      for (const role of take)
        await ctx.rest.del(`/guilds/${guildId}/members/${input.user}/roles/${role}`, { reason: 'Levels reset' });
      return { ok: true, message: 'Their experience and rewards are gone.' };
    },
  },
};
