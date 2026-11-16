// The bot's messages: words and up to ten embeds, built for Discord from what a server saved - placeholders filled,
// links checked, Discord's limits held - and checked as a setting of its own type.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  LIMITS,
  MESSAGE_SCHEMA,
  avatarUrl,
  blankEmbed,
  escapeText,
  fillSlots,
  messageEmpty,
  messageField,
  messagePayload,
  messageSize,
  serverIconUrl,
  asEdit,
  emojiOf,
  payloadEmpty,
  slotsUsed,
} from '../../src/bot/messageLaw.js';
import { defaults, salvage, validate } from '../../src/bot/botConfigLaw.js';

const embed = (over = {}) => ({ ...defaults(MESSAGE_SCHEMA.embeds.of.fields), ...over });
const words = (content) => ({ content, embeds: [] });
/** What Discord counts toward its 6000 in a built message. */
const sent = (payload) =>
  payload.embeds.reduce(
    (n, e) => n + (e.title?.length ?? 0) + (e.description?.length ?? 0) + (e.author?.name?.length ?? 0) + (e.footer?.text?.length ?? 0) + (e.fields ?? []).reduce((m, f) => m + f.name.length + f.value.length, 0),
    0,
  );

test('message law: words and embeds as Discord takes them - every part, placeholders filled, the time when asked', () => {
  const vars = { user: '<@1>', name: 'Ann', server: 'DFO', avatar: 'https://cdn.discordapp.com/avatars/1/a.png' };
  const saved = {
    content: 'Welcome {user} to {server}!',
    embeds: [
      embed({
        color: '#336699',
        authorName: '{name}',
        authorUrl: 'https://daggerfalljs.dev/',
        authorIcon: '{avatar}',
        title: 'Hello {name}',
        url: 'https://daggerfalljs.dev/play/',
        description: 'Read the rules.',
        thumbnail: '{avatar}',
        image: 'https://example.com/banner.png',
        fields: [{ name: 'Rules', value: '#rules', inline: true }, { name: '', value: 'No name', inline: false }, { name: '', value: '', inline: true }],
        footer: 'DFO Online',
        footerIcon: '{server_icon}',
        timestamp: true,
      }),
    ],
  };
  const payload = messagePayload(saved, vars, Date.UTC(2026, 10, 15));
  assert.equal(payload.content, 'Welcome <@1> to DFO!');
  assert.deepEqual(payload.embeds, [
    {
      color: 0x336699,
      author: { name: 'Ann', url: 'https://daggerfalljs.dev/', icon_url: vars.avatar },
      title: 'Hello Ann',
      url: 'https://daggerfalljs.dev/play/',
      description: 'Read the rules.',
      thumbnail: { url: vars.avatar },
      image: { url: 'https://example.com/banner.png' },
      fields: [{ name: 'Rules', value: '#rules', inline: true }, { name: '​', value: 'No name', inline: false }],
      footer: { text: 'DFO Online' },
      timestamp: '2026-11-15T00:00:00.000Z',
    },
  ], 'a field with neither part goes, an empty name is a zero-width space, and an unfilled icon is left out');
});

test('message law: an empty embed is never sent, a link that is not https is left out, and an unknown placeholder shows', () => {
  const payload = messagePayload({ content: '', embeds: [embed(), embed({ title: 'x', url: 'http://plain.example', image: 'javascript:alert(1)' })] });
  assert.deepEqual(payload, { embeds: [{ color: 0x8a5a2b, title: 'x' }] });
  assert.equal(fillSlots('Hi {nmae}', { name: 'Ann' }), 'Hi {nmae}', 'a typo stays as written');
  assert.equal(messageEmpty({ content: '  ', embeds: [embed()] }), true);
  assert.equal(messageEmpty(words('Hello')), false);
  assert.equal(fillSlots('{constructor} {toString} {name}', { name: 'Ann' }), '{constructor} {toString} Ann', 'only the values\' own keys');
});

