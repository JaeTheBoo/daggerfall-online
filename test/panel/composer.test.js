// The composer's tools and the preview's markdown, drawn in a fake document: Discord's formatting read in full, the
// pickers, undo and redo, templates, Discord's JSON, a test sent and a picture uploaded through the page's tools.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { bindForm } from '../../src/panel/panelForm.js';
import { markdownInto, previewNode, stampWords } from '../../src/panel/panelPreview.js';
import { templatesFor } from '../../src/panel/panelTemplates.js';
import { defaults, validate } from '../../src/bot/botConfigLaw.js';
import { messagePayload } from '../../src/bot/messageLaw.js';
import { moduleOf } from '../../src/bot/botModules.js';
import { FakeEl, withDocument } from '../panelDom.mjs';

const CTX = {
  channels: [
    { id: '900000000000000050', name: 'Text', type: 4, parentId: null, position: 0 },
    { id: '900000000000000030', name: 'general', type: 0, parentId: '900000000000000050', position: 1 },
  ],
  roles: [{ id: '900000000000000020', name: 'Moderators', color: 0, position: 2, managed: false }],
  emojis: [{ id: '900000000000000077', name: 'dfo', animated: false }],
  disabled: false,
  preview: { guildName: 'DFO Online', memberCount: 1287, me: { name: 'Mac', avatar: '' } },
};
const WELCOME = moduleOf('welcome');
const ANNOUNCE = moduleOf('announce');
/** The nodes of `text` as Discord's markdown, in a fresh box. */
const drawn = (text, opts) => {
  const box = new FakeEl('div');
  markdownInto(box, text, CTX, opts);
  return box;
};
const tags = (box) => [...box.walk()].map((n) => n.tagName).filter((t) => t !== '#TEXT');
const byClass = (box, cls) => box.querySelectorAll(`.${cls}`);
const buttonNamed = (root, label) => root.findAll((n) => n.tagName === 'BUTTON' && n.textContent === label);
const selectNamed = (root, label) => root.find((n) => n.tagName === 'SELECT' && n.attrs['aria-label'] === label);
const choose = (select, value) => {
  select.value = value;
  select.dispatchEvent({ type: 'change' });
};
const boxFor = (root, label, nth = 0) => {
  const named = root.findAll((n) => n.tagName === 'LABEL' && n.children[0]?.textOwn === label)[nth];
  return root.find((n) => (n.tagName === 'INPUT' || n.tagName === 'TEXTAREA') && n.attrs.id === named?.attrs.for);
};

test('preview markdown: headings, subtext, quotes, nested lists and code blocks, as Discord lays them out', () =>
  withDocument(() => {
    const box = drawn('# Big\n## Middle\n### Small\n-# fine print\n> quoted **bold**\n> second\nplain\n- one\n  - inner\n- two\n3. three\n```js\nconst x = 1;\n```\nafter');
    assert.deepEqual(byClass(box, 'dmd-h1').map((n) => n.textContent), ['Big']);
    assert.deepEqual(byClass(box, 'dmd-h2').map((n) => n.textContent), ['Middle']);
    assert.deepEqual(byClass(box, 'dmd-h3').map((n) => n.textContent), ['Small']);
    assert.deepEqual(byClass(box, 'dmd-sub').map((n) => n.textContent), ['fine print']);
    const [quote] = byClass(box, 'dmd-quote');
    assert.equal(quote.textContent, 'quoted boldsecond');
    assert.ok(quote.find((n) => n.tagName === 'STRONG'));
    const lists = box.findAll((n) => n.tagName === 'UL' || n.tagName === 'OL');
    assert.deepEqual(lists.map((n) => n.tagName), ['UL', 'UL', 'OL'], 'the inner list sits in its item; a numbered run starts its own');
    assert.equal(lists[2].attrs.start, '3');
    assert.equal(box.find((n) => n.tagName === 'PRE').textContent, 'const x = 1;');
    assert.ok(byClass(box, 'dmd-p').some((n) => n.textContent === 'after'));
    const rest = drawn('>>> all\nof this\n> is quoted');
    assert.equal(byClass(rest, 'dmd-quote').length, 1, 'a quote holds no quote');
    assert.equal(byClass(rest, 'dmd-quote')[0].textContent, 'allof this> is quoted');
    assert.deepEqual(tags(drawn('# not a heading', { blocks: false })), [], 'a title reads inline marks alone');
  }));

