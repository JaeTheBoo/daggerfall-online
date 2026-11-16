// @ts-check
// Moderation: warn, time out, kick, ban, unban and note, each a numbered case, from a slash command, the panel or an
// automatic step. One path (`moderate`) does every act, so the checks, the case, the member's message and the log
// line are the same wherever the act starts. Discord's own permissions decide who may act; role order decides on whom.

import { readSnapshot } from './botStore.js';
import {
  botUserId,
  deferred,
  directMessage,
  durationWords,
  embed,
  escapeText,
  holds,
  optionOf,
  parseDuration,
  postTo,
  privateReply,
  topPosition,
} from './botKit.js';

/** How long a temporary ban the bot could not lift waits before it is tried again. */
export const UNBAN_RETRY_S = 3600;

export const MOD_PERM = Object.freeze({
  KICK_MEMBERS: 1n << 1n,
  BAN_MEMBERS: 1n << 2n,
  MANAGE_CHANNELS: 1n << 4n,
  MANAGE_MESSAGES: 1n << 13n,
  MODERATE_MEMBERS: 1n << 40n,
});
/** What a lock takes from @everyone: sending in the channel and in its threads. */
const SEND_BITS = (1n << 11n) | (1n << 38n);
/** Discord's longest time-out. */
export const TIMEOUT_MAX_S = 28 * 86_400;
export const PURGE_MAX = 100;
/** Discord deletes in bulk only messages younger than two weeks; a minute's margin. */
export const PURGE_AGE_MS = 14 * 86_400_000 - 60_000;
/** The temporary bans one clock tick lifts, so a backlog never runs a tick long. */
export const UNBANS_A_TICK = 25;
/**
 * @typedef {{ id: string, name: string }} Who
 * @typedef {{ id: string, name: string, roles: string[], perms: bigint, owner: boolean }} Actor
 * @typedef {{ action: Action, guildId: string, user: Who, mod: Who, reason: string, durationS?: number,
 *   deleteS?: number, config: any }} Act
 */

const DONE_WORDS = Object.freeze({
  warn: 'warned',
  timeout: 'timed out',
  untimeout: 'released from time-out',
  kick: 'kicked',
  ban: 'banned',
  unban: 'unbanned',
  note: 'noted',
});
const TITLES = Object.freeze({
  warn: 'Warning',
  timeout: 'Time-out',
  untimeout: 'Time-out ended',
  kick: 'Kick',
  ban: 'Ban',
  unban: 'Unban',
  note: 'Note',
});
const COLORS = Object.freeze({
  warn: 0xd9a33c,
  timeout: 0xc77d2e,
  untimeout: 0x4e7f72,
  kick: 0xbf5a1f,
  ban: 0xb91309,
  unban: 0x2c7341,
  note: 0x6b7280,
});
/** @typedef {keyof typeof DONE_WORDS} Action */

const USER_OPTION = { type: 6, name: 'member', description: 'Who', required: true };
const REASON_OPTION = {
  type: 3,
  name: 'reason',
  description: 'Why: kept in the case',
  required: false,
  max_length: 400,
};
/** @param {string} name @param {string} description @param {bigint} perm @param {any[]} options */
const command = (name, description, perm, options) => ({
  name,
  description,
  type: 1,
  contexts: [0],
  default_member_permissions: String(perm),
  options,
});

