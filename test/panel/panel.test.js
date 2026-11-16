import { test } from 'node:test';
import assert from 'node:assert/strict';

import { DEFAULT_BOT_SERVICE, BOT_SERVICE_KEY, TOKEN_KEY, createPanelApi } from '../../src/panel/panelApi.js';
import { bindForm } from '../../src/panel/panelForm.js';
import { defaults, validate } from '../../src/bot/botConfigLaw.js';
import { blankEmbed } from '../../src/bot/messageLaw.js';
import { moduleOf } from '../../src/bot/botModules.js';
import { PANEL_PATH, transformPanel } from '../../scripts/landingHtml.mjs';
import { startPanel } from '../../src/panel/panelMain.js';
import { readFileSync } from 'node:fs';
import { ENHANCED_TOKENS } from '../../src/ui/enhanced/enhancedStyle.js';

import { FakeEl, withDocument } from '../panelDom.mjs';

const CTX = {
  channels: [
    { id: '900000000000000050', name: 'Text', type: 4, parentId: null, position: 0 },
    { id: '900000000000000030', name: 'general', type: 0, parentId: '900000000000000050', position: 1 },
    { id: '900000000000000031', name: 'voice', type: 2, parentId: null, position: 2 },
  ],
  roles: [
    { id: '900000000000000020', name: 'Moderators', color: 0, position: 2, managed: false },
    { id: '900000000000000021', name: 'Helpers', color: 0, position: 1, managed: false },
  ],
  disabled: false,
};
const core = moduleOf('core');
const saved = {
  panelGrants: [
    { role: '900000000000000020', level: 'manager' },
    { role: '900000000000000021', level: 'viewer' },
  ],
  problemsChannel: '900000000000000030',
  accent: '#336699',
};

test('panel form: a module\'s settings read back exactly as given, and pass the bot\'s own check', () =>
  withDocument(() => {
    const form = bindForm(core.schema, saved, CTX);
    const value = form.read();
    assert.deepEqual(value, saved);
    assert.equal(validate(core.schema, value).ok, true);
  }));

test('panel form: a channel picker offers the field\'s kinds under their category; a role picker every role, highest first', () =>
  withDocument(() => {
    const form = bindForm(core.schema, saved, CTX);
    const selects = form.el.findAll((n) => n.tagName === 'SELECT');
    const labels = (sel) => sel.children.map((o) => o.textContent);
    const channel = selects.find((s) => s.value === '900000000000000030');
    assert.deepEqual(labels(channel), ['None', 'Text / #general'], 'the text channel alone, under its category');
    assert.deepEqual(labels(selects[0]), ['None', '@Moderators', '@Helpers']);
  }));

test('panel form: removing a list row renumbers the rest, so the bot\'s error lands on the right row', () =>
  withDocument(() => {
    const form = bindForm(core.schema, saved, CTX);
    const removes = form.el.findAll((n) => n.tagName === 'BUTTON' && n.textContent === 'Remove');
    removes[0].click();
    assert.deepEqual(form.read().panelGrants, [saved.panelGrants[1]]);
    const left = form.mark([{ path: 'panelGrants[0].role', message: 'Must be a role or none.' }]);
    assert.deepEqual(left, [], 'the renumbered row took the error');
    const errors = form.el.querySelectorAll('.field-error').map((n) => n.textContent).filter(Boolean);
    assert.deepEqual(errors, ['Must be a role or none.']);
    assert.deepEqual(form.mark([{ path: 'nowhere', message: 'x' }]).map((e) => e.path), ['nowhere']);
    assert.deepEqual(form.el.querySelectorAll('.field-error').map((n) => n.textContent).filter(Boolean), [], 'marks clear');
  }));

test('panel form: a list stops at its bound; a viewer\'s form is read-only; a missing channel stays visible', () =>
  withDocument(() => {
    const many = { ...saved, panelGrants: Array.from({ length: 20 }, () => ({ role: '', level: 'viewer' })), problemsChannel: '900000000000000099' };
    const form = bindForm(core.schema, many, CTX);
    const add = form.el.find((n) => n.tagName === 'BUTTON' && n.textContent === 'Add');
    assert.equal(add.disabled, true, 'twenty grants is the bound');
    const kept = form.el.find((n) => n.tagName === 'OPTION' && n.attrs.value === '900000000000000099');
    assert.ok(kept, 'a saved channel that is gone still shows, so a save does not drop it unseen');
    const view = bindForm(core.schema, saved, { ...CTX, disabled: true });
    assert.ok(view.el.findAll((n) => ['INPUT', 'SELECT', 'BUTTON'].includes(n.tagName)).every((n) => n.disabled));
  }));