test('message law: ten embeds at most, and the 6000 across them held by cutting the last descriptions first', () => {
  const long = 'x'.repeat(4000);
  const saved = { content: '', embeds: Array.from({ length: 12 }, (_, i) => embed({ title: `E${i}`, description: long })) };
  const payload = messagePayload(saved);
  assert.equal(payload.embeds.length, LIMITS.embeds);
  const total = payload.embeds.reduce((n, e) => n + (e.title?.length ?? 0) + (e.description?.length ?? 0), 0);
  assert.equal(total, LIMITS.total);
  assert.equal(payload.embeds[0].description.length, 4000, 'the first is whole');
  assert.ok(payload.embeds.slice(2).every((e) => !e.description), 'the last lost theirs first');
});

test('message law: a message setting checks every part to its bound, refuses past 6000 on a save, and reads back leniently', () => {
  const schema = { welcome: messageField('Welcome', { vars: ['user', 'avatar'], content: 'Hi {user}' }) };
  assert.deepEqual(defaults(schema), { welcome: { content: 'Hi {user}', embeds: [], buttons: [] } });
  const badLink = validate(schema, { welcome: { content: '', embeds: [embed({ image: 'http://x' })] } });
  assert.deepEqual(badLink.ok ? [] : badLink.errors.map((e) => e.path), ['welcome.embeds[0].image']);
  const tooMany = validate(schema, { welcome: { content: '', embeds: Array.from({ length: 11 }, () => embed()) } });
  assert.equal(tooMany.ok, false);
  const big = { content: '', embeds: [embed({ description: 'x'.repeat(4000) }), embed({ description: 'y'.repeat(2500) })] };
  assert.equal(messageSize(big), 6500);
  const refused = validate(schema, { welcome: big });
  assert.match(refused.ok ? '' : refused.errors[0].message, /6000/);
  assert.equal(salvage(schema, { welcome: big }).welcome.embeds.length, 2, 'read back as it was, and cut when it is sent');
  const ok = validate(schema, { welcome: { content: 'Hi', embeds: [embed({ title: 'T', thumbnail: '{avatar}' })] } });
  assert.equal(ok.ok, true);
  const cannot = validate(schema, { welcome: { content: '{nmae}', embeds: [embed({ image: '{welcome_card}' })], buttons: [{ label: 'x', emoji: '', url: '{server_icon}' }] } });
  assert.deepEqual(cannot.ok ? [] : cannot.errors.map((e) => [e.path, e.message]), [
    ['welcome.embeds[0].image', 'This message cannot fill {welcome_card}.'],
    ['welcome.buttons[0].url', 'This message cannot fill {server_icon}.'],
  ], 'a link it cannot fill is refused where it was typed; words keep a typo as written');
  const emoji = validate(schema, { welcome: { content: 'x', embeds: [], buttons: [{ label: 'x', emoji: ':sword:', url: 'https://x.example/' }] } });
  assert.deepEqual(emoji.ok ? [] : emoji.errors.map((e) => e.path), ['welcome.buttons[0].emoji']);
});

test('message law: names escaped where Discord reads markdown and kept as typed where it does not; mentions and links as they are', () => {
  const vars = { user: '<@1>', name: 'dark_elf*', server: 'DFO (EU)', avatar: 'https://cdn.discordapp.com/a_b.png' };
  const saved = { content: '{user} is {name}', embeds: [blankEmbed({ authorName: '{name}', title: '{server}', fields: [{ name: '{name}', value: '{server}', inline: false }], footer: '{name}', thumbnail: '{avatar}' })] };
  const payload = messagePayload(saved, vars, 0);
  assert.equal(payload.content, '<@1> is dark\\_elf\\*');
  assert.equal(payload.embeds[0].title, 'DFO \\(EU\\)');
  assert.deepEqual(payload.embeds[0].fields, [{ name: 'dark\\_elf\\*', value: 'DFO \\(EU\\)', inline: false }]);
  assert.equal(payload.embeds[0].author.name, 'dark_elf*');
  assert.equal(payload.embeds[0].footer.text, 'dark_elf*');
  assert.equal(payload.embeds[0].thumbnail.url, vars.avatar);
  assert.equal(escapeText('a_b'), 'a\\_b');
});