export const MODERATION_COMMANDS = Object.freeze([
  command('warn', 'Warn a member', MOD_PERM.MODERATE_MEMBERS, [USER_OPTION, REASON_OPTION]),
  command('timeout', 'Time out a member', MOD_PERM.MODERATE_MEMBERS, [
    USER_OPTION,
    {
      type: 3,
      name: 'duration',
      description: 'Such as 10m, 2h or 7d (28 days at most)',
      required: true,
      max_length: 12,
    },
    REASON_OPTION,
  ]),
  command('untimeout', 'End a time-out', MOD_PERM.MODERATE_MEMBERS, [USER_OPTION, REASON_OPTION]),
  command('kick', 'Kick a member', MOD_PERM.KICK_MEMBERS, [USER_OPTION, REASON_OPTION]),
  command('ban', 'Ban a member', MOD_PERM.BAN_MEMBERS, [
    USER_OPTION,
    { type: 3, name: 'duration', description: 'Such as 7d; leave empty for no end', required: false, max_length: 12 },
    {
      type: 3,
      name: 'delete',
      description: 'Delete their recent messages',
      required: false,
      choices: [
        { name: 'None', value: '0' },
        { name: 'The last hour', value: '3600' },
        { name: 'The last day', value: '86400' },
        { name: 'The last week', value: '604800' },
      ],
    },
    REASON_OPTION,
  ]),
  command('unban', 'Unban a user', MOD_PERM.BAN_MEMBERS, [
    { type: 3, name: 'user', description: 'Their user id', required: true, max_length: 20 },
    REASON_OPTION,
  ]),
  command('note', "Add a note to a member's record", MOD_PERM.MODERATE_MEMBERS, [
    USER_OPTION,
    { type: 3, name: 'note', description: 'The note', required: true, max_length: 400 },
  ]),
  command('cases', "A member's cases", MOD_PERM.MODERATE_MEMBERS, [USER_OPTION]),
  command('unwarn', 'Remove a warning by its case number', MOD_PERM.MODERATE_MEMBERS, [
    { type: 4, name: 'case', description: 'The case number', required: true, min_value: 1 },
  ]),
  command('purge', 'Delete recent messages in this channel', MOD_PERM.MANAGE_MESSAGES, [
    { type: 4, name: 'count', description: 'How many, 1 to 100', required: true, min_value: 1, max_value: PURGE_MAX },
    { type: 6, name: 'member', description: "Only this member's", required: false },
  ]),
  command('slowmode', "Set this channel's slow mode", MOD_PERM.MANAGE_CHANNELS, [
    {
      type: 4,
      name: 'seconds',
      description: '0 turns it off; 21600 at most',
      required: true,
      min_value: 0,
      max_value: 21_600,
    },
  ]),
  command('lock', 'Stop everyone sending in this channel', MOD_PERM.MANAGE_CHANNELS, [REASON_OPTION]),
  command('unlock', 'Let everyone send in this channel again', MOD_PERM.MANAGE_CHANNELS, [REASON_OPTION]),
]);

/**
 * Record a case and answer its number. The number is the server's next, taken in the same statement as the insert.
 * @param {any} db @param {Act} act @param {number} nowS
 */
export async function recordCase(db, act, nowS) {
  const expires = act.action === 'ban' && act.durationS ? nowS + act.durationS : 0;
  const row = await db
    .prepare(
      `INSERT INTO mod_cases (guild_id, case_no, action, user_id, user_name, mod_id, mod_name, reason, duration_s,
         created_at, expires_at, active)
       SELECT ?, COALESCE(MAX(case_no), 0) + 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, 1 FROM mod_cases WHERE guild_id = ?
       RETURNING case_no`,
    )
    .bind(
      act.guildId,
      act.action,
      act.user.id,
      act.user.name.slice(0, 100),
      act.mod.id,
      act.mod.name.slice(0, 100),
      act.reason.slice(0, 400),
      act.durationS ?? 0,
      nowS,
      expires,
      act.guildId,
    )
    .first();
  return Number(row?.case_no ?? 0);
}

/**
 * Why the actor may not act on the target, or null when they may. The owner, oneself and the bot are never targets;
 * a target must sit below both the actor's highest role and the bot's.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {Actor} actor @param {string} targetId
 * @param {boolean} mustBeMember a kick or a time-out needs the target in the server; a ban does not
 */
