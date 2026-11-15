// @ts-check
// Polls and suggestions. A poll is Discord's own, so Discord counts it and shows the result. A suggestion is a card
// with two reactions to vote by and two buttons staff press to take it or decline it; the card itself carries its
// state, so nothing is stored.

import { BOT_PREFIX, REPLY, embed, escapeText, holds, optionOf, postTo, privateReply } from './botKit.js';

const MANAGE_MESSAGES = 1n << 13n;
export const POLL_HOURS_MAX = 768;

/**
 * Post one of Discord's polls. Answers come one a line, or split by `;` or `|`.
 * @param {import('./botKit.js').BotCtx} ctx @param {string} channelId
 * @param {{ question: string, answers: string, hours: number, many: boolean }} ask
 */
export async function postPoll(ctx, channelId, ask) {
  const answers = ask.answers
    .split(/[\n;|]/)
    .map((answer) => answer.trim())
    .filter(Boolean)
    .slice(0, 10);
  if (!ask.question.trim()) return { ok: false, message: 'Ask a question.' };
  if (answers.length < 2) return { ok: false, message: 'Give two to ten answers.' };
  const posted = await postTo(ctx.rest, channelId, {
    poll: {
      question: { text: ask.question.trim().slice(0, 300) },
      answers: answers.map((answer) => ({ poll_media: { text: answer.slice(0, 55) } })),
      duration: Math.max(1, Math.min(POLL_HOURS_MAX, Math.round(ask.hours))),
      allow_multiselect: ask.many,
    },
  });
  return posted
    ? { ok: true, message: 'The poll is up.' }
    : { ok: false, message: 'The bot could not post a poll there. It needs Send Polls.' };
}

/** @param {string} status @param {string} by */
const statusCard = (status, by) =>
  status === 'taken' ? { color: 0x2c7341, line: `Taken by ${by}.` } : { color: 0xb91309, line: `Declined by ${by}.` };

/** @param {import('./botKit.js').BotCtx} ctx @param {any} interaction @param {any} config */
async function onCommand(ctx, interaction, config) {
  if (interaction.data?.name === 'poll') {
    if (!holds(interaction.member?.permissions, MANAGE_MESSAGES))
      return privateReply('You need Manage Messages for polls.');
    const done = await postPoll(ctx, String(interaction.channel_id), {
      question: String(optionOf(interaction, 'question') ?? ''),
      answers: String(optionOf(interaction, 'answers') ?? ''),
      hours: Number(optionOf(interaction, 'hours') ?? 24),
      many: optionOf(interaction, 'many') === true,
    });
    return privateReply(done.message);
  }
  const user = interaction.member?.user ?? {};
  const idea = String(optionOf(interaction, 'idea') ?? '').trim();
  if (!idea) return privateReply('Write your idea.');
  if (!config.channel) return privateReply('Suggestions have no channel yet. Ask a manager to choose one.');
  const posted = await postTo(ctx.rest, config.channel, {
    embeds: [
      embed({
        title: 'Suggestion',
        description: escapeText(idea).slice(0, 3000),
        footer: `From ${user.global_name || user.username || 'a member'} (${user.id})`,
      }),
    ],
    components: [
      {
        type: 1,
        components: [
          { type: 2, style: 3, label: 'Take it', custom_id: `${BOT_PREFIX}suggest:taken` },
          { type: 2, style: 4, label: 'Decline', custom_id: `${BOT_PREFIX}suggest:declined` },
        ],
      },
    ],
  });
  if (!posted) return privateReply('The bot could not post in the suggestions channel.');
  for (const emoji of ['👍', '👎']) {
    await ctx.rest.put(
      `/channels/${config.channel}/messages/${posted.id}/reactions/${encodeURIComponent(emoji)}/@me`,
      undefined,
    );
  }
  return privateReply('Your suggestion is posted.');
}

/** Staff take or decline a suggestion; the card changes for everyone. @param {import('./botKit.js').BotCtx} ctx @param {any} interaction @param {string[]} words */
async function onComponent(ctx, interaction, words) {
  if (!holds(interaction.member?.permissions, MANAGE_MESSAGES))
    return privateReply('Only staff can mark a suggestion.');
  const before = interaction.message?.embeds?.[0] ?? {};
  const user = interaction.member?.user ?? {};
  const status = statusCard(words[0], escapeText(String(user.global_name || user.username || 'staff')));
  return {
    type: REPLY.UPDATE,
    data: {
      embeds: [{ ...before, color: status.color, fields: [{ name: 'Status', value: status.line }] }],
      components: [],
      allowed_mentions: { parse: [] },
    },
  };
}

/** @type {import('./botRegistry.js').ServerModule} */
export const pollsModule = {
  id: 'polls',
  commands: [
    {
      name: 'poll',
      description: 'Start a poll in this channel',
      type: 1,
      contexts: [0],
      default_member_permissions: String(MANAGE_MESSAGES),
      options: [
        { type: 3, name: 'question', description: 'The question', required: true, max_length: 300 },
        { type: 3, name: 'answers', description: 'Two to ten answers, split by ;', required: true, max_length: 600 },
        {
          type: 4,
          name: 'hours',
          description: 'Open for how many hours',
          required: false,
          min_value: 1,
          max_value: POLL_HOURS_MAX,
        },
        { type: 5, name: 'many', description: 'Allow more than one answer', required: false },
      ],
    },
  ],
  command: onCommand,
  actions: {
    start: (ctx, guildId, input) =>
      input.channel
        ? postPoll(ctx, String(input.channel), {
            question: String(input.question),
            answers: String(input.answers),
            hours: Number(input.hours),
            many: !!input.many,
          })
        : Promise.resolve({ ok: false, message: 'Choose a channel.' }),
  },
};

/** @type {import('./botRegistry.js').ServerModule} */
export const suggestModule = {
  id: 'suggest',
  commands: [
    {
      name: 'suggest',
      description: 'Suggest an idea',
      type: 1,
      contexts: [0],
      options: [{ type: 3, name: 'idea', description: 'Your idea', required: true, max_length: 2000 }],
    },
  ],
  command: onCommand,
  component: onComponent,
};
