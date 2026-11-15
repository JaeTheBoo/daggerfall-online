// @ts-check
// Announcements: a message with up to ten embeds, posted in each of its channels from the panel now, or on a schedule
// in UTC. Each scheduled one is sent once for each time it falls due; a missed minute is caught up on the next, but a
// time more than a quarter hour gone is skipped, so turning the module on never floods a channel with the past.

import { asEdit, messagePayload, payloadEmpty, serverIconUrl } from '../../src/bot/messageLaw.js';
import { postTo } from './botKit.js';

/** How late a scheduled announcement may still go out. */
export const LATE_MAX_MS = 15 * 60_000;

/**
 * The message an announcement is sent as, with only the mention it names, or null when it says nothing.
 * @param {any} item @param {import('./botStore.js').Snapshot | null} snap @param {number} nowMs
 */
export function announcement(item, snap, nowMs) {
  const vars = { server: snap?.name || 'the server', server_icon: serverIconUrl(snap?.guildId, snap?.icon) };
  const payload = messagePayload(item.message, vars, nowMs);
  if (payloadEmpty(payload)) return null;
  const ping = item.ping === 'everyone' ? '@everyone ' : item.ping === 'role' && item.role ? `<@&${item.role}> ` : '';
  const content = `${ping}${payload.content ?? ''}`.trim().slice(0, 2000);
  return {
    ...(content ? { content } : {}),
    embeds: payload.embeds,
    allowed_mentions:
      item.ping === 'everyone'
        ? { parse: ['everyone'] }
        : item.ping === 'role' && item.role
          ? { roles: [item.role] }
          : { parse: [] },
  };
}

/** The channels an announcement is posted in, each once. @param {any} item @returns {string[]} */
export const channelsOf = (item) => [...new Set((Array.isArray(item.channels) ? item.channels : []).filter(Boolean))];

/** Discord's answer for a message that is no longer there: the only refusal of an edit that posts afresh. */
const GONE = 404;

/**
 * Put an announcement in each of its channels: a new post, or, set to edit, the post it made there last changed in
 * place. Only a post Discord says is gone is posted afresh; an edit refused for any other reason (an outage, a rate
 * limit) leaves that channel untold, so no second copy appears. Answers how many channels took it, and how many by
 * an edit.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} item @param {string[]} channels
 * @param {any} message
 */
async function postAll(ctx, guildId, item, channels, message) {
  let posted = 0;
  let edited = 0;
  const editing = item.mode === 'edit';
  for (const channel of channels) {
    if (editing) {
      const kept = await ctx.db
        .prepare('SELECT message_id FROM announce_posts WHERE guild_id = ? AND name = ? AND channel_id = ?')
        .bind(guildId, item.name, channel)
        .first();
      if (kept) {
        const change = await ctx.rest.patch(`/channels/${channel}/messages/${kept.message_id}`, asEdit(message));
        if (change.ok) {
          posted++;
          edited++;
          continue;
        }
        if (change.status !== GONE) continue;
      }
    }
    const sent = await postTo(ctx.rest, channel, message);
    if (!sent) continue;
    posted++;
    if (editing)
      await ctx.db
        .prepare(
          'INSERT OR REPLACE INTO announce_posts (guild_id, name, channel_id, message_id, posted_at) VALUES (?, ?, ?, ?, ?)',
        )
        .bind(guildId, item.name, channel, String(sent.id), Math.floor(ctx.now() / 1000))
        .run();
  }
  return { posted, edited };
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
    .prepare("SELECT guild_id FROM guild_config WHERE module = 'announce' AND enabled = 1")
    .all();
  for (const row of servers.results ?? []) {
    const guildId = String(row.guild_id);
    const found = await ctx.config(guildId, 'announce');
    /** Read only once an announcement is due. @type {import('./botStore.js').Snapshot | null | undefined} */
    let snap;
    for (const item of found?.config?.messages ?? []) {
      const due = lastDue(item, now);
      const channels = channelsOf(item);
      if (!due || now - due > LATE_MAX_MS || !channels.length) continue;
      const sent = await ctx.db
        .prepare('SELECT sent_at FROM announce_sent WHERE guild_id = ? AND name = ?')
        .bind(guildId, item.name)
        .first();
      if (sent && Number(sent.sent_at) * 1000 >= due) continue;
      if (snap === undefined) snap = await ctx.snapshot(guildId);
      const message = announcement(item, snap, now);
      if (!message) continue;
      await ctx.db
        .prepare('INSERT OR REPLACE INTO announce_sent (guild_id, name, sent_at) VALUES (?, ?, ?)')
        .bind(guildId, item.name, Math.floor(now / 1000))
        .run();
      await postAll(ctx, guildId, item, channels, message);
    }
  }
}

/**
 * After a save: forget the posts of announcements no longer set to edit, renamed or gone, and of channels taken off
 * one, so a name used again later posts afresh instead of editing an old post.
 * @type {import('./botRegistry.js').SaveStep}
 */
async function saved(ctx, guildId, config) {
  const keep = new Set(
    (config.messages ?? [])
      .filter((/** @type {any} */ item) => item.mode === 'edit')
      .flatMap((/** @type {any} */ item) => channelsOf(item).map((channel) => `${item.name}\n${channel}`)),
  );
  const held = await ctx.db
    .prepare('SELECT name, channel_id FROM announce_posts WHERE guild_id = ?')
    .bind(guildId)
    .all();
  const stale = (held.results ?? []).filter((/** @type {any} */ row) => !keep.has(`${row.name}\n${row.channel_id}`));
  for (const row of stale)
    await ctx.db
      .prepare('DELETE FROM announce_posts WHERE guild_id = ? AND name = ? AND channel_id = ?')
      .bind(guildId, row.name, row.channel_id)
      .run();
  return '';
}

/** @type {import('./botRegistry.js').ServerModule} */
export const announceModule = {
  id: 'announce',
  minute,
  saved,
  actions: {
    async send(ctx, guildId, input, actor, config) {
      const item = (config.messages ?? []).find((/** @type {any} */ candidate) => candidate.name === input.name);
      if (!item) return { ok: false, message: `There is no announcement named ${input.name}. Save it first.` };
      const channels = channelsOf(item);
      if (!channels.length) return { ok: false, message: 'Choose its channels first.' };
      const message = announcement(item, await ctx.snapshot(guildId), ctx.now());
      if (!message) return { ok: false, message: 'It has nothing to say yet.' };
      const { posted, edited } = await postAll(ctx, guildId, item, channels, message);
      if (posted === channels.length) {
        const verb = edited === posted ? 'Updated' : 'Sent';
        const mixed = edited && edited < posted ? ` ${edited} updated in place, ${posted - edited} posted new.` : '';
        return { ok: true, message: `${verb}${channels.length > 1 ? ` in ${posted} channels` : ''}.${mixed}` };
      }
      return posted
        ? {
            ok: false,
            message: `Sent in ${posted} of ${channels.length} channels. The bot could not post in the rest.`,
          }
        : { ok: false, message: 'The bot could not post in those channels.' };
    },
  },
};