const WELCOME = moduleOf('welcome');
const PREVIEW = { ...CTX, preview: { guildName: 'DFO_Online', memberCount: 1287, me: { name: 'dark_elf', avatar: '' } } };
/** The box a composer label names. */
const boxFor = (root, label, nth = 0) => {
  const named = root.findAll((n) => n.tagName === 'LABEL' && n.children[0]?.textOwn === label)[nth];
  return root.find((n) => (n.tagName === 'INPUT' || n.tagName === 'TEXTAREA') && n.attrs.id === named?.attrs.for);
};
const buttonNamed = (root, label) => root.findAll((n) => n.tagName === 'BUTTON' && n.textContent === label);
const previewText = (root, cls) => root.querySelectorAll(`.${cls}`).map((n) => n.textContent);

test('panel composer: a message reads back as saved and passes the bot\'s check; the preview is what the bot would post', () =>
  withDocument(() => {
    const welcome = { ...defaults(WELCOME.schema), joinMessage: { content: 'Hi {user}, welcome to {server}!', embeds: [blankEmbed({ title: '{name} joined', description: 'Member **{count}**', fields: [{ name: 'Rules', value: 'Be kind', inline: true }] })], buttons: [{ label: 'Play', emoji: '', url: 'https://daggerfalljs.dev/' }] } };
    const form = bindForm(WELCOME.schema, welcome, PREVIEW);
    assert.deepEqual(form.read(), welcome);
    assert.equal(validate(WELCOME.schema, form.read()).ok, true);
    const [joinPreview] = form.el.querySelectorAll('.preview');
    assert.deepEqual(previewText(joinPreview, 'dmsg-content'), ['Hi @dark_elf, welcome to DFO_Online!'], 'the mention as Discord draws it; the escape the bot adds is read, not shown');
    assert.deepEqual(previewText(joinPreview, 'dembed-title'), ['dark_elf joined']);
    assert.equal(joinPreview.find((n) => n.tagName === 'STRONG')?.textContent, '1,287', 'bold drawn as bold');
    assert.deepEqual(previewText(joinPreview, 'dembed-field-name'), ['Rules']);
    assert.equal(joinPreview.querySelectorAll('.dembed')[0].style.borderLeftColor, '#8a5a2b');
  }));

test('panel composer: typing redraws the preview; embeds and fields are added, moved, copied and removed to Discord\'s bounds', () =>
  withDocument(() => {
    const form = bindForm(WELCOME.schema, defaults(WELCOME.schema), PREVIEW);
    const [joinPreview] = form.el.querySelectorAll('.preview');
    boxFor(form.el, 'Message').type('Hello');
    assert.deepEqual(previewText(joinPreview, 'dmsg-content'), ['Hello']);
    buttonNamed(form.el, 'Add embed')[0].click();
    boxFor(form.el, 'Title').type('First');
    buttonNamed(form.el, 'Add field')[0].click();
    boxFor(form.el, 'Field 1 value').type('A value');
    assert.deepEqual(form.read().joinMessage.embeds[0].fields, [{ name: '', value: 'A value', inline: true }]);
    assert.deepEqual(previewText(joinPreview, 'dembed-field-name'), ['\u200b'], 'an empty name is sent as Discord needs it');
    buttonNamed(form.el, 'Copy')[0].click();
    boxFor(form.el, 'Title', 1).type('Second');
    assert.deepEqual(form.read().joinMessage.embeds.map((e) => e.title), ['First', 'Second']);
    buttonNamed(form.el, 'Move up')[1].click();
    assert.deepEqual(form.read().joinMessage.embeds.map((e) => e.title), ['Second', 'First']);
    assert.deepEqual(previewText(joinPreview, 'dembed-title'), ['Second', 'First']);
    buttonNamed(form.el, 'Remove embed')[0].click();
    assert.deepEqual(form.read().joinMessage.embeds.map((e) => e.title), ['First']);
    for (let i = 0; i < 9; i++) buttonNamed(form.el, 'Add embed')[0].click();
    assert.equal(form.read().joinMessage.embeds.length, 10);
    assert.equal(buttonNamed(form.el, 'Add embed')[0].disabled, true, 'ten embeds is Discord\'s bound');
    assert.ok(buttonNamed(form.el, 'Copy').every((b) => b.disabled));
    assert.equal(validate(WELCOME.schema, form.read()).ok, true);
  }));

