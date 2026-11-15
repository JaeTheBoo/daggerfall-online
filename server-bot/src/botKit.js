// @ts-check
// What every bot module is handed and builds with: the context it runs in, Discord's reply shapes, words filled into
// a template, durations, and the checks a moderation act needs. A module that acts through another (auto-mod's
// warning is a moderation case) calls that module's exported function, so the act is the same wherever it starts.

import { avatarUrl, escapeText, serverIconUrl } from '../../src/bot/messageLaw.js';
import { readConfig } from './botStore.js';

export const TYPE = Object.freeze({ PING: 1, COMMAND: 2, COMPONENT: 3, AUTOCOMPLETE: 4, MODAL: 5 });
export const REPLY = Object.freeze({ PONG: 1, MESSAGE: 4, DEFERRED: 5, UPDATE: 7, CHOICES: 8, MODAL: 9 });
export const EPHEMERAL = 1 << 6;
/** No message the bot sends pings anyone unless a module names who. */
export const NO_PINGS = Object.freeze({ parse: [] });
/** The custom id prefix of everything the bot draws: `bot:<module>:<words>`. */
export const BOT_PREFIX = 'bot:';

/**
 * Module settings read once and kept a while. The Gateway object keeps them until the panel saves; a Worker isolate
 * cannot hear the save, so it keeps them only briefly.
 * @param {any} db @param {() => number} now @param {number} ttlMs
 */
export function createConfigCache(db, now, ttlMs) {
  /** @type {Map<string, { value: any, at: number }>} */
  const kept = new Map();
  return {
    /** @param {string} guildId @param {string} moduleId */
    async get(guildId, moduleId) {
      const key = `${guildId}:${moduleId}`;
      const hit = kept.get(key);
      if (hit && now() - hit.at < ttlMs) return hit.value;
      const value = await readConfig(db, guildId, moduleId);
      if (kept.size > 5_000) kept.clear();
      kept.set(key, { value, at: now() });
      return value;
    },
    /** @param {string} guildId @param {string} moduleId */
    forget(guildId, moduleId) {
      kept.delete(`${guildId}:${moduleId}`);
    },
  };
}

/** The context a module runs in. `cache` and `memory` exist only in the Gateway object; `later` outlives the answer.
 * @typedef {{ env: any, db: any, rest: import('./botRest.js').Rest, now: () => number, log: (line: string) => void,
 *   config: (guildId: string, moduleId: string) => Promise<{ config: any, enabled: boolean } | null>,
 *   snapshot: (guildId: string) => Promise<import('./botStore.js').Snapshot | null>,
 *   later: (work: Promise<any>) => void, cache?: import('./botCache.js').Cache, memory?: Map<string, any> }} BotCtx
 */
/** A private answer that pings no one. @param {string} content @param {any[]} [components] */
export const privateReply = (content, components = []) => ({
  type: REPLY.MESSAGE,
  data: { content, flags: EPHEMERAL, allowed_mentions: NO_PINGS, ...(components.length ? { components } : {}) },
});

/** A public answer that pings no one. @param {any} data */
export const publicReply = (data) => ({ type: REPLY.MESSAGE, data: { allowed_mentions: NO_PINGS, ...data } });

/** An embed with the bot's edge colour. @param {{ title?: string, description?: string, color?: number,
 *  fields?: Array<{ name: string, value: string, inline?: boolean }>, footer?: string, timestamp?: number }} card */
export function embed(card) {
  return {
    ...(card.title ? { title: card.title.slice(0, 256) } : {}),
    ...(card.description ? { description: card.description.slice(0, 4000) } : {}),
    color: card.color ?? 0x8a5a2b,
    ...(card.fields?.length
      ? {
          fields: card.fields.slice(0, 25).map((field) => ({
            name: field.name.slice(0, 256) || '-',
            value: field.value.slice(0, 1024) || '-',
            inline: !!field.inline,
          })),
        }
      : {}),
    ...(card.footer ? { footer: { text: card.footer.slice(0, 2048) } } : {}),
    ...(card.timestamp ? { timestamp: new Date(card.timestamp).toISOString() } : {}),
  };
}

