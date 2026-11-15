// @ts-check
// Role menus: members pick their own roles with buttons, a list or reactions. Publishing posts the menu, or edits the
// message it posted before. Every role the bot gives or takes here is one the menu offers, nothing else.

import {
  BOT_PREFIX,
  EPHEMERAL,
  NO_PINGS,
  REPLY,
  botUserId,
  colorOf,
  embed,
  escapeText,
  postTo,
  privateReply,
} from './botKit.js';

/** A menu's emoji as Discord's component takes it: a custom one by id, a plain one by its character. @param {string} text */
export function emojiOf(text) {
  const custom = /^<(a?):(\w+):(\d+)>$/.exec(text.trim());
  if (custom) return { id: custom[3], name: custom[2], animated: custom[1] === 'a' };
  return text.trim() ? { name: text.trim() } : null;
}
/** The emoji as a reaction's address takes it. @param {{ id?: string, name: string }} emoji */
const reactionKey = (emoji) => encodeURIComponent(emoji.id ? `${emoji.name}:${emoji.id}` : emoji.name);
/** Whether a reaction is this option's. @param {any} reacted @param {string} text */
const sameEmoji = (reacted, text) => {
  const want = emojiOf(text);
  return !!want && (want.id ? String(reacted?.id) === want.id : reacted?.name === want.name);
};

/**
 * The message a menu is posted as.
 * @param {any} menu @param {Map<string, string>} roleNames @param {string} accent
 */
export function menuMessage(menu, roleNames, accent) {
  const options = (menu.options ?? []).filter((/** @type {any} */ option) => option.role);
  const labelOf = (/** @type {any} */ option) => (option.label || roleNames.get(option.role) || 'Role').slice(0, 80);
  const card = embed({
    title: menu.title,
    description:
      menu.style === 'reactions'
        ? [
            menu.description,
            ...options.map((/** @type {any} */ option) => `${option.emoji} ${escapeText(labelOf(option))}`),
          ]
            .filter(Boolean)
            .join('\n')
        : menu.description || undefined,
    color: colorOf(accent),
  });
  if (menu.style === 'reactions') return { embeds: [card], components: [] };
  if (menu.style === 'select') {
    return {
      embeds: [card],
      components: [
        {
          type: 1,
          components: [
            {
              type: 3,
              custom_id: `${BOT_PREFIX}rolemenus:${menu.name}`,
              placeholder: 'Choose your roles',
              min_values: 0,
              max_values: menu.mode === 'unique' ? 1 : Math.max(1, options.length),
              options: options.map((/** @type {any} */ option) => ({
                value: option.role,
                label: labelOf(option),
                ...(emojiOf(option.emoji ?? '') ? { emoji: emojiOf(option.emoji) } : {}),
              })),
            },
          ],
        },
      ],
    };
  }
  const buttons = options.map((/** @type {any} */ option) => ({
    type: 2,
    style: 2,
    custom_id: `${BOT_PREFIX}rolemenus:${menu.name}:${option.role}`,
    label: labelOf(option),
    ...(emojiOf(option.emoji ?? '') ? { emoji: emojiOf(option.emoji) } : {}),
  }));
  const rows = [];
  for (let at = 0; at < buttons.length; at += 5) rows.push({ type: 1, components: buttons.slice(at, at + 5) });
  return { embeds: [card], components: rows };
}

/**
 * Change one member's roles within a menu: `chosen` the roles they want of it. Answers what changed.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {string} userId @param {string[]} has
 * @param {any} menu @param {string[]} chosen @param {'press' | 'pick'} how a press toggles one role; a pick sets the list
 */
export async function applyChoice(ctx, guildId, userId, has, menu, chosen, how) {
  const offered = (menu.options ?? []).map((/** @type {any} */ option) => option.role).filter(Boolean);
  const valid = chosen.filter((role) => offered.includes(role));
  let give = [];
  let take = [];
  if (how === 'press') {
    const role = valid[0];
    if (!role) return { give, take };
    if (has.includes(role)) take = menu.mode === 'keep' ? [] : [role];
    else give = [role];
    if (give.length && menu.mode === 'unique') take = offered.filter((other) => other !== role && has.includes(other));
  } else {
    give = valid.filter((role) => !has.includes(role));
    take = menu.mode === 'keep' ? [] : offered.filter((role) => has.includes(role) && !valid.includes(role));
  }
  for (const role of give)
    await ctx.rest.put(`/guilds/${guildId}/members/${userId}/roles/${role}`, undefined, {
      reason: `Role menu ${menu.name}`,
    });
  for (const role of take)
    await ctx.rest.del(`/guilds/${guildId}/members/${userId}/roles/${role}`, { reason: `Role menu ${menu.name}` });
  return { give, take };
}

/** @param {{ give: string[], take: string[] }} change */
const changeWords = (change) => {
  const parts = [];
  if (change.give.length) parts.push(`Given: ${change.give.map((role) => `<@&${role}>`).join(' ')}.`);
  if (change.take.length) parts.push(`Taken: ${change.take.map((role) => `<@&${role}>`).join(' ')}.`);
  return parts.join(' ') || 'Nothing changed.';
};

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async MESSAGE_REACTION_ADD(ctx, data, config) {
    await onReaction(ctx, data, config, true);
  },
  async MESSAGE_REACTION_REMOVE(ctx, data, config) {
    await onReaction(ctx, data, config, false);
  },
};

