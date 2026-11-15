// The website's account page (src/site/accountPage.js), drawn on a small document over the game's own account flow and
// the real account service: the stage the address names, making an account and keeping its codes, signing in and out,
// and the session it keeps being the one the game reads.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { accountPage, backOf, landingStage, startAccountPage } from '../../src/site/accountPage.js';
import { ACCOUNT_PATH, transformPanel } from '../../scripts/landingHtml.mjs';
import { storedSession } from '../../src/net/accountClient.js';
import { standService } from '../accountDb.mjs';

/** Elements as plain objects, with the few selectors the page asks: a tag, and [data-key="..."]. */
function fakeDoc() {
  const doc = { activeElement: null };
  const mk = (tag) => {
    const n = {
      tag, className: '', type: '', value: '', disabled: false, checked: false, href: '', id: '', children: [], attrs: {}, dataset: {}, parent: null,
      append: (...kids) => { for (const k of kids.filter(Boolean)) { k.parent = n; n.children.push(k); } },
      setAttribute: (k, v) => { n.attrs[k] = String(v); },
      focus: () => { doc.activeElement = n; },
      setSelectionRange: (a, b) => { n.caret = [a, b]; },
      remove: () => {},
      click: () => n.onclick?.(),
      contains: (other) => { for (let at = other; at; at = at.parent) if (at === n) return true; return false; },
      get all() { return [n, ...n.children.flatMap((c) => c.all ?? [])]; },
      get text() { return [n._txt, ...n.children.map((c) => c.text)].filter(Boolean).join(' '); },
      querySelector: (sel) => {
        const key = /^\[data-key="([^"]+)"\]$/.exec(sel)?.[1];
        return n.all.slice(1).find((c) => (key ? c.dataset.key === key : c.tag === sel)) ?? null;
      },
      replaceChildren: (...kids) => { n.children.length = 0; n.append(...kids); },
    };
    Object.defineProperty(n, 'textContent', { get: () => n._txt ?? null, set: (v) => { n._txt = v; if (v === '') n.children.length = 0; } });
    return n;
  };
  const app = mk('main');
  doc.createElement = mk;
  doc.getElementById = (id) => (id === 'app' ? app : null);
  doc.body = mk('body');
  return { doc, app };
}
const memory = () => {
  const m = new Map();
  return { getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
};
/** Until the flow is idle again: a sign-in hashes a password, which takes the service real time. */
let current = null;
const settle = async () => {
  for (let i = 0; i < 20; i++) await new Promise((resolve) => setImmediate(resolve));
  for (let waited = 0; (current?.busy || current?.stage === 'loading') && waited < 5000; waited += 10) await new Promise((resolve) => setTimeout(resolve, 10));
  for (let i = 0; i < 5; i++) await new Promise((resolve) => setImmediate(resolve));
};
const button = (app, label) => app.all.find((n) => n.tag === 'button' && n._txt === label);
const inputs = (app) => app.all.filter((n) => n.tag === 'input');

/** The page over the real service, as a browser would open it at `hash`. */
async function openPage(service, hash = '', storage = memory()) {
  const { doc, app } = fakeDoc();
  const listeners = {};
  const asked = [];
  const win = {
    location: { hash },
    fetch: (url, init) => (asked.push(String(url)), service.fetch(url, init)),
    addEventListener: (type, f) => { (listeners[type] ??= []).push(f); },
  };
  const flow = await startAccountPage(doc, win, storage);
  current = flow;
  await settle();
  return { doc, app, flow, storage, asked, fire: (type, ev) => { for (const f of listeners[type] ?? []) f(ev); } };
}

test('account page: the address names the stage a signed-out visit opens on, and Back always leads to signing in', () => {
  assert.equal(landingStage(''), 'login');
  assert.equal(landingStage('#register'), 'register');
  assert.equal(landingStage('#recover'), 'recover');
  assert.equal(landingStage('#nonsense'), 'login');
  assert.equal(backOf('login', false), null);
  assert.equal(backOf('register', false), 'login');
  assert.equal(backOf('recover', false), 'login');
  assert.equal(backOf('password', true), 'in');
  assert.equal(backOf('register', true), 'in', 'a guest giving its account a name goes back to it');
});

test('account page: it wears the site\'s skin as the panel does', () => {
  assert.equal(ACCOUNT_PATH, '/account/index.html');
  const dressed = transformPanel('<html></html>');
  assert.ok(dressed.tags.some((tag) => tag.attrs?.id === 'enhanced-tokens'));
});

test('account page: making an account - the boxes, the codes shown once, then signed in with the session the game reads', async () => {
  const service = await standService();
  const page = await openPage(service, '#register');
  assert.equal(page.flow.stage, 'register');
  assert.deepEqual(inputs(page.app).map((i) => i.type), ['text', 'password', 'password', 'checkbox', 'checkbox']);
  assert.equal(inputs(page.app)[0].autocomplete, 'username');
  assert.equal(inputs(page.app)[1].autocomplete, 'new-password');
  assert.equal(page.doc.activeElement, inputs(page.app)[0], 'a new stage starts at its first field');
  page.flow.set('handle', 'Mira');
  page.flow.set('password', 'a good long one');
  page.flow.set('confirm', 'a good long one');
  button(page.app, 'Create account').click();
  await settle();
  assert.match(page.app.text, /Read|agree/i, 'the boxes come first');
  assert.equal(page.flow.stage, 'register');
  page.flow.agree('terms', true);
  page.flow.agree('privacy', true);
  button(page.app, 'Create account').click();
  await settle();
  assert.equal(page.flow.stage, 'code');
  const codes = page.app.all.filter((n) => n.tag === 'li');
  assert.ok(codes.length >= 1, 'the codes are on the page');
  assert.equal(button(page.app, 'Back'), undefined, 'no way off the codes but saying they are written down');
  button(page.app, 'I have written them down').click();
  await settle();
  assert.equal(page.flow.stage, 'in');
  assert.match(page.app.text, /Mira/);
  const play = page.app.all.find((n) => n.dataset.key === 'act:play');
  assert.equal(play.href, '../play/');
  assert.equal(storedSession(page.storage)?.kind, 'linked', 'the game at /play/ reads this session');
});

test('account page: a wrong password is said as an alert, the right one signs in, and signing out lands on the form with its word', async () => {
  const service = await standService();
  await service.registered('Avel');
  const page = await openPage(service);
  assert.equal(page.flow.stage, 'login');
  assert.ok(button(page.app, 'Create account') && button(page.app, 'Lost your password?'), 'the other two ways are beside the form');
  page.flow.set('handle', 'Avel');
  page.flow.set('password', 'not the password');
  button(page.app, 'Sign in').click();
  await settle();
  const why = page.app.all.find((n) => n.className.includes('acctwhy'));
  assert.equal(why.attrs.role, 'alert');
  assert.ok(why.text.length > 0);
  page.flow.set('password', 'a good long one');
  button(page.app, 'Sign in').click();
  await settle();
  assert.equal(page.flow.stage, 'in');
  assert.ok(button(page.app, 'Change password') && button(page.app, 'Make new codes'));
  button(page.app, 'Sign out').click();
  await settle();
  assert.equal(page.flow.stage, 'login', 'signed out, the page is the form again');
  assert.equal(storedSession(page.storage), null);
});

test('account page: a session the game already holds opens on the profile, and the game signing out elsewhere shows here', async () => {
  const service = await standService({ BOT_URL: 'https://bot.test' });
  const avel = await service.registered('Avel');
  const storage = memory();
  storage.setItem('dagger.account.session', JSON.stringify({ id: avel.id, name: 'Avel', kind: 'linked', sessionId: 's', secret: avel.secret }));
  const page = await openPage(service, '#register', storage);
  assert.equal(page.flow.stage, 'in', 'signed in already: the address does not send it to a form');
  assert.match(page.app.text, /Sign in with Discord/, 'Discord\'s sign-in, as the game\'s card offers it');
  storage.removeItem('dagger.account.session');
  page.fire('storage', { key: 'dagger.account.session' });
  await settle();
  assert.equal(page.flow.stage, 'login');
});

test('account page: a redraw keeps the player\'s place in the field they are typing in', () => {
  const { doc } = fakeDoc();
  const flow = { stage: 'login', values: {}, agreed: {}, error: '', note: '', busy: false, set() {}, submit() {}, go() {}, agree() {} };
  const page = accountPage(doc, flow);
  page.paint();
  const password = page.root.all.filter((n) => n.tag === 'input')[1];
  password.focus();
  password.selectionStart = 3;
  password.selectionEnd = 5;
  flow.error = 'That username and password do not match.';
  page.paint();
  const again = page.root.all.filter((n) => n.tag === 'input')[1];
  assert.notEqual(again, password, 'drawn anew');
  assert.equal(doc.activeElement, again, 'the focus comes back to the same field');
  assert.deepEqual(again.caret, [3, 5], 'and the caret where it was');
});

test('account page: back from Discord\'s sign-in, the page reads the account again so the link shows', async () => {
  const service = await standService({ BOT_URL: 'https://bot.test' });
  const avel = await service.registered('Avel');
  const storage = memory();
  storage.setItem('dagger.account.session', JSON.stringify({ id: avel.id, name: 'Avel', kind: 'linked', sessionId: 's', secret: avel.secret }));
  const page = await openPage(service, '', storage);
  const reads = () => page.asked.filter((url) => url.endsWith('/v1/account')).length;
  const before = reads();
  page.fire('focus');
  await settle();
  assert.equal(reads(), before, 'nothing pending: a focus asks nothing');
  assert.equal(await page.flow.askDiscordSignIn(), true);
  page.fire('focus');
  await settle();
  assert.equal(reads(), before + 1, 'a sign-in pending: read again on the focus');
});