/** An emoji as Discord's components take it: a custom one by id, a plain one by its character. @param {string} text */
export function emojiOf(text) {
  const custom = /^<(a?):(\w+):(\d+)>$/.exec(text.trim());
  if (custom) return { id: custom[3], name: custom[2], animated: custom[1] === 'a' };
  return text.trim() ? { name: text.trim() } : null;
}
/** `#8a5a2b` as Discord's colour number, or the bot's own. @param {string} hex */
export const colorOf = (hex) => (/^#[0-9a-fA-F]{6}$/.test(hex) ? parseInt(hex.slice(1), 16) : 0x8a5a2b);

export { escapeText };

/**
 * The placeholder values a message about one member fills in, as plain text: the message law escapes them.
 * @param {import('./botStore.js').Snapshot | null} snap @param {any} user
 * @returns {Record<string, string>}
 */
export const memberVars = (snap, user) => ({
  user: `<@${user?.id}>`,
  name: String(user?.global_name || user?.username || user?.id || 'Member'),
  server: snap?.name || 'the server',
  count: (snap?.memberCount ?? 0).toLocaleString('en'),
  avatar: avatarUrl(user),
  server_icon: serverIconUrl(snap?.guildId, snap?.icon),
});

/**
 * Fill `{name}` slots in a module's template with the values given. Unknown slots stay as written, so a typo shows.
 * @param {string} template @param {Record<string, string | number>} values
 */
export function fillTemplate(template, values) {
  return String(template).replace(/\{([a-z.]+)\}/g, (whole, key) => (key in values ? String(values[key]) : whole));
}

const UNIT_S = Object.freeze({ s: 1, m: 60, h: 3600, d: 86_400, w: 604_800 });

/** "90s", "10m", "2h", "1d12h", "1w" as seconds, or null. @param {string} text */
export function parseDuration(text) {
  const clean = String(text ?? '')
    .trim()
    .toLowerCase()
    .replace(/\s+/g, '');
  if (!/^(\d{1,6}[smhdw])+$/.test(clean)) return null;
  let total = 0;
  for (const part of clean.matchAll(/(\d{1,6})([smhdw])/g))
    total += Number(part[1]) * UNIT_S[/** @type {'s'} */ (part[2])];
  return total > 0 ? total : null;
}

/** Seconds as a person says them: "2 hours", "1 day 6 hours". @param {number} seconds */
export function durationWords(seconds) {
  const out = [];
  let left = Math.max(0, Math.round(seconds));
  for (const [name, size] of /** @type {Array<[string, number]>} */ ([
    ['week', 604_800],
    ['day', 86_400],
    ['hour', 3600],
    ['minute', 60],
    ['second', 1],
  ])) {
    const count = Math.floor(left / size);
    if (count > 0) out.push(`${count} ${name}${count === 1 ? '' : 's'}`);
    left -= count * size;
    if (out.length === 2) break;
  }
  return out.join(' ') || '0 seconds';
}

/** When Discord made the thing with this id, in ms. @param {string} id */
export const snowflakeTime = (id) => Number((BigInt(id) >> 22n) + 1420070400000n);

/** Whether a permission string from Discord holds the bit. @param {unknown} perms @param {bigint} bit */
export function holds(perms, bit) {
  try {
    const have = BigInt(String(perms ?? '0'));
    return (have & (1n << 3n)) !== 0n || (have & bit) === bit;
  } catch {
    return false;
  }
}

/**
 * A member's highest role position in the server, from the snapshot's roles.
 * @param {ReadonlyArray<{ id: string, position: number }>} roles @param {ReadonlyArray<string>} memberRoles
 */
export function topPosition(roles, memberRoles) {
  const position = new Map(roles.map((role) => [role.id, role.position]));
  return Math.max(0, ...memberRoles.map((id) => position.get(id) ?? 0));
}

/** How long the Gateway object's memory keeps a key no one has touched: past every window a module holds there (a
 *  level cooldown at most ten minutes, a flood window at most a minute). */
export const MEMORY_KEEP_MS = 15 * 60_000;

/**
 * Let go of the keys the Gateway object's memory holds past their use, so it does not grow with every member who ever
 * posted. A key's age is its newest time: a number, or the newest `at` of a list.
 * @param {Map<string, any>} memory @param {number} nowMs @param {number} [keepMs]
 */
export function pruneMemory(memory, nowMs, keepMs = MEMORY_KEEP_MS) {
  for (const [key, held] of memory) {
    const newest = Array.isArray(held)
      ? Math.max(0, ...held.map((entry) => Number(entry?.at) || 0))
      : Number(held) || 0;
    if (nowMs - newest > keepMs) memory.delete(key);
  }
}

/** @type {Map<string, string>} */
const botIds = new Map();
/** The bot's own user id, asked once an isolate. @param {import('./botRest.js').Rest} rest @param {string} token */
export async function botUserId(rest, token) {
  const hit = botIds.get(token);
  if (hit) return hit;
  const answer = await rest.get('/users/@me');
  const id = answer.ok ? String(answer.json?.id ?? '') : '';
  if (id) botIds.set(token, id);
  return id;
}

/**
 * Send a member a direct message. Answers whether Discord delivered it; a member who takes no DMs is not an error.
 * @param {import('./botRest.js').Rest} rest @param {string} userId @param {any} payload
 */
export async function directMessage(rest, userId, payload) {
  const channel = await rest.post('/users/@me/channels', { recipient_id: userId });
  if (!channel.ok || !channel.json?.id) return false;
  const sent = await rest.post(`/channels/${channel.json.id}/messages`, { allowed_mentions: NO_PINGS, ...payload });
  return sent.ok;
}

/**
 * Post in a channel the settings name. A channel left empty posts nothing.
 * @param {import('./botRest.js').Rest} rest @param {string} channelId @param {any} payload
 */
export async function postTo(rest, channelId, payload) {
  if (!/^\d{5,25}$/.test(String(channelId ?? ''))) return null;
  const answer = await rest.post(`/channels/${channelId}/messages`, { allowed_mentions: NO_PINGS, ...payload });
  return answer.ok ? answer.json : null;
}

/** How a user is named in a log line: their name and id, so a later rename still finds them. @param {any} user */
export const userLabel = (user) =>
  `${escapeText(user?.global_name || user?.username || 'Unknown')} (${user?.id ?? '?'})`;

/**
 * The answer to an interaction whose work runs past Discord's three seconds: a deferral now, the result drawn later
 * through the interaction's own token.
 * @param {BotCtx} ctx @param {any} interaction @param {() => Promise<any>} work answers the message's data
 * @param {{ ephemeral?: boolean }} [o]
 */
export function deferred(ctx, interaction, work, { ephemeral = true } = {}) {
  ctx.later(
    (async () => {
      let data;
      try {
        data = await work();
      } catch (e) {
        ctx.log(`[bot] a deferred answer failed: ${/** @type {any} */ (e)?.message ?? e}`);
        data = { content: 'Something went wrong. Try again in a minute.' };
      }
      await ctx.rest.call('PATCH', `/webhooks/${interaction.application_id}/${interaction.token}/messages/@original`, {
        json: { allowed_mentions: NO_PINGS, ...data },
      });
    })(),
  );
  return { type: REPLY.DEFERRED, data: ephemeral ? { flags: EPHEMERAL } : {} };
}

/** An option's value from a slash command, by name. @param {any} interaction @param {string} name */
export function optionOf(interaction, name) {
  /** @param {any[]} list @returns {any} */
  const find = (list) => {
    for (const option of list ?? []) {
      if (option.name === name && 'value' in option) return option.value;
      const deeper = find(option.options);
      if (deeper !== undefined) return deeper;
    }
    return undefined;
  };
  return find(interaction?.data?.options);
}

/** The subcommand a slash command was used with, or ''. @param {any} interaction */
export const subcommandOf = (interaction) =>
  String((interaction?.data?.options ?? []).find((option) => option.type === 1)?.name ?? '');