test('panel composer: a placeholder goes where the person typed; the total warns past 6000; the bot\'s refusal lands on its part', () =>
  withDocument(() => {
    const form = bindForm(WELCOME.schema, defaults(WELCOME.schema), PREVIEW);
    const words = boxFor(form.el, 'Message');
    words.type('Hi ');
    words.selectionStart = words.selectionEnd = 3;
    words.focus();
    buttonNamed(form.el, '{name}')[0].click();
    assert.equal(form.read().joinMessage.content, 'Hi {name}');
    buttonNamed(form.el, 'Add embed')[0].click();
    buttonNamed(form.el, 'Add embed')[0].click();
    boxFor(form.el, 'Description').type('x'.repeat(4000));
    boxFor(form.el, 'Description', 1).type('y'.repeat(2500));
    const total = form.el.find((n) => n.tagName === 'P' && /^Embeds: /.test(n.textContent));
    assert.equal(total.textContent, 'Embeds: 6,500 of 6,000 characters.');
    assert.equal(total.classList.contains('over'), true);
    assert.equal(validate(WELCOME.schema, form.read()).ok, false);
    boxFor(form.el, 'Image (large, below)').type('http://plain');
    const refused = validate(WELCOME.schema, { ...form.read(), joinMessage: { ...form.read().joinMessage, embeds: form.read().joinMessage.embeds.map((e) => ({ ...e, description: '' })) } });
    assert.deepEqual(refused.ok ? [] : refused.errors.map((e) => e.path), ['joinMessage.embeds[0].image']);
    assert.deepEqual(form.mark(refused.errors), [], 'every refusal found its box');
    const image = boxFor(form.el, 'Image (large, below)');
    const noteOf = form.el.find((n) => n.children.includes(image)).children.find((n) => n.attrs.class === 'field-error');
    assert.match(noteOf.textContent, /https/);
    const view = bindForm(WELCOME.schema, defaults(WELCOME.schema), { ...PREVIEW, disabled: true });
    const changers = view.el.findAll((n) => ['INPUT', 'TEXTAREA', 'BUTTON', 'SELECT'].includes(n.tagName) && !n.readOnly && n.textContent !== 'Copy out');
    assert.ok(changers.length > 20 && changers.every((n) => n.disabled), 'a viewer reads only, and may copy the design out');
  }));

test('panel composer: a placeholder pressed after a redraw goes into the box now drawn for that part, and is kept', () =>
  withDocument(() => {
    const form = bindForm(WELCOME.schema, defaults(WELCOME.schema), PREVIEW);
    buttonNamed(form.el, 'Add embed')[0].click();
    const before = boxFor(form.el, 'Description');
    before.focus();
    before.type('Hi ');
    buttonNamed(form.el, 'Add field')[0].click();
    const now = boxFor(form.el, 'Description');
    assert.notEqual(now, before, 'the redraw made a new box');
    buttonNamed(form.el, '{name}')[0].click();
    assert.equal(now.value, 'Hi {name}', 'the visible box shows it');
    assert.equal(form.read().joinMessage.embeds[0].description, 'Hi {name}');
    now.type(`${now.value}!`);
    assert.equal(form.read().joinMessage.embeds[0].description, 'Hi {name}!', 'the next keystroke keeps it');
    buttonNamed(form.el, 'Remove embed')[0].click();
    buttonNamed(form.el, '{user}')[0].click();
    assert.equal(form.read().joinMessage.content, 'Welcome {user} to {server}! You are member {count}.{user}', 'a removed part sends it to the message');
  }));

/** A storage and a fetch for the API client. */
function apiWorld(answers = {}) {
  const items = new Map();
  const store = { getItem: (k) => items.get(k) ?? null, setItem: (k, v) => items.set(k, v), removeItem: (k) => items.delete(k) };
  const asked = [];
  const fetchFn = async (url, init) => {
    asked.push({ url, init });
    const path = new URL(url).pathname;
    const [status, body] = answers[path] ?? [404, { error: 'route' }];
    return new Response(JSON.stringify(body), { status });
  };
  return { items, store, asked, fetchFn };
}

test('panel api: the ticket becomes a stored session sent as a bearer header; a 401 forgets it', async () => {
  const w = apiWorld({ '/v1/auth/exchange': [200, { token: 'T'.repeat(43), user: {} }], '/v1/panel/me': [401, { error: 'auth' }] });
  const api = createPanelApi({ store: w.store, fetchFn: w.fetchFn });
  assert.equal(api.signedIn(), false);
  await api.exchange('ticket');
  assert.equal(w.items.get(TOKEN_KEY), 'T'.repeat(43));
  await api.call('GET', '/v1/panel/me');
  assert.equal(w.asked.at(-1).init.headers.authorization, `Bearer ${'T'.repeat(43)}`);
  assert.equal(api.signedIn(), false);
  assert.equal(w.items.has(TOKEN_KEY), false);
});