test('message law: avatar and icon addresses - Discord\'s default avatar when a member has none, nothing for a bad id', () => {
  const id = '900000000000000012';
  assert.equal(avatarUrl({ id, avatar: 'abc' }), `https://cdn.discordapp.com/avatars/${id}/abc.png?size=256`);
  assert.equal(avatarUrl({ id }), `https://cdn.discordapp.com/embed/avatars/${Number((BigInt(id) >> 22n) % 6n)}.png`);
  assert.equal(avatarUrl({ id, discriminator: '0007' }), 'https://cdn.discordapp.com/embed/avatars/2.png', 'an old tag picks by its number');
  assert.equal(avatarUrl({ id: '../x' }), '');
  assert.equal(avatarUrl(null), '');
  assert.equal(serverIconUrl(id, 'ic'), `https://cdn.discordapp.com/icons/${id}/ic.png?size=256`);
  assert.equal(serverIconUrl(id, null), '');
  assert.equal(serverIconUrl('x', 'ic'), '');
});

test('message law: a message setting can start as a card, and one that cannot be read back takes that default', () => {
  const field = messageField('Birthday', { content: 'Hi {user}', embeds: [{ color: '#d9a33c', description: 'Hi' }] });
  assert.deepEqual(field.default.embeds, [blankEmbed({ color: '#d9a33c', description: 'Hi' })]);
  assert.equal(field.default.embeds[0].fields.length, 0);
  assert.notEqual(blankEmbed().fields, blankEmbed().fields, 'each embed has its own list');
  const schema = { welcome: field };
  for (const broken of ['Welcome {user}', null, 7, [], [words('x')]]) {
    assert.deepEqual(salvage(schema, { welcome: broken }).welcome, field.default, `${JSON.stringify(broken)} reads back as the default`);
    assert.equal(validate(schema, { welcome: broken }).ok, false, 'and a save of it is refused');
  }
  const read = salvage(schema, { welcome: null });
  read.welcome.embeds[0].description = 'changed';
  assert.equal(field.default.embeds[0].description, 'Hi', 'the default handed back is a copy');
  assert.deepEqual(salvage(schema, {}).welcome, field.default);
});

test('message law: filled names past the 6000 cut the last descriptions, then the last fields, then the last embeds - never leaving an empty embed', () => {
  const name = '_'.repeat(32);
  const fieldsOnly = { content: '', embeds: [embed({ title: 'A', fields: Array.from({ length: 25 }, () => ({ name: 'F', value: '{name}'.repeat(30), inline: true })) }), embed({ fields: [{ name: 'Only', value: '{name}', inline: false }] })] };
  assert.ok(messageSize(fieldsOnly) <= LIMITS.total, 'the save was within 6000');
  const payload = messagePayload(fieldsOnly, { name }, 0);
  assert.ok(sent(payload) <= LIMITS.total, `held to 6000, was ${sent(payload)}`);
  assert.equal(payload.embeds.length, 1, 'the second, left with no parts, is not sent');
  assert.equal(payload.embeds[0].title, 'A');
  assert.ok(payload.embeds[0].fields.length < 25 && payload.embeds[0].fields.length > 0, 'the last fields went');
  const footers = { content: '', embeds: Array.from({ length: 10 }, (_, i) => embed({ title: `E${i}`, footer: '{name}'.repeat(340) })) };
  const kept = messagePayload(footers, { name: 'x'.repeat(6) }, 0);
  assert.ok(sent(kept) <= LIMITS.total);
  assert.deepEqual(kept.embeds.map((e) => e.title), ['E0', 'E1'], 'two 2042-character embeds fit; the third would not');
  const long = embed({ description: '{name}'.repeat(600) });
  const mixed = { content: '', embeds: [embed({ title: 'T', description: 'd'.repeat(100), fields: [{ name: 'N', value: 'v', inline: true }] }), long, long] };
  const cut = messagePayload(mixed, { name: '*'.repeat(8) }, 0);
  assert.equal(sent(cut), LIMITS.total, 'cut exactly to the bound');
  assert.deepEqual(cut.embeds[0].fields, [{ name: 'N', value: 'v', inline: true }], 'a description is cut before any field goes');
  assert.deepEqual(cut.embeds.map((e) => e.description.length), [100, 4000, 6000 - 103 - 4000], 'the last description first');
});