export async function whyNot(ctx, guildId, actor, targetId, mustBeMember) {
  const snap = await readSnapshot(ctx.db, guildId);
  if (!snap) return 'The bot does not know this server yet.';
  if (targetId === snap.ownerId) return 'No one can act on the server owner.';
  if (targetId === actor.id) return 'You cannot act on yourself.';
  const botId = await botUserId(ctx.rest, String(ctx.env.DISCORD_BOT_TOKEN ?? ''));
  if (targetId === botId) return 'The bot cannot act on itself.';
  const target = await ctx.rest.get(`/guilds/${guildId}/members/${targetId}`);
  if (!target.ok) {
    if (target.down) return 'Discord did not answer. Try again in a minute.';
    return mustBeMember ? 'That member is not in this server.' : null;
  }
  const targetTop = topPosition(snap.roles, target.json?.roles ?? []);
  if (!actor.owner && topPosition(snap.roles, actor.roles) <= targetTop) {
    return "That member's highest role is not below yours.";
  }
  const bot = await ctx.rest.get(`/guilds/${guildId}/members/${botId}`);
  if (bot.ok && topPosition(snap.roles, bot.json?.roles ?? []) <= targetTop) {
    return "That member's highest role is not below the bot's. Move the bot's role higher.";
  }
  return null;
}

/** What Discord is asked to do for an act; a warning or a note asks nothing. @param {import('./botKit.js').BotCtx} ctx @param {Act} act */
async function applyToDiscord(ctx, act) {
  const member = `/guilds/${act.guildId}/members/${act.user.id}`;
  const reason = act.reason || `By ${act.mod.name}`;
  switch (act.action) {
    case 'timeout': {
      const until = new Date(ctx.now() + Math.min(act.durationS ?? 0, TIMEOUT_MAX_S) * 1000).toISOString();
      return ctx.rest.patch(member, { communication_disabled_until: until }, { reason });
    }
    case 'untimeout':
      return ctx.rest.patch(member, { communication_disabled_until: null }, { reason });
    case 'kick':
      return ctx.rest.del(member, { reason });
    case 'ban':
      return ctx.rest.put(
        `/guilds/${act.guildId}/bans/${act.user.id}`,
        { delete_message_seconds: act.deleteS ?? 0 },
        { reason },
      );
    case 'unban':
      return ctx.rest.del(`/guilds/${act.guildId}/bans/${act.user.id}`, { reason });
    default:
      return { ok: true };
  }
}

/** @param {Act} act @param {number} caseNo */
function caseCard(act, caseNo) {
  const fields = [
    { name: 'Member', value: `${escapeText(act.user.name)} (${act.user.id})`, inline: true },
    { name: 'By', value: escapeText(act.mod.name), inline: true },
  ];
  if (act.durationS) fields.push({ name: 'For', value: durationWords(act.durationS), inline: true });
  fields.push({ name: 'Reason', value: act.reason ? escapeText(act.reason) : 'None given' });
  return embed({
    title: `Case ${caseNo} | ${TITLES[act.action]}`,
    color: COLORS[act.action],
    fields,
    timestamp: Date.now(),
  });
}

/**
 * Whether the bot holds the permission an act needs, from the server's roles and its own. A bot whose roles cannot be
 * read is let try: Discord answers for it.
 * @param {import('./botKit.js').BotCtx} ctx @param {any} snap @param {Act} act
 */
async function botMay(ctx, snap, act) {
  if (!snap) return true;
  const botId = await botUserId(ctx.rest, String(ctx.env.DISCORD_BOT_TOKEN ?? ''));
  const self = botId ? await ctx.rest.get(`/guilds/${act.guildId}/members/${botId}`) : null;
  if (!self?.ok) return true;
  const permsOf = new Map(snap.roles.map((/** @type {any} */ role) => [role.id, role.permissions]));
  let perms = BigInt(String(permsOf.get(act.guildId) ?? '0'));
  for (const id of self.json?.roles ?? []) perms |= BigInt(String(permsOf.get(String(id)) ?? '0'));
  return holds(String(perms), ACT_PERM[/** @type {'kick'} */ (act.action)]);
}

/**
 * Do one act: Discord first, then the case, the member's message and the log line. A member is told before a kick
 * or a ban, while a direct message can still reach them - and only once the bot holds the permission for it.
 * @param {import('./botKit.js').BotCtx} ctx @param {Act} act
 * @returns {Promise<{ ok: boolean, caseNo: number, message: string }>}
 */