test('preview markdown: inline marks, spoilers, links only when https, mentions, server emoji, live times and escapes', () =>
  withDocument(() => {
    const box = drawn('**b** __u__ ~~s~~ *i* _e_ `c` ||secret|| [site](https://a.example) [bad](http://b.example) <https://c.example> https://d.example/x. <@0> <@&900000000000000020> <#900000000000000030> <:dfo:900000000000000077> @everyone \\*not\\* snake_case_name');
    assert.deepEqual(tags(box).filter((t) => t !== 'DIV').slice(0, 6), ['STRONG', 'U', 'S', 'EM', 'EM', 'CODE']);
    const [spoiler] = byClass(box, 'dspoiler');
    assert.equal(spoiler.classList.contains('shown'), false);
    spoiler.click();
    assert.equal(spoiler.classList.contains('shown'), true, 'a spoiler shows when pressed');
    assert.deepEqual(box.findAll((n) => n.tagName === 'A').map((n) => n.attrs.href), ['https://a.example', 'https://c.example', 'https://d.example/x']);
    assert.ok(box.textContent.includes('bad'), 'an http link keeps its words, with no link');
    assert.deepEqual(byClass(box, 'dmention').map((n) => n.textContent), ['@Mac', '@Moderators', '#general', '@everyone']);
    const [emoji] = byClass(box, 'demoji');
    assert.equal(emoji.attrs.src, 'https://cdn.discordapp.com/emojis/900000000000000077.webp?size=48');
    assert.ok(box.textContent.includes('*not*') && box.textContent.includes('snake_case_name'), 'escapes and inner underscores stay as typed');
    const now = Date.UTC(2026, 10, 15, 12);
    assert.equal(stampWords(now / 1000 + 7200, 'R', now), 'in 2 hours');
    assert.equal(stampWords(now / 1000 - 86400 * 3, 'R', now), '3 days ago');
    assert.equal(byClass(drawn('<t:1763208000:D>'), 'dts').length, 1);
  }));

test('preview: link buttons drawn in their rows, under the embeds', () =>
  withDocument(() => {
    const payload = messagePayload({ content: 'Hi', embeds: [], buttons: Array.from({ length: 6 }, (_, i) => ({ label: `B${i}`, emoji: i ? '' : '<:dfo:900000000000000077>', url: 'https://daggerfalljs.dev/' })) });
    const node = previewNode(payload, CTX);
    assert.deepEqual(byClass(node, 'dbutton-row').map((row) => byClass(row, 'dbutton').length), [5, 1]);
    assert.equal(byClass(node, 'dbutton')[0].attrs.href, 'https://daggerfalljs.dev/');
    assert.equal(byClass(node, 'dbutton')[0].attrs.rel, 'noopener noreferrer');
  }));

test('composer: the pickers put a mention, a server emoji and a live time where the person was typing', () =>
  withDocument(() => {
    const form = bindForm(WELCOME.schema, defaults(WELCOME.schema), CTX);
    const words = boxFor(form.el, 'Message');
    words.type('');
    words.focus();
    choose(selectNamed(form.el, 'Mention a channel'), '900000000000000030');
    choose(selectNamed(form.el, 'Mention a role'), '900000000000000020');
    choose(selectNamed(form.el, 'Server emoji'), '<:dfo:900000000000000077>');
    const when = form.el.find((n) => n.tagName === 'INPUT' && n.attrs.type === 'datetime-local');
    when.value = '2026-11-20T18:00';
    choose(selectNamed(form.el, 'Time style'), 'F');
    buttonNamed(form.el, 'Insert time')[0].click();
    const unix = Math.floor(new Date('2026-11-20T18:00').getTime() / 1000);
    assert.equal(form.read().joinMessage.content, `<#900000000000000030><@&900000000000000020><:dfo:900000000000000077><t:${unix}:F>`);
    assert.equal(selectNamed(form.el, 'Mention a channel').value, '', 'a picker goes back to its prompt');
    assert.equal(selectNamed(form.el, 'Mention a channel').children.some((o) => o.textContent === '#Text'), false, 'a category is no channel to mention');
  }));

