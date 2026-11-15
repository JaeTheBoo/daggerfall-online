// A message setting to and from Discord's JSON: Discohook backups, Discord messages, lists of embeds and one embed in;
// Discord's own shape out, placeholders as written; what the settings cannot hold named.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { messageFromJson, messageToJson } from '../../src/bot/messageJson.js';
import { blankEmbed } from '../../src/bot/messageLaw.js';
import { salvage, validate } from '../../src/bot/botConfigLaw.js';
import { LINK_SLOTS, messageField } from '../../src/bot/messageLaw.js';

const schema = { m: messageField('Message', { vars: [...LINK_SLOTS] }) };
const full = {
  content: 'Hello {user}',
  embeds: [
    blankEmbed({
      color: '#336699',
      authorName: '{name}',
      authorUrl: 'https://daggerfalljs.dev/',
      authorIcon: '{avatar}',
      title: 'Title',
      url: 'https://daggerfalljs.dev/play/',
      description: 'Words',
      thumbnail: '{avatar}',
      image: '{welcome_card}',
      fields: [{ name: 'A', value: 'B', inline: true }, { name: 'C', value: 'D', inline: false }],
      footer: 'Foot',
      footerIcon: '{server_icon}',
      timestamp: true,
    }),
    blankEmbed({ description: 'Second' }),
  ],
  buttons: [{ label: 'Play', emoji: '<:dfo:900000000000000077>', url: 'https://daggerfalljs.dev/' }, { label: '', emoji: '🎮', url: 'https://x.example/' }],
};

test('message JSON: out and back in, a message is the same, placeholders and all', () => {
  const out = messageToJson(full, Date.UTC(2026, 10, 15));
  assert.equal(out.embeds[0].color, 0x336699);
  assert.equal(out.embeds[0].timestamp, '2026-11-15T00:00:00.000Z');
  assert.equal(out.embeds[0].image.url, '{welcome_card}');
  assert.deepEqual(out.components[0].components[0], { type: 2, style: 5, label: 'Play', url: 'https://daggerfalljs.dev/', emoji: { id: '900000000000000077', name: 'dfo', animated: false } });
  assert.equal('author' in out.embeds[1], false, 'an empty part is left out');
  const back = messageFromJson(JSON.stringify(out));
  assert.deepEqual(back.left, []);
  assert.deepEqual(back.message, full);
  assert.equal(validate(schema, { m: back.message }).ok, true);
});

test('message JSON: a Discohook backup, a list of embeds and one embed are each read; what cannot be held is named', () => {
  const discohook = { version: 'd2', messages: [{ data: { content: 'From Discohook', embeds: [{ title: 'T', color: 5814783, fields: [{ name: 'n', value: 'v' }] }], attachments: [{ id: 1 }] } }] };
  const read = messageFromJson(JSON.stringify(discohook));
  assert.equal(read.message.content, 'From Discohook');
  assert.equal(read.message.embeds[0].color, '#58b9ff');
  assert.equal(read.message.embeds[0].fields[0].inline, false, 'Discord\'s own default for a field is not beside');
  assert.deepEqual(read.left, ['attached files']);
  assert.equal(messageFromJson(JSON.stringify([{ title: 'One' }, { title: 'Two' }])).message.embeds.length, 2);
  assert.equal(messageFromJson(JSON.stringify({ title: 'Alone', description: 'x' })).message.embeds[0].title, 'Alone');
  const many = { content: '', embeds: Array.from({ length: 12 }, () => ({ title: 'x' })), components: [{ type: 1, components: [{ type: 2, style: 1, custom_id: 'a', label: 'Press' }, { type: 3, custom_id: 'pick' }] }] };
  assert.deepEqual(messageFromJson(JSON.stringify(many)).left, ['2 embeds past ten', '2 parts that are not link buttons']);
  for (const bad of ['not json', '"words"', '7', 'null', '{"other":1}']) assert.equal(messageFromJson(bad), null, bad);
});

test('message JSON: what comes in is held to the settings as any saved message is', () => {
  const read = messageFromJson(JSON.stringify({ content: 'x'.repeat(3000), embeds: [{ title: 't'.repeat(400), image: { url: 'http://plain.example/a.png' } }] }));
  const held = salvage(schema, { m: read.message }).m;
  assert.equal(held.content.length, 2000);
  assert.equal(held.embeds[0].title.length, 256);
  assert.equal(held.embeds[0].image, '', 'a link that is not https is not kept');
});