export async function moderate(ctx, act) {
  const snap = await readSnapshot(ctx.db, act.guildId);
  const server = snap?.name ?? 'the server';
  const tell = act.config?.dmMembers !== false && !['note', 'unban'].includes(act.action);
  const told = tell
    ? {
        embeds: [
          embed({
            title: `You were ${DONE_WORDS[act.action]} in ${server}`,
            color: COLORS[act.action],
            fields: [
              ...(act.durationS ? [{ name: 'For', value: durationWords(act.durationS) }] : []),
              { name: 'Reason', value: act.reason ? escapeText(act.reason) : 'None given' },
            ],
          }),
        ],
      }
    : null;
  const toldFirst = !!told && (act.action === 'kick' || act.action === 'ban');
  if (toldFirst) {
    if (!(await botMay(ctx, snap, act)))
      return { ok: false, caseNo: 0, message: 'The bot lacks the permission for that.' };
    await directMessage(ctx.rest, act.user.id, told);
  }
  const done = await applyToDiscord(ctx, act);
  if (!done.ok) {
    const refused = /** @type {any} */ (done);
    // Discord refused after the member was told: they are still here, so the message is taken back
    if (toldFirst) {
      await directMessage(ctx.rest, act.user.id, {
        content: `Ignore the last message: you were not ${DONE_WORDS[act.action]} in ${server}.`,
      });
    }
    return {
      ok: false,
      caseNo: 0,
      message:
        refused.code === 50013 ? 'The bot lacks the permission for that.' : `Discord refused it: ${refused.message}`,
    };
  }
  if (told && act.action !== 'kick' && act.action !== 'ban') await directMessage(ctx.rest, act.user.id, told);
  const nowS = Math.floor(ctx.now() / 1000);
  // An unban ends every ban case; a new ban ends the ones before it, so an old time limit never lifts it.
  if (act.action === 'unban' || act.action === 'ban') {
    await ctx.db
      .prepare("UPDATE mod_cases SET active = 0 WHERE guild_id = ? AND user_id = ? AND action = 'ban' AND active = 1")
      .bind(act.guildId, act.user.id)
      .run();
  }
  const caseNo = await recordCase(ctx.db, act, nowS);
  await postTo(ctx.rest, act.config?.logChannel, { embeds: [caseCard(act, caseNo)] });
  if (act.action === 'warn') await stepAfterWarning(ctx, act, nowS);
  const extra = act.durationS ? ` for ${durationWords(act.durationS)}` : '';
  return { ok: true, caseNo, message: `${act.user.name} was ${DONE_WORDS[act.action]}${extra}. Case ${caseNo}.` };
}

/** After a warning, the step set for the member's count of warnings, done by the bot. @param {import('./botKit.js').BotCtx} ctx @param {Act} act @param {number} nowS */
async function stepAfterWarning(ctx, act, nowS) {
  const days = Number(act.config?.warnDays) || 0;
  const row = await ctx.db
    .prepare(
      "SELECT COUNT(*) AS n FROM mod_cases WHERE guild_id = ? AND user_id = ? AND action = 'warn' AND active = 1 AND created_at >= ?",
    )
    .bind(act.guildId, act.user.id, days ? nowS - days * 86_400 : 0)
    .first();
  const count = Number(row?.n ?? 0);
  const step = (act.config?.steps ?? []).find((/** @type {any} */ candidate) => candidate.warnings === count);
  if (!step) return;
  const botId = await botUserId(ctx.rest, String(ctx.env.DISCORD_BOT_TOKEN ?? ''));
  await moderate(ctx, {
    ...act,
    action: step.action,
    mod: { id: botId || 'bot', name: 'DFO Bot' },
    reason: `Reached ${count} warnings`,
    durationS: step.action === 'kick' ? 0 : step.minutes * 60,
  });
}