/** @param {import('./botKit.js').BotCtx} ctx @param {any} data @param {any} config @param {boolean} added */
async function onReaction(ctx, data, config, added) {
  const post = await ctx.db
    .prepare('SELECT name FROM rolemenu_posts WHERE message_id = ? AND guild_id = ?')
    .bind(String(data.message_id), String(data.guild_id))
    .first();
  if (!post) return;
  const userId = String(data.user_id);
  if (userId === (await botUserId(ctx.rest, String(ctx.env.DISCORD_BOT_TOKEN ?? '')))) return;
  const menu = (config.menus ?? []).find((/** @type {any} */ candidate) => candidate.name === post.name);
  const option = (menu?.options ?? []).find(
    (/** @type {any} */ candidate) => candidate.role && sameEmoji(data.emoji, candidate.emoji ?? ''),
  );
  if (!menu || !option) return;
  const member = await ctx.rest.get(`/guilds/${data.guild_id}/members/${userId}`);
  const has = member.ok ? (member.json?.roles ?? []).map(String) : [];
  if (added && !has.includes(option.role))
    await applyChoice(ctx, String(data.guild_id), userId, has, menu, [option.role], 'press');
  if (!added && has.includes(option.role) && menu.mode !== 'keep')
    await applyChoice(ctx, String(data.guild_id), userId, has, menu, [option.role], 'press');
}

/** A button pressed or a list picked. @param {import('./botKit.js').BotCtx} ctx @param {any} interaction @param {string[]} words @param {any} config */
async function onComponent(ctx, interaction, words, config) {
  const menu = (config.menus ?? []).find((/** @type {any} */ candidate) => candidate.name === words[0]);
  if (!menu) return privateReply('This menu is no longer offered.');
  const guildId = String(interaction.guild_id);
  const userId = String(interaction.member?.user?.id ?? '');
  const has = (interaction.member?.roles ?? []).map(String);
  const change = words[1]
    ? await applyChoice(ctx, guildId, userId, has, menu, [words[1]], 'press')
    : await applyChoice(ctx, guildId, userId, has, menu, (interaction.data?.values ?? []).map(String), 'pick');
  return { type: REPLY.MESSAGE, data: { content: changeWords(change), flags: EPHEMERAL, allowed_mentions: NO_PINGS } };
}

/** Post a menu, or edit the message it was posted as. @param {import('./botKit.js').BotCtx} ctx @param {string} guildId @param {any} input @param {any} actor @param {any} config */
async function publish(ctx, guildId, input, actor, config) {
  const menu = (config.menus ?? []).find((/** @type {any} */ candidate) => candidate.name === input.name);
  if (!menu) return { ok: false, message: `There is no menu named ${input.name}. Save it first.` };
  if (!menu.channel) return { ok: false, message: "Choose the menu's channel first." };
  if (!(menu.options ?? []).some((/** @type {any} */ option) => option.role))
    return { ok: false, message: 'Add at least one role first.' };
  if (
    menu.style === 'reactions' &&
    menu.options.some((/** @type {any} */ option) => option.role && !emojiOf(option.emoji ?? ''))
  ) {
    return { ok: false, message: 'Every role needs an emoji in a reactions menu.' };
  }
  const snap = await ctx.snapshot(guildId);
  const core = await ctx.config(guildId, 'core');
  const message = menuMessage(
    menu,
    new Map((snap?.roles ?? []).map((role) => [role.id, role.name])),
    core?.config?.accent ?? '#8a5a2b',
  );
  const before = await ctx.db
    .prepare('SELECT channel_id, message_id FROM rolemenu_posts WHERE guild_id = ? AND name = ?')
    .bind(guildId, menu.name)
    .first();
  let messageId = '';
  if (before && before.channel_id === menu.channel) {
    const edited = await ctx.rest.patch(`/channels/${menu.channel}/messages/${before.message_id}`, message);
    if (edited.ok) messageId = String(before.message_id);
  }
  if (!messageId) {
    const posted = await postTo(ctx.rest, menu.channel, message);
    if (!posted) return { ok: false, message: 'The bot could not post in that channel.' };
    messageId = String(posted.id);
  }
  await ctx.db
    .prepare('INSERT OR REPLACE INTO rolemenu_posts (guild_id, name, channel_id, message_id) VALUES (?, ?, ?, ?)')
    .bind(guildId, menu.name, menu.channel, messageId)
    .run();
  if (menu.style === 'reactions') {
    for (const option of menu.options.filter((/** @type {any} */ candidate) => candidate.role)) {
      const emoji = emojiOf(option.emoji);
      if (emoji)
        await ctx.rest.put(
          `/channels/${menu.channel}/messages/${messageId}/reactions/${reactionKey(emoji)}/@me`,
          undefined,
        );
    }
  }
  return { ok: true, message: before ? 'The menu was updated.' : 'The menu was posted.' };
}

/** @type {import('./botRegistry.js').ServerModule} */
export const roleMenusModule = { id: 'rolemenus', events, component: onComponent, actions: { publish } };