test('message law: the panel\'s total and the bot\'s trim count by one rule', () => {
  const saved = { content: 'not counted', embeds: [embed({ title: 'T', description: 'D', authorName: 'A', footer: 'F', fields: [{ name: 'N', value: 'V', inline: true }] }), embed({ title: 'x'.repeat(256) })] };
  assert.equal(messageSize(saved), sent(messagePayload(saved, {}, 0)));
  assert.equal(messageSize(saved), 6 + 256);
  assert.equal(messageSize({ embeds: [{ fields: [{}], title: 5 }] }), 1, 'a damaged part counts as its text');
});

test('message law: link buttons go in rows of five, each with an https link and words or an emoji; the rest are left out', () => {
  const buttons = [
    { label: 'Play {name}', emoji: '', url: 'https://daggerfalljs.dev/' },
    { label: '', emoji: '<:dfo:900000000000000077>', url: '{avatar}' },
    { label: 'No link', emoji: '', url: '' },
    { label: '', emoji: '', url: 'https://x.example/' },
    { label: 'Plain http', emoji: '🎮', url: 'http://x.example/' },
    ...Array.from({ length: 6 }, (_, i) => ({ label: `B${i}`, emoji: '🎮', url: 'https://x.example/' })),
  ];
  const payload = messagePayload({ content: 'Hi', embeds: [], buttons }, { name: 'Ann_', avatar: 'https://cdn.discordapp.com/a.png' }, 0);
  assert.equal(payload.components.length, 2);
  assert.deepEqual(payload.components[0].components.slice(0, 2), [
    { type: 2, style: 5, url: 'https://daggerfalljs.dev/', label: 'Play Ann_' },
    { type: 2, style: 5, url: 'https://cdn.discordapp.com/a.png', emoji: { id: '900000000000000077', name: 'dfo', animated: false } },
  ], 'a label is shown as typed: Discord reads no markdown on a button');
  assert.deepEqual(payload.components.map((row) => row.components.length), [5, 3]);
  assert.equal(payloadEmpty(messagePayload({ content: '', embeds: [], buttons: buttons.slice(0, 1) })), false, 'buttons alone are a message');
  assert.equal('components' in messagePayload({ content: 'x', embeds: [], buttons: [] }), false);
  assert.deepEqual(asEdit({ embeds: [] }), { content: '', components: [], embeds: [] }, 'an edit clears what the message no longer has');
  assert.deepEqual(emojiOf('<a:spin:900000000000000078>'), { id: '900000000000000078', name: 'spin', animated: true });
  assert.equal(emojiOf('  '), null);
});

test('message law: the placeholders a message names are found in its words, embeds and buttons', () => {
  const saved = { content: 'Hi {user}', embeds: [embed({ image: '{welcome_card}', fields: [{ name: '{rank}', value: 'x', inline: true }] })], buttons: [{ label: '{character}', emoji: '', url: 'https://x' }] };
  assert.deepEqual([...slotsUsed(saved)].sort(), ['character', 'rank', 'user', 'welcome_card']);
  assert.equal(slotsUsed(words('plain')).size, 0);
});