/** The actor a slash command came from. @param {any} interaction @param {string} ownerId @returns {Actor} */
export function actorOf(interaction, ownerId) {
  const user = interaction.member?.user ?? interaction.user ?? {};
  let perms = 0n;
  try {
    perms = BigInt(String(interaction.member?.permissions ?? '0'));
  } catch {
    perms = 0n;
  }
  return {
    id: String(user.id ?? ''),
    name: String(user.global_name || user.username || 'Someone'),
    roles: (interaction.member?.roles ?? []).map(String),
    perms,
    owner: String(user.id) === ownerId,
  };
}

/** @param {any} interaction @param {string} id */
function nameOf(interaction, id) {
  const user = interaction.data?.resolved?.users?.[id];
  return String(user?.global_name || user?.username || id);
}

/** The act a slash command asks for, checked; or the words that refuse it. */
const MEMBER_ACTS = new Set(['warn', 'timeout', 'untimeout', 'kick', 'ban', 'note']);
const ACT_PERM = Object.freeze({
  warn: MOD_PERM.MODERATE_MEMBERS,
  timeout: MOD_PERM.MODERATE_MEMBERS,
  untimeout: MOD_PERM.MODERATE_MEMBERS,
  note: MOD_PERM.MODERATE_MEMBERS,
  kick: MOD_PERM.KICK_MEMBERS,
  ban: MOD_PERM.BAN_MEMBERS,
  unban: MOD_PERM.BAN_MEMBERS,
});

/**
 * Check and do one act for an actor, from a command or the panel. Answers the words to show them.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {Actor} actor @param {any} config
 * @param {{ action: Action, userId: string, userName: string, reason: string, duration: string, deleteS?: number }} ask
 */
export async function actFor(ctx, guildId, actor, config, ask) {
  if (!actor.owner && !holds(actor.perms, ACT_PERM[/** @type {'warn'} */ (ask.action)])) {
    return { ok: false, message: 'You lack the Discord permission for that.' };
  }
  if (!/^\d{17,20}$/.test(ask.userId)) return { ok: false, message: 'That is not a user id.' };
  if (config?.requireReason && !ask.reason.trim() && ask.action !== 'note') {
    return { ok: false, message: 'A reason is required in this server.' };
  }
  let durationS = 0;
  if (ask.duration) {
    durationS = parseDuration(ask.duration) ?? -1;
    if (durationS < 0) return { ok: false, message: 'Use a duration such as 10m, 2h or 7d.' };
  }
  if (ask.action === 'timeout' && (durationS <= 0 || durationS > TIMEOUT_MAX_S)) {
    return { ok: false, message: 'A time-out lasts from a second to 28 days.' };
  }
  if (ask.action !== 'unban') {
    const refusal = await whyNot(ctx, guildId, actor, ask.userId, ask.action !== 'ban' && ask.action !== 'note');
    if (refusal) return { ok: false, message: refusal };
  }
  return moderate(ctx, {
    action: ask.action,
    guildId,
    user: { id: ask.userId, name: ask.userName || ask.userId },
    mod: { id: actor.id, name: actor.name },
    reason: ask.reason.trim(),
    durationS: ask.action === 'kick' || ask.action === 'unban' ? 0 : durationS,
    deleteS: ask.deleteS ?? 0,
    config,
  });
}

/** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {string} userId */
async function casesOf(ctx, guildId, userId) {
  const rows = await ctx.db
    .prepare('SELECT * FROM mod_cases WHERE guild_id = ? AND user_id = ? ORDER BY case_no DESC LIMIT 15')
    .bind(guildId, userId)
    .all();
  return rows.results ?? [];
}

/** @param {any} row */
const caseLine = (row) =>
  `#${row.case_no} ${TITLES[/** @type {Action} */ (row.action)] ?? row.action}${row.active ? '' : ' (cleared)'}: ${
    row.reason ? escapeText(String(row.reason)).slice(0, 120) : 'no reason'
  } <t:${row.created_at}:d>`;

/**
 * Remove a warning: it stops counting toward the automatic steps.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {number} caseNo
 */