test('composer: undo and redo walk back typing a burst at a time, and every add, move and remove', () =>
  withDocument(() => {
    const form = bindForm(WELCOME.schema, { ...defaults(WELCOME.schema), joinMessage: { content: '', embeds: [], buttons: [] } }, CTX);
    const undo = () => buttonNamed(form.el, 'Undo')[0].click();
    const redo = () => buttonNamed(form.el, 'Redo')[0].click();
    assert.equal(buttonNamed(form.el, 'Undo')[0].disabled, true);
    const words = boxFor(form.el, 'Message');
    words.type('H');
    words.type('Hi');
    buttonNamed(form.el, 'Add embed')[0].click();
    buttonNamed(form.el, 'Add button')[0].click();
    assert.equal(form.read().joinMessage.buttons.length, 1);
    undo();
    assert.equal(form.read().joinMessage.buttons.length, 0);
    undo();
    assert.equal(form.read().joinMessage.embeds.length, 0);
    undo();
    assert.equal(form.read().joinMessage.content, '', 'one burst of typing is one step');
    assert.equal(buttonNamed(form.el, 'Undo')[0].disabled, true);
    redo();
    redo();
    assert.equal(form.read().joinMessage.content, 'Hi');
    assert.equal(form.read().joinMessage.embeds.length, 1);
    assert.equal(boxFor(form.el, 'Message').value, 'Hi', 'the boxes are drawn again from the message');
    boxFor(form.el, 'Message').type('Hi!');
    assert.equal(buttonNamed(form.el, 'Redo')[0].disabled, true, 'a new change ends the steps forward');
  }));

test('composer: a template the setting can fill replaces the message, and undo brings back what was there', () =>
  withDocument(() => {
    assert.deepEqual(templatesFor(ANNOUNCE.schema.messages.of.fields.message.vars).map((t) => t.id), ['rules', 'patch', 'event'], 'an announcement has no member to name');
    assert.ok(templatesFor(WELCOME.schema.joinMessage.vars).some((t) => t.id === 'welcome-card'));
    for (const template of templatesFor(WELCOME.schema.joinMessage.vars)) {
      assert.equal(validate(WELCOME.schema, { ...defaults(WELCOME.schema), joinMessage: template.message }).ok, true, template.id);
    }
    const form = bindForm(WELCOME.schema, defaults(WELCOME.schema), CTX);
    const before = form.read().joinMessage;
    choose(selectNamed(form.el, 'Start from a template'), 'rules');
    assert.equal(form.read().joinMessage.embeds[0].title, 'The rules of {server}');
    assert.match(form.el.find((n) => n.attrs.role === 'status').textContent, /Undo/);
    buttonNamed(form.el, 'Undo')[0].click();
    assert.deepEqual(form.read().joinMessage, before);
  }));

test('composer: Discord JSON is copied out with its placeholders, and brought in held to the settings', () =>
  withDocument(() => {
    const form = bindForm(WELCOME.schema, defaults(WELCOME.schema), CTX);
    const json = form.el.find((n) => n.tagName === 'TEXTAREA' && n.attrs.spellcheck === 'false');
    buttonNamed(form.el, 'Copy out')[0].click();
    assert.equal(JSON.parse(json.value).content, 'Welcome {user} to {server}! You are member {count}.');
    json.value = JSON.stringify({ messages: [{ data: { content: 'x'.repeat(2500), embeds: [{ title: 'From Discohook', image: { url: 'http://no.example/a.png' } }], components: [{ type: 1, components: [{ type: 2, style: 1, custom_id: 'a', label: 'Press' }] }] } }] });
    buttonNamed(form.el, 'Bring in')[0].click();
    const read = form.read().joinMessage;
    assert.equal(read.content.length, 2000);
    assert.equal(read.embeds[0].title, 'From Discohook');
    assert.equal(read.embeds[0].image, '');
    assert.match(form.el.find((n) => n.attrs.role === 'status').textContent, /Left out: 1 parts that are not link buttons/);
    json.value = 'nonsense';
    buttonNamed(form.el, 'Bring in')[0].click();
    assert.match(form.el.find((n) => n.attrs.role === 'status').textContent, /not a message/);
    assert.equal(form.read().joinMessage.embeds[0].title, 'From Discohook', 'a bad paste changes nothing');
  }));

