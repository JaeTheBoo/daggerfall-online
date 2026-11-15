// @ts-check
// Announcements: messages and cards sent from the panel now, or on a schedule in UTC. Each scheduled one is sent once
// for each time it falls due; a missed minute is caught up on the next, but a time more than a quarter hour gone is
// skipped, so turning the module on never floods a channel with the past.

import { colorOf, embed, postTo } from './botKit.js';

/** How late a scheduled announcement may still go out. */
export const LATE_MAX_MS = 15 * 60_000;

/** The message an announcement is sent as, with only the mention it names. @param {any} item */
export function announcement(item) {
  const ping = item.ping === 'everyone' ? '@everyone ' : item.ping === 'role' && item.role ? `<@&${item.role}> ` : '';
  const card =
    item.title || item.body || item.image
      ? [
          {
            ...embed({
              title: item.title || undefined,
              description: item.body || undefined,
              color: colorOf(item.color),
            }),
            ...(item.image ? { image: { url: item.image } } : {}),
          },
        ]
      : [];
  return {
    content: `${ping}${item.content ?? ''}`.trim().slice(0, 2000) || undefined,
    embeds: card,
    allowed_mentions:
      item.ping === 'everyone'
        ? { parse: ['everyone'] }
        : item.ping === 'role' && item.role
          ? { roles: [item.role] }
          : { parse: [] },
  };
}

/**
 * The latest time this announcement fell due at or before `now`, ms, or 0 when it never does.
 * @param {any} item @param {number} now
 */
export function lastDue(item, now) {
  const match = /^(?:(\d{4})-(\d{2})-(\d{2}) )?(\d{2}):(\d{2})$/.exec(String(item.at ?? ''));
  if (!match) return 0;
  const [, year, month, day, hour, minute] = match.map(Number);
  const date = new Date(now);
  const at = (/** @type {number} */ dayStart) => dayStart + hour * 3_600_000 + minute * 60_000;
  const today = Date.UTC(date.getUTCFullYear(), date.getUTCMonth(), date.getUTCDate());
  switch (item.repeat) {
    case 'once': {
      if (!year) return 0;
      const when = Date.UTC(year, month - 1, day, hour, minute);
      return when <= now ? when : 0;
    }
    case 'hourly': {
      const thisHour = Math.floor(now / 3_600_000) * 3_600_000 + minute * 60_000;
      return thisHour <= now ? thisHour : thisHour - 3_600_000;
    }
    case 'daily': {
      const when = at(today);
      return when <= now ? when : when - 86_400_000;
    }
    case 'weekly': {
      const back = (date.getUTCDay() - Number(item.weekday) + 7) % 7;
      const when = at(today - back * 86_400_000);
      return when <= now ? when : when - 7 * 86_400_000;
    }
    default:
      return 0;
  }
}

/** Send what has fallen due in every server with announcements on. @param {import('./botKit.js').BotCtx} ctx */
async function minute(ctx) {
  const now = ctx.now();
  const servers = await ctx.db
    .prepare("SELECT guild_id, config FROM guild_config WHERE module = 'announce' AND enabled = 1")
    .all();
  for (const row of servers.results ?? []) {
    const guildId = String(row.guild_id);
    const found = await ctx.config(guildId, 'announce');
    for (const item of found?.config?.messages ?? []) {
      const due = lastDue(item, now);
      if (!due || now - due > LATE_MAX_MS || !item.channel) continue;
      const sent = await ctx.db
        .prepare('SELECT sent_at FROM announce_sent WHERE guild_id = ? AND name = ?')
        .bind(guildId, item.name)
        .first();
      if (sent && Number(sent.sent_at) * 1000 >= due) continue;
      await ctx.db
        .prepare('INSERT OR REPLACE INTO announce_sent (guild_id, name, sent_at) VALUES (?, ?, ?)')
        .bind(guildId, item.name, Math.floor(now / 1000))
        .run();
      await postTo(ctx.rest, item.channel, announcement(item));
    }
  }
}

/** @type {import('./botRegistry.js').ServerModule} */
export const announceModule = {
  id: 'announce',
  minute,
  actions: {
    async send(ctx, guildId, input, actor, config) {
      const item = (config.messages ?? []).find((/** @type {any} */ candidate) => candidate.name === input.name);
      if (!item) return { ok: false, message: `There is no announcement named ${input.name}. Save it first.` };
      if (!item.channel) return { ok: false, message: 'Choose its channel first.' };
      if (!item.content && !item.title && !item.body) return { ok: false, message: 'It has nothing to say yet.' };
      const posted = await postTo(ctx.rest, item.channel, announcement(item));
      return posted
        ? { ok: true, message: 'Sent.' }
        : { ok: false, message: 'The bot could not post in that channel.' };
    },
  },
};
