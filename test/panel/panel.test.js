import { test } from 'node:test';
import assert from 'node:assert/strict';

import { DEFAULT_BOT_SERVICE, BOT_SERVICE_KEY, TOKEN_KEY, createPanelApi } from '../../src/panel/panelApi.js';
import { bindForm } from '../../src/panel/panelForm.js';
import { validate } from '../../src/bot/botConfigLaw.js';
import { moduleOf } from '../../src/bot/botModules.js';
import { PANEL_PATH, transformPanel } from '../../scripts/landingHtml.mjs';
import { ENHANCED_TOKENS } from '../../src/ui/enhanced/enhancedStyle.js';

/** A document just large enough for the panel's form: elements, attributes, children, text, events, one selector. */
class FakeEl {
  constructor(tag) {
    this.tagName = tag.toUpperCase();
    this.attrs = {};
    this.children = [];
    this.listeners = {};
    this.value = '';
    this.checked = false;
    this.disabled = false;
    this.textOwn = '';
  }
  setAttribute(name, value) {
    this.attrs[name] = String(value);
  }
  append(...nodes) {
    for (const node of nodes) {
      if (node instanceof FakeEl) this.children.push(node);
      else this.children.push(Object.assign(new FakeEl('#text'), { textOwn: String(node) }));
      // A select takes the value of its first option, as a browser's does.
      if (this.tagName === 'SELECT' && this.value === '' && node instanceof FakeEl && node.tagName === 'OPTION') {
        this.value = node.attrs.value;
      }
    }
  }
  replaceChildren(...nodes) {
    this.children = [];
    this.append(...nodes);
  }
  addEventListener(type, fn) {
    (this.listeners[type] ??= []).push(fn);
  }
  click() {
    for (const fn of this.listeners.click ?? []) fn();
  }
  get textContent() {
    return this.textOwn + this.children.map((c) => c.textContent).join('');
  }
  set textContent(text) {
    this.children = [];
    this.textOwn = String(text);
  }
  /** Every descendant, depth first. */
  *walk() {
    for (const c of this.children) {
      yield c;
      yield* c.walk();
    }
  }
  querySelectorAll(sel) {
    const cls = /^\.([\w-]+)$/.exec(sel)?.[1];
    return [...this.walk()].filter((n) => cls && String(n.attrs.class ?? '').split(/\s+/).includes(cls));
  }
  find(fn) {
    return [...this.walk()].find(fn);
  }
  findAll(fn) {
    return [...this.walk()].filter(fn);
  }
}

function withDocument(fn) {
  const before = globalThis.document;
  globalThis.document = { createElement: (tag) => new FakeEl(tag) };
  try {
    return fn();
  } finally {
    globalThis.document = before;
  }
}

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
