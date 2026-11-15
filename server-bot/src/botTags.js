// @ts-check
// Tags: saved answers called up with the prefix in chat (!rules) or with /tag, whose name list Discord fills in as the
// member types. A tag can be kept to some roles.

import { messagePayload, payloadEmpty } from '../../src/bot/messageLaw.js';
import { REPLY, memberVars, optionOf, postTo, privateReply, publicReply } from './botKit.js';

/** @param {any} config @param {string} name */
const tagNamed = (config, name) =>
  (config.tags ?? []).find((/** @type {any} */ tag) => tag.name === name.toLowerCase());
/** @param {any} tag @param {string[]} roles */
const allowed = (tag, roles) =>
  !(tag.roles ?? []).filter(Boolean).length || roles.some((role) => tag.roles.includes(role));

/**
 * The message a tag answers with, for the member who called it.
 * @param {any} tag @param {any} user @param {import('./botStore.js').Snapshot | null} snap @param {number} nowMs
 */
export const tagMessage = (tag, user, snap, nowMs) => messagePayload(tag.reply, memberVars(snap, user), nowMs);

/** @type {import('./botRegistry.js').ServerModule['events']} */
const events = {
  async MESSAGE_CREATE(ctx, data, config) {
    if (!config.prefix || data.author?.bot || !data.member) return;
    const content = String(data.content ?? '');
    if (!content.startsWith(config.prefix)) return;
    const name = content.slice(config.prefix.length).split(/\s/)[0] ?? '';
    const tag = name && tagNamed(config, name);
    if (!tag || !allowed(tag, (data.member.roles ?? []).map(String))) return;
    const payload = tagMessage(tag, data.author, await ctx.snapshot(String(data.guild_id)), ctx.now());
    if (payloadEmpty(payload)) return;
    await postTo(ctx.rest, String(data.channel_id), {
      ...payload,
      message_reference: { message_id: String(data.id), fail_if_not_exists: false },
    });
  },
};

/** /tag, and the names Discord offers while it is typed. @param {import('./botKit.js').BotCtx} ctx @param {any} interaction @param {any} config */
async function onCommand(ctx, interaction, config) {
  const typed = String(optionOf(interaction, 'name') ?? '');
  if (interaction.type === 4) {
    const choices = (config.tags ?? [])
      .filter((/** @type {any} */ tag) => tag.name.includes(typed.toLowerCase()))
      .slice(0, 25)
      .map((/** @type {any} */ tag) => ({ name: tag.name, value: tag.name }));
    return { type: REPLY.CHOICES, data: { choices } };
  }
  const tag = tagNamed(config, typed);
  if (!tag) return privateReply('There is no tag by that name.');
  if (!allowed(tag, (interaction.member?.roles ?? []).map(String)))
    return privateReply('Your roles cannot use that tag.');
  const snap = await ctx.snapshot(String(interaction.guild_id));
  const payload = tagMessage(tag, interaction.member?.user ?? {}, snap, ctx.now());
  return payloadEmpty(payload) ? privateReply('That tag has no answer yet.') : publicReply(payload);
}

/** @type {import('./botRegistry.js').ServerModule} */
export const tagsModule = {
  id: 'tags',
  commands: [
    {
      name: 'tag',
      description: 'Show a saved answer',
      type: 1,
      contexts: [0],
      options: [{ type: 3, name: 'name', description: 'Which', required: true, autocomplete: true, max_length: 32 }],
    },
  ],
  command: onCommand,
  events,
};