async function unwarn(ctx, guildId, caseNo) {
  const done = await ctx.db
    .prepare("UPDATE mod_cases SET active = 0 WHERE guild_id = ? AND case_no = ? AND action = 'warn' AND active = 1")
    .bind(guildId, caseNo)
    .run();
  return done.meta?.changes === 1
    ? { ok: true, message: `Warning ${caseNo} removed.` }
    : { ok: false, message: `Case ${caseNo} is not a warning that still counts.` };
}

/** Lock or unlock a channel for @everyone, keeping every other permission the channel sets. */
async function setLock(
  /** @type {import('./botKit.js').BotCtx} */ ctx,
  /** @type {string} */ guildId,
  /** @type {string} */ channelId,
  /** @type {boolean} */ lock,
  /** @type {string} */ reason,
) {
  const channel = await ctx.rest.get(`/channels/${channelId}`);
  if (!channel.ok) return 'Discord did not let the bot read this channel.';
  const everyone = (channel.json?.permission_overwrites ?? []).find((/** @type {any} */ over) => over.id === guildId);
  const allow = BigInt(everyone?.allow ?? '0') & ~SEND_BITS;
  const deny = lock ? BigInt(everyone?.deny ?? '0') | SEND_BITS : BigInt(everyone?.deny ?? '0') & ~SEND_BITS;
  const done = await ctx.rest.put(
    `/channels/${channelId}/permissions/${guildId}`,
    { type: 0, allow: String(allow), deny: String(deny) },
    { reason: reason || (lock ? 'Locked' : 'Unlocked') },
  );
  if (!done.ok) return 'The bot lacks Manage Roles or Manage Channels here.';
  return lock ? 'This channel is locked.' : 'This channel is unlocked.';
}

/** Delete up to `count` recent messages, only one member's when named. @param {import('./botKit.js').BotCtx} ctx */
async function purge(
  ctx,
  /** @type {string} */ channelId,
  /** @type {number} */ count,
  /** @type {string} */ onlyUser,
) {
  const page = await ctx.rest.get(`/channels/${channelId}/messages`, { query: { limit: 100 } });
  if (!page.ok) return 'Discord did not let the bot read this channel.';
  const young = ctx.now() - PURGE_AGE_MS;
  const ids = (page.json ?? [])
    .filter((/** @type {any} */ message) => !message.pinned && (!onlyUser || message.author?.id === onlyUser))
    .filter((/** @type {any} */ message) => Date.parse(message.timestamp) > young)
    .slice(0, count)
    .map((/** @type {any} */ message) => String(message.id));
  if (!ids.length) return 'No messages younger than two weeks to delete.';
  const done =
    ids.length === 1
      ? await ctx.rest.del(`/channels/${channelId}/messages/${ids[0]}`)
      : await ctx.rest.post(`/channels/${channelId}/messages/bulk-delete`, { messages: ids });
  if (!done.ok) return 'The bot lacks Manage Messages here.';
  return `Deleted ${ids.length} message${ids.length === 1 ? '' : 's'}.`;
}

/**
 * A slash command.
 * @param {import('./botKit.js').BotCtx} ctx @param {any} interaction @param {any} config
 */
