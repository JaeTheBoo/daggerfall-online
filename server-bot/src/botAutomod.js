// @ts-check
// Auto-mod. Two layers. Discord's own AutoMod blocks words, spam and mass mentions before anyone sees them; the bot
// keeps its rules (named "DFO: ...") in step with the settings each time they are saved, and leaves rules made by
// hand alone. The bot's own filters read each message on the Gateway for what AutoMod cannot: invites, links,
// capitals, emoji, floods and repeats. A warning or a time-out is a moderation case like any other.

import { botUserId, embed, escapeText, postTo } from './botKit.js';
import { moderate } from './botModeration.js';
import { PERM, basePermissions } from '../../src/bot/botAccessLaw.js';

export const RULE_PREFIX = 'DFO: ';
const AUTOMOD = Object.freeze({ KEYWORD: 1, SPAM: 3, PRESET: 4, MENTIONS: 5 });
const ACTION = Object.freeze({ BLOCK: 1, ALERT: 2, TIMEOUT: 3 });
/** How far back the flood and repeat filters look, at most. */
export const WINDOW_MS = 60_000;
export const REPEAT_COUNT = 3;
export const REPEAT_MS = 30_000;
/** A message must be this long before its capitals count. */
export const CAPS_MIN_LETTERS = 12;

const INVITE = /(?:discord(?:app)?\.com\/invite|discord\.gg)\/[\w-]+/i;
const LINK = /https?:\/\/([^\s/<>]+)/gi;
const EMOJI = /<a?:\w+:\d+>|\p{Extended_Pictographic}/gu;

/**
 * The AutoMod rules the settings ask for, by name. A rule not asked for is absent, so saving removes it.
 * @param {any} config @param {boolean} on
 */
export function wantedRules(config, on) {
  if (!on) return new Map();
  const exempt = {
    exempt_roles: (config.exemptRoles ?? []).filter(Boolean).slice(0, 20),
    exempt_channels: (config.exemptChannels ?? []).filter(Boolean).slice(0, 50),
  };
  const alert = config.alertChannel ? [{ type: ACTION.ALERT, metadata: { channel_id: config.alertChannel } }] : [];
  const block = {
    type: ACTION.BLOCK,
    metadata: { custom_message: "This message was blocked by the server's auto-mod." },
  };
  const timeout = { type: ACTION.TIMEOUT, metadata: { duration_seconds: (config.timeoutMinutes ?? 10) * 60 } };
  /** @type {Map<string, any>} */
  const rules = new Map();
  /** @param {string} name @param {number} trigger @param {any} metadata @param {any[]} actions */
  const add = (name, trigger, metadata, actions) =>
    rules.set(`${RULE_PREFIX}${name}`, {
      name: `${RULE_PREFIX}${name}`,
      event_type: 1,
      trigger_type: trigger,
      trigger_metadata: metadata,
      actions,
      enabled: true,
      ...exempt,
    });
  const words = (config.words ?? []).map((/** @type {string} */ word) => word.trim()).filter(Boolean);
  if (words.length) add('Blocked words', AUTOMOD.KEYWORD, { keyword_filter: words }, [block, ...alert]);
  const presets = [config.profanity && 1, config.sexual && 2, config.slurs && 3].filter(Boolean);
  if (presets.length) add('Word lists', AUTOMOD.PRESET, { presets }, [block, ...alert]);
  if (config.mentionLimit > 0) {
    add(
      'Mentions',
      AUTOMOD.MENTIONS,
      { mention_total_limit: config.mentionLimit, mention_raid_protection_enabled: true },
      [block, ...alert, timeout],
    );
  }
  if (config.spam) add('Spam', AUTOMOD.SPAM, {}, [block, ...alert]);
  return rules;
}

/**
 * Bring the server's "DFO:" rules in step with the settings: made, changed or deleted. Answers what it did, in words.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} config @param {boolean} on
 */
export async function syncRules(ctx, guildId, config, on) {
  const path = `/guilds/${guildId}/auto-moderation/rules`;
  const existing = await ctx.rest.get(path);
  if (!existing.ok) return "Discord's AutoMod was not updated: the bot needs Manage Server.";
  const ours = new Map(
    (existing.json ?? [])
      .filter((/** @type {any} */ rule) => String(rule.name).startsWith(RULE_PREFIX))
      .map((/** @type {any} */ rule) => [rule.name, rule]),
  );
  const wanted = wantedRules(config, on);
  const problems = [];
  for (const [name, rule] of wanted) {
    const have = ours.get(name);
    const done = have
      ? await ctx.rest.patch(`${path}/${have.id}`, rule, { reason: 'Auto-mod settings saved' })
      : await ctx.rest.post(path, rule, { reason: 'Auto-mod settings saved' });
    if (!done.ok) problems.push(`${name.slice(RULE_PREFIX.length)}: ${/** @type {any} */ (done).message}`);
  }
  for (const [name, rule] of ours) {
    if (!wanted.has(name)) await ctx.rest.del(`${path}/${rule.id}`, { reason: 'Auto-mod settings saved' });
  }
  if (problems.length) return `Some AutoMod rules were refused: ${problems.join('; ')}`;
  return wanted.size
    ? `Discord's AutoMod has ${wanted.size} DFO rule${wanted.size === 1 ? '' : 's'}.`
    : "Discord's AutoMod has no DFO rules.";
}