test('composer: a test goes through the page\'s tools with the message as drawn; an upload fills the picture\'s link', async () => {
  const sent = [];
  const tools = {
    sendTest: async (message, to) => (sent.push({ message, to }), { ok: true, message: 'A test was sent to you.' }),
    upload: async (file) => (file.size > 10 ? { ok: true, url: 'https://bot.example/v1/media/abc.png' } : { ok: false, message: 'Too small.' }),
  };
  const before = [globalThis.document, globalThis.window];
  const { FakeEl: Fake } = await import('../panelDom.mjs');
  globalThis.document = { createElement: (tag) => new Fake(tag) };
  globalThis.window = { Event: class { constructor(type) { this.type = type; } } };
  try {
    const form = bindForm(WELCOME.schema, defaults(WELCOME.schema), { ...CTX, tools });
    choose(selectNamed(form.el, 'Where the test goes'), '900000000000000030');
    buttonNamed(form.el, 'Send a test')[0].click();
    await new Promise((resolve) => setImmediate(resolve));
    assert.deepEqual(sent, [{ message: form.read().joinMessage, to: '900000000000000030' }]);
    assert.equal(form.el.find((n) => n.attrs.role === 'status').textContent, 'A test was sent to you.');
    buttonNamed(form.el, 'Add embed')[0].click();
    const file = form.el.find((n) => n.tagName === 'INPUT' && n.attrs.type === 'file');
    file.files = [{ size: 100, type: 'image/png' }];
    file.dispatchEvent({ type: 'change' });
    await new Promise((resolve) => setImmediate(resolve));
    assert.equal(form.read().joinMessage.embeds[0].authorIcon, 'https://bot.example/v1/media/abc.png', 'the first picture link is the author icon');
    const viewer = bindForm(WELCOME.schema, defaults(WELCOME.schema), { ...CTX, tools, disabled: true });
    buttonNamed(viewer.el, 'Add embed')[0].click();
    assert.equal(viewer.el.find((n) => n.tagName === 'INPUT' && n.attrs.type === 'file'), undefined, 'a viewer uploads nothing');
  } finally {
    [globalThis.document, globalThis.window] = before;
  }
});

test('pictures page: lists a server\'s pictures with their sizes; a manager uploads and removes, a viewer only copies', async () => {
  const { picturesSection, sizeWords } = await import('../../src/panel/panelPictures.js');
  const calls = [];
  let files = [{ id: 'a'.repeat(32), url: 'https://bot.example/v1/media/aaa.png', bytes: 2048, at: 1_763_200_000 }];
  const api = {
    async call(method, path, body) {
      calls.push([method, path, body]);
      if (method === 'GET') return { ok: true, status: 200, body: { files, filesMax: 100, bytesMax: 200 * 1024 * 1024 } };
      if (method === 'DELETE') files = [];
      if (method === 'POST') files = [...files, { id: 'b'.repeat(32), url: 'https://bot.example/v1/media/bbb.png', bytes: 5_000_000, at: 1 }];
      return { ok: true, status: 200, body: { message: method === 'DELETE' ? 'Removed.' : 'Uploaded.' } };
    },
  };
  const settle = () => new Promise((resolve) => setImmediate(resolve));
  const before = [globalThis.document, globalThis.window];
  globalThis.document = { createElement: (tag) => new FakeEl(tag) };
  try {
    const section = picturesSection(api, '900000000000000001', true);
    await settle();
    assert.equal(section.find((n) => n.tagName === 'IMG').attrs.src, 'https://bot.example/v1/media/aaa.png');
    assert.match(section.textContent, /1 of 100 pictures, 2 KB of 200\.0 MB\./);
    const file = section.find((n) => n.tagName === 'INPUT' && n.attrs.type === 'file');
    file.files = [{ size: 10, type: 'image/png' }];
    file.dispatchEvent({ type: 'change' });
    await settle();
    await settle();
    assert.deepEqual(calls.find(([method]) => method === 'POST')[1], '/v1/panel/g/900000000000000001/media');
    assert.equal(section.findAll((n) => n.tagName === 'IMG').length, 2);
    buttonNamed(section, 'Remove')[0].click();
    await settle();
    await settle();
    assert.match(section.textContent, /No pictures yet\./);
    const viewer = picturesSection(api, '900000000000000001', false);
    files = [{ id: 'c'.repeat(32), url: 'https://bot.example/v1/media/ccc.png', bytes: 1, at: 1 }];
    await settle();
    assert.equal(buttonNamed(viewer, 'Remove').length + buttonNamed(viewer, 'Upload a picture').length, 0);
    assert.equal(sizeWords(5_000_000), '4.8 MB');
  } finally {
    [globalThis.document, globalThis.window] = before;
  }
});