async function onCommand(ctx, interaction, config) {
  const guildId = String(interaction.guild_id ?? '');
  const snap = await readSnapshot(ctx.db, guildId);
  const actor = actorOf(interaction, snap?.ownerId ?? '');
  const name = String(interaction.data?.name ?? '');
  const reason = String(optionOf(interaction, 'reason') ?? '');
  const channelId = String(interaction.channel_id ?? interaction.channel?.id ?? '');
  if (MEMBER_ACTS.has(name)) {
    const userId = String(optionOf(interaction, 'member') ?? '');
    return deferred(ctx, interaction, async () => {
      const done = await actFor(ctx, guildId, actor, config, {
        action: /** @type {Action} */ (name),
        userId,
        userName: nameOf(interaction, userId),
        reason: name === 'note' ? String(optionOf(interaction, 'note') ?? '') : reason,
        duration: String(optionOf(interaction, 'duration') ?? ''),
        deleteS: Number(optionOf(interaction, 'delete') ?? 0),
      });
      return { content: done.message };
    });
  }
  switch (name) {
    case 'unban': {
      const userId = String(optionOf(interaction, 'user') ?? '').trim();
      return deferred(ctx, interaction, async () => {
        const done = await actFor(ctx, guildId, actor, config, {
          action: 'unban',
          userId,
          userName: userId,
          reason,
          duration: '',
        });
        return { content: done.message };
      });
    }
    case 'cases': {
      // a server may let anyone use the command in its own settings; a member's record is still a moderator's to read
      if (!actor.owner && !holds(actor.perms, MOD_PERM.MODERATE_MEMBERS))
        return privateReply('You lack the Discord permission for that.');
      const userId = String(optionOf(interaction, 'member') ?? '');
      const rows = await casesOf(ctx, guildId, userId);
      if (!rows.length) return privateReply(`${escapeText(nameOf(interaction, userId))} has no cases.`);
      return privateReply(
        `Cases for ${escapeText(nameOf(interaction, userId))}:\n${rows.map(caseLine).join('\n')}`.slice(0, 1900),
      );
    }
    case 'unwarn': {
      if (!actor.owner && !holds(actor.perms, MOD_PERM.MODERATE_MEMBERS))
        return privateReply('You lack the Discord permission for that.');
      const done = await unwarn(ctx, guildId, Number(optionOf(interaction, 'case')));
      return privateReply(done.message);
    }
    case 'purge': {
      if (!actor.owner && !holds(actor.perms, MOD_PERM.MANAGE_MESSAGES))
        return privateReply('You lack the Discord permission for that.');
      const count = Math.max(1, Math.min(PURGE_MAX, Number(optionOf(interaction, 'count')) || 1));
      const onlyUser = String(optionOf(interaction, 'member') ?? '');
      return deferred(ctx, interaction, async () => ({ content: await purge(ctx, channelId, count, onlyUser) }));
    }
    case 'slowmode': {
      if (!actor.owner && !holds(actor.perms, MOD_PERM.MANAGE_CHANNELS))
        return privateReply('You lack the Discord permission for that.');
      const seconds = Math.max(0, Math.min(21_600, Number(optionOf(interaction, 'seconds')) || 0));
      const done = await ctx.rest.patch(
        `/channels/${channelId}`,
        { rate_limit_per_user: seconds },
        { reason: `By ${actor.name}` },
      );
      if (!done.ok) return privateReply('The bot lacks Manage Channels here.');
      return privateReply(seconds ? `Slow mode is ${durationWords(seconds)}.` : 'Slow mode is off.');
    }
    case 'lock':
    case 'unlock': {
      if (!actor.owner && !holds(actor.perms, MOD_PERM.MANAGE_CHANNELS))
        return privateReply('You lack the Discord permission for that.');
      return deferred(ctx, interaction, async () => ({
        content: await setLock(ctx, guildId, channelId, name === 'lock', reason),
      }));
    }
    default:
      return privateReply('That is not a moderation command.');
  }
}

/**
 * Lift the temporary bans whose time is up, a bounded number a tick.
 * @param {import('./botKit.js').BotCtx} ctx
 */