/** @param {string} host @param {string[]} allowed */
const allowedHost = (host, allowed) => allowed.some((site) => host === site || host.endsWith(`.${site}`));

/**
 * What a message breaks, first match, or null. Flood and repeats read the member's recent messages from `seen`.
 * @param {any} config @param {string} content @param {Array<{ at: number, words: string }>} seen @param {number} now
 * @returns {{ filter: string, why: string } | null}
 */
export function breaks(config, content, seen, now) {
  if (config.invites !== 'off' && INVITE.test(content)) return { filter: 'invites', why: 'an invite link' };
  if (config.links !== 'off') {
    const allowed = (config.allowedSites ?? []).map((/** @type {string} */ site) => site.toLowerCase());
    for (const match of content.matchAll(LINK)) {
      const host = match[1].toLowerCase().replace(/:\d+$/, '');
      if (!allowedHost(host, allowed)) return { filter: 'links', why: `a link to ${host}` };
    }
  }
  if (config.caps !== 'off') {
    const letters = content.replace(/[^\p{L}]/gu, '');
    const upper = letters.replace(/[^\p{Lu}]/gu, '').length;
    if (letters.length >= CAPS_MIN_LETTERS && (upper * 100) / letters.length >= config.capsPercent) {
      return { filter: 'caps', why: 'too many capitals' };
    }
  }
  if (config.emoji !== 'off' && (content.match(EMOJI) ?? []).length >= config.emojiMax)
    return { filter: 'emoji', why: 'too many emoji' };
  if (
    config.flood !== 'off' &&
    seen.filter((entry) => now - entry.at <= config.floodSeconds * 1000).length >= config.floodCount
  ) {
    return { filter: 'flood', why: 'too many messages too fast' };
  }
  const words = content.trim().toLowerCase();
  if (
    config.repeats !== 'off' &&
    words &&
    seen.filter((entry) => now - entry.at <= REPEAT_MS && entry.words === words).length >= REPEAT_COUNT
  ) {
    return { filter: 'repeats', why: 'the same message again' };
  }
  return null;
}

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async MESSAGE_CREATE(ctx, data, config) {
    if (!data.guild_id || data.author?.bot || data.webhook_id || !data.member) return;
    const guildId = String(data.guild_id);
    const channelId = String(data.channel_id);
    const roles = (data.member.roles ?? []).map(String);
    if (
      (config.exemptChannels ?? []).includes(channelId) ||
      roles.some((/** @type {string} */ id) => (config.exemptRoles ?? []).includes(id))
    )
      return;
    const snap = await ctx.snapshot(guildId);
    if (!snap) return;
    const userId = String(data.author.id);
    const perms = basePermissions(
      { id: guildId, owner_id: snap.ownerId, roles: snap.roles },
      { user_id: userId, roles },
    );
    if ((perms & PERM.MANAGE_MESSAGES) !== 0n) return;
    // Each member's recent messages, held in the Gateway object's memory: a flood is a matter of seconds.
    const memory = ctx.memory ?? new Map();
    const key = `automod:${guildId}:${userId}`;
    const now = ctx.now();
    const seen = /** @type {Array<{ at: number, words: string }>} */ (memory.get(key) ?? []).filter(
      (entry) => now - entry.at <= WINDOW_MS,
    );
    const content = String(data.content ?? '');
    const broken = breaks(config, content, seen, now);
    seen.push({ at: now, words: content.trim().toLowerCase() });
    memory.set(key, seen.slice(-40));
    if (!broken) return;
    const response = config[broken.filter];
    await ctx.rest.del(`/channels/${channelId}/messages/${data.id}`, { reason: `Auto-mod: ${broken.why}` });
    const name = String(data.author.global_name || data.author.username || userId);
    if (response === 'warn' || response === 'timeout') {
      const moderation = await ctx.config(guildId, 'moderation');
      const botId = await botUserId(ctx.rest, String(ctx.env.DISCORD_BOT_TOKEN ?? ''));
      await moderate(ctx, {
        action: response,
        guildId,
        user: { id: userId, name },
        mod: { id: botId || 'bot', name: 'Auto-mod' },
        reason: `Auto-mod: ${broken.why}`,
        durationS: response === 'timeout' ? config.timeoutMinutes * 60 : 0,
        config: moderation?.config ?? {},
      });
    }
    await postTo(ctx.rest, config.alertChannel, {
      embeds: [
        embed({
          title: 'Auto-mod',
          color: 0xd9a33c,
          description: `Deleted a message by ${escapeText(name)} (${userId}) in <#${channelId}>: ${broken.why}.`,
          fields: [{ name: 'Words', value: escapeText(content).slice(0, 1000) || '*(no words)*' }],
          timestamp: now,
        }),
      ],
    });
  },
};

/** @type {import('./botRegistry.js').ServerModule} */
export const automodModule = {
  id: 'automod',
  events,
  saved: (ctx, guildId, config, enabled) => syncRules(ctx, guildId, config, enabled),
};