test('panel api: the bot\'s address is the default unless a local panel names another; an unreachable bot is an answer, not a throw', async () => {
  const w = apiWorld();
  w.store.setItem(BOT_SERVICE_KEY, 'http://localhost:8788');
  assert.equal(createPanelApi({ store: w.store, fetchFn: w.fetchFn }).base, DEFAULT_BOT_SERVICE);
  assert.equal(createPanelApi({ store: w.store, fetchFn: w.fetchFn, local: true }).base, 'http://localhost:8788');
  const api = createPanelApi({ store: w.store, fetchFn: async () => { throw new Error('offline'); } });
  const answer = await api.call('GET', '/v1/panel/me');
  assert.deepEqual([answer.ok, answer.status, answer.body.error], [false, 0, 'offline']);
  assert.equal(api.signInUrl('/panel/'), `${DEFAULT_BOT_SERVICE}/v1/auth/discord?to=%2Fpanel%2F`);
});

test('panel api: a browser that refuses storage still signs in for the page', async () => {
  const refusing = { getItem: () => { throw new Error('denied'); }, setItem: () => { throw new Error('denied'); }, removeItem: () => {} };
  const w = apiWorld({ '/v1/auth/exchange': [200, { token: 'T'.repeat(43) }] });
  const api = createPanelApi({ store: refusing, fetchFn: w.fetchFn });
  await api.exchange('ticket');
  assert.equal(api.signedIn(), true);
});

test('panel page: the site\'s skin is laid on it - the game\'s tokens, the night, the kit and the faces', () => {
  assert.equal(PANEL_PATH, '/panel/index.html');
  const { tags } = transformPanel('<html></html>');
  const ids = tags.filter((t) => t.tag === 'style').map((t) => t.attrs.id);
  assert.deepEqual(ids, ['enhanced-tokens', 'pixel-ground', 'plus-kit']);
  assert.equal(tags[0].children, ENHANCED_TOKENS);
  assert.ok(tags.some((t) => t.tag === 'link' && String(t.attrs.href).startsWith('https://fonts.googleapis.com/css2?')));
});

test('panel page: the page links the panel\'s sheet and starts it from its own entry, in a root the sheet names', () => {
  const page = readFileSync(new URL('../../panel/index.html', import.meta.url), 'utf8');
  assert.match(page, /<link rel="stylesheet" href="\/src\/panel\/panel\.css" \/>/);
  assert.match(page, /<main id="app" class="bot-panel" tabindex="-1" aria-live="polite">/);
  assert.deepEqual(page.match(/<script\b[^>]*>/g), ['<script type="module" src="/src/panel/panelStart.js">']);
  assert.match(readFileSync(new URL('../../src/panel/panelStart.js', import.meta.url), 'utf8'), /^if \(typeof document !== 'undefined'\) startPanel\(\);$/m);
});

test('panel sheet: every rule is under the panel\'s root, and a box the kit paints keeps its colours and ground to the kit', () => {
  const sheet = readFileSync(new URL('../../src/panel/panel.css', import.meta.url), 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
  const rules = [...sheet.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map(([, selectors, body]) => ({ selectors: selectors.replace(/@media[^{]*$/, '').trim(), body }));
  assert.ok(rules.length > 100, `${rules.length} rules`);
  for (const { selectors } of rules) {
    for (const one of selectors.split(',')) assert.match(one.trim(), /^\.bot-panel\b/, one.trim());
  }
  // the game's kit and the website's paint these: a shorthand border or a ground here would win over them
  for (const box of ['.bot-panel > section', '.bot-panel .grid > div', '.bot-panel .plaque']) {
    for (const { selectors, body } of rules.filter((rule) => rule.selectors.split(',').map((one) => one.trim()).includes(box))) {
      assert.doesNotMatch(body, /(^|;)\s*(border|border-color|background|background-color)\s*:/, `${selectors} paints what the kit paints`);
    }
  }
});

test('panel start: it draws into the root it is given; signed out, Discord is asked to bring the person back to this very page', () => {
  const before = [globalThis.document, globalThis.window, globalThis.location];
  const heard = [];
  globalThis.document = { createElement: (tag) => new FakeEl(tag), getElementById: () => null };
  globalThis.window = { addEventListener: (type) => heard.push(type), history: { replaceState() {} } };
  globalThis.location = { origin: 'https://daggerfallonline.com', pathname: '/panel/', hostname: 'daggerfallonline.com', hash: '' };
  try {
    startPanel(null);
    assert.deepEqual(heard, [], 'no root, nothing started');
    const root = new FakeEl('main');
    startPanel(root);
    assert.deepEqual(heard.sort(), ['beforeunload', 'hashchange']);
    const door = root.find((node) => node.tagName === 'A' && node.textContent === 'Sign in with Discord');
    const go = new URL(door.attrs.href);
    assert.equal(`${go.origin}${go.pathname}`, `${DEFAULT_BOT_SERVICE}/v1/auth/discord`);
    assert.equal(go.searchParams.get('to'), 'https://daggerfallonline.com/panel/');
  } finally {
    [globalThis.document, globalThis.window, globalThis.location] = before;
  }
});
