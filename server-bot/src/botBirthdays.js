// @ts-check
// Birthdays: members set the day; on it, at the settings' hour in UTC, the bot wishes them well and gives the day's
// role, which it takes back the day after. A birthday on 29 February is kept on the 28th in other years.

import { messagePayload, payloadEmpty } from '../../src/bot/messageLaw.js';
import { optionOf, postTo, privateReply, subcommandOf } from './botKit.js';
import { slotsFor } from './botSlots.js';

const DAYS_IN = [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
/** @param {number} year */
const leap = (year) => (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;

/** The day as a number, YYYYMMDD. @param {Date} date */
export const dayNumber = (date) => date.getUTCFullYear() * 10_000 + (date.getUTCMonth() + 1) * 100 + date.getUTCDate();

/** The birthdays kept on this day, as month and day pairs to look for. @param {Date} date */
export function birthdaysOn(date) {
  const month = date.getUTCMonth() + 1;
  const day = date.getUTCDate();
  const out = [[month, day]];
  if (month === 2 && day === 28 && !leap(date.getUTCFullYear())) out.push([2, 29]);
  return out;
}

/** @param {import('./botKit.js').BotCtx} ctx @param {any} interaction */
async function onCommand(ctx, interaction) {
  const guildId = String(interaction.guild_id);
  const userId = String(interaction.member?.user?.id ?? '');
  if (subcommandOf(interaction) === 'remove') {
    await ctx.db.prepare('DELETE FROM birthdays WHERE guild_id = ? AND user_id = ?').bind(guildId, userId).run();
    return privateReply('Your birthday is no longer kept here.');
  }
  const month = Number(optionOf(interaction, 'month'));
  const day = Number(optionOf(interaction, 'day'));
  if (!(month >= 1 && month <= 12 && day >= 1 && day <= DAYS_IN[month - 1]))
    return privateReply('That is not a day of the year.');
  await ctx.db
    .prepare(
      'INSERT INTO birthdays (guild_id, user_id, month, day) VALUES (?, ?, ?, ?) ON CONFLICT (guild_id, user_id) DO UPDATE SET month = excluded.month, day = excluded.day',
    )
    .bind(guildId, userId, month, day)
    .run();
  return privateReply(
    `Your birthday is kept as ${day} ${['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'][month - 1]}.`,
  );
}

/** Wish today's birthdays at the hour, and take yesterday's roles back. @param {import('./botKit.js').BotCtx} ctx */
async function minute(ctx) {
  const now = new Date(ctx.now());
  const today = dayNumber(now);
  const year = now.getUTCFullYear();
  const servers = await ctx.db
    .prepare("SELECT guild_id FROM guild_config WHERE module = 'birthdays' AND enabled = 1")
    .all();
  for (const server of servers.results ?? []) {
    const guildId = String(server.guild_id);
    const config = (await ctx.config(guildId, 'birthdays'))?.config;
    if (!config) continue;
    const ended = await ctx.db
      .prepare('SELECT user_id FROM birthdays WHERE guild_id = ? AND role_on > 0 AND role_on < ?')
      .bind(guildId, today)
      .all();
    for (const row of ended.results ?? []) {
      if (config.role)
        await ctx.rest.del(`/guilds/${guildId}/members/${row.user_id}/roles/${config.role}`, {
          reason: 'Birthday over',
        });
      await ctx.db
        .prepare('UPDATE birthdays SET role_on = 0 WHERE guild_id = ? AND user_id = ?')
        .bind(guildId, row.user_id)
        .run();
    }
    if (now.getUTCHours() < config.hour) continue;
    for (const [month, day] of birthdaysOn(now)) {
      const due = await ctx.db
        .prepare(
          'SELECT user_id FROM birthdays WHERE guild_id = ? AND month = ? AND day = ? AND told_year < ? LIMIT 50',
        )
        .bind(guildId, month, day, year)
        .all();
      for (const row of due.results ?? []) {
        const userId = String(row.user_id);
        await ctx.db
          .prepare('UPDATE birthdays SET told_year = ?, role_on = ? WHERE guild_id = ? AND user_id = ?')
          .bind(year, config.role ? today : 0, guildId, userId)
          .run();
        const member = await ctx.rest.get(`/guilds/${guildId}/members/${userId}`);
        if (!member.ok) continue;
        const user = member.json?.user ?? { id: userId };
        const vars = await slotsFor(ctx, guildId, user, config.message);
        const payload = messagePayload(config.message, vars, ctx.now());
        const ping = config.pingMember !== false;
        const mention = `<@${userId}>`;
        if (!payloadEmpty(payload)) {
          // a mention inside an embed pings no one, so the member is named in the words when it is not there already;
          // an empty message stays unsent, never a bare mention
          if (ping && !payload.content?.includes(mention))
            payload.content = `${mention} ${payload.content ?? ''}`.trim().slice(0, 2000);
          await postTo(ctx.rest, config.channel, { ...payload, allowed_mentions: { users: ping ? [userId] : [] } });
        }
        if (config.role)
          await ctx.rest.put(`/guilds/${guildId}/members/${userId}/roles/${config.role}`, undefined, {
            reason: 'Birthday',
          });
      }
    }
  }
}

/** @type {import('./botRegistry.js').ServerModule} */
export const birthdaysModule = {
  id: 'birthdays',
  commands: [
    {
      name: 'birthday',
      description: 'Your birthday in this server',
      type: 1,
      contexts: [0],
      options: [
        {
          type: 1,
          name: 'set',
          description: 'Set it',
          options: [
            { type: 4, name: 'month', description: 'Month, 1 to 12', required: true, min_value: 1, max_value: 12 },
            { type: 4, name: 'day', description: 'Day of the month', required: true, min_value: 1, max_value: 31 },
          ],
        },
        { type: 1, name: 'remove', description: 'Forget it' },
      ],
    },
  ],
  command: onCommand,
  minute,
};