async function minute(ctx) {
  const nowS = Math.floor(ctx.now() / 1000);
  const due = await ctx.db
    .prepare(
      "SELECT guild_id, case_no, user_id, user_name FROM mod_cases WHERE expires_at > 0 AND expires_at <= ? AND active = 1 AND action = 'ban' ORDER BY expires_at LIMIT ?",
    )
    .bind(nowS, UNBANS_A_TICK)
    .all();
  for (const row of due.results ?? []) {
    const guildId = String(row.guild_id);
    const found = await ctx.config(guildId, 'moderation');
    const lifted = await ctx.rest.del(`/guilds/${guildId}/bans/${row.user_id}`, {
      reason: `Case ${row.case_no} ended`,
    });
    // An unknown ban was lifted by hand already. A refusal (the bot lost Ban Members, or left the server) is tried
    // again in an hour, so it never holds the head of the line for every other server; anything else, next tick.
    if (!lifted.ok && lifted.status === 403) {
      await ctx.db
        .prepare('UPDATE mod_cases SET expires_at = ? WHERE guild_id = ? AND case_no = ?')
        .bind(nowS + UNBAN_RETRY_S, guildId, row.case_no)
        .run();
      continue;
    }
    if (!lifted.ok && lifted.status !== 404) continue;
    await ctx.db
      .prepare('UPDATE mod_cases SET active = 0 WHERE guild_id = ? AND case_no = ?')
      .bind(guildId, row.case_no)
      .run();
    const act = /** @type {Act} */ ({
      action: 'unban',
      guildId,
      user: { id: String(row.user_id), name: String(row.user_name) },
      mod: { id: 'bot', name: 'DFO Bot' },
      reason: `The ban in case ${row.case_no} ended`,
      config: found?.config,
    });
    const caseNo = await recordCase(ctx.db, act, nowS);
    await postTo(ctx.rest, found?.config?.logChannel, { embeds: [caseCard(act, caseNo)] });
  }
}

/** The panel's tables. */
const views = {
  /** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {URLSearchParams} query */
  async cases(ctx, guildId, query) {
    const before = Number(query.get('before')) || 0;
    const user = query.get('user') ?? '';
    const filters = ['guild_id = ?'];
    const binds = [guildId];
    if (/^\d{17,20}$/.test(user)) {
      filters.push('user_id = ?');
      binds.push(user);
    }
    if (before > 0) {
      filters.push('case_no < ?');
      binds.push(String(before));
    }
    const page = await ctx.db
      .prepare(`SELECT * FROM mod_cases WHERE ${filters.join(' AND ')} ORDER BY case_no DESC LIMIT 50`)
      .bind(...binds)
      .all();
    const rows = (page.results ?? []).map((/** @type {any} */ row) => ({
      caseNo: Number(row.case_no),
      action: `${TITLES[/** @type {Action} */ (row.action)] ?? row.action}${row.active || row.action !== 'warn' ? '' : ' (removed)'}`,
      user: `${row.user_name} (${row.user_id})`,
      mod: String(row.mod_name),
      reason: String(row.reason),
      when: Number(row.created_at),
    }));
    return { rows, next: rows.length === 50 ? `before=${rows[rows.length - 1].caseNo}` : '' };
  },
  /** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId */
  async bans(ctx, guildId) {
    const answer = await ctx.rest.get(`/guilds/${guildId}/bans`, { query: { limit: 100 } });
    if (!answer.ok) return { rows: [], next: '', note: 'The bot lacks Ban Members, or Discord did not answer.' };
    return {
      rows: (answer.json ?? []).map((/** @type {any} */ ban) => ({
        user: `${ban.user?.global_name || ban.user?.username || ''} (${ban.user?.id})`,
        reason: String(ban.reason ?? ''),
      })),
      next: '',
    };
  },
};

/** The panel's acts. Each is checked against the actor's own Discord permissions, as a command is. */
const actions = {
  ...Object.fromEntries(
    /** @type {Action[]} */ (['warn', 'timeout', 'untimeout', 'kick', 'ban', 'unban', 'note']).map((action) => [
      action,
      /** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} input @param {Actor} actor @param {any} config */
      async (ctx, guildId, input, actor, config) => {
        const member = await ctx.rest.get(`/users/${input.user}`);
        const user = member.ok ? member.json : null;
        return actFor(ctx, guildId, actor, config, {
          action,
          userId: String(input.user),
          userName: String(user?.global_name || user?.username || input.user),
          reason: String(input.reason ?? ''),
          duration: String(input.duration ?? ''),
        });
      },
    ]),
  ),
  /** @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} input */
  async unwarn(ctx, guildId, input) {
    return unwarn(ctx, guildId, Number(input.caseNo));
  },
};

/** @type {import('./botRegistry.js').ServerModule} */
export const moderationModule = {
  id: 'moderation',
  commands: MODERATION_COMMANDS,
  command: onCommand,
  minute,
  views,
  actions,
};
