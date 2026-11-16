// The game signs no one in: signed out, the account card says where to (the launcher in the desktop app, the website's
// account page on the web), opens that page by the player's own press, and takes up a session made there.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { accountCard } from '../../../src/ui/enhanced/enhancedAccount.js';
import { ACCOUNT_PAGE, accountPageUrl, signedOutCard, signInHome } from '../../../src/ui/enhanced/signInElsewhere.js';
import { AccountFlow } from '../../../src/ui/accountFlow.js';
import { SESSION_KEY } from '../../../src/net/accountClient.js';
import { SITE_LIVE, SITE_ORIGIN } from '../../../src/site/siteMap.js';
import { readFileSync } from 'node:fs';

test('one account page: the service sends a browser back from Discord to the origin the game opens, and the site\'s own once live', () => {
  const toml = readFileSync(new URL('../../../server-account/wrangler.toml', import.meta.url), 'utf8');
  const told = /^#?\s*SITE_URL\s*=\s*"([^"]+)"/m.exec(toml)?.[1];
  assert.ok(told, 'wrangler.toml names SITE_URL, set or as its example');
  assert.equal(new URL(told).origin, new URL(ACCOUNT_PAGE).origin);
  if (SITE_LIVE) assert.equal(new URL(ACCOUNT_PAGE).origin, SITE_ORIGIN);
  assert.equal(new URL(ACCOUNT_PAGE).pathname, '/account/');
});

/** Elements as plain objects: a tag, a class, text, children and what a press does. */
function fakeDoc() {
  const listeners = {};
  const mk = (tag) => {
    const n = {
      tag, className: '', type: null, value: '', disabled: false, children: [], attrs: {},
      append: (...kids) => n.children.push(...kids.filter(Boolean)),
      setAttribute: (k, v) => { n.attrs[k] = String(v); },
      get text() { return [n._txt, ...n.children.map((c) => c.text)].filter(Boolean).join(' '); },
      get all() { return [n, ...n.children.flatMap((c) => c.all)]; },
      isConnected: true,
    };
    Object.defineProperty(n, 'textContent', { get: () => n._txt ?? null, set: (v) => { n._txt = v; if (v === '') n.children.length = 0; } });
    return n;
  };
  const win = {
    addEventListener: (type, f) => { (listeners[type] ??= []).push(f); },
    removeEventListener: (type, f) => { listeners[type] = (listeners[type] ?? []).filter((g) => g !== f); },
    fire: (type, ev = {}) => { for (const f of listeners[type] ?? []) f(ev); },
  };
  return { createElement: mk, defaultView: win };
}
const storage = () => {
  const m = new Map();
  return { m, getItem: (k) => (m.has(k) ? m.get(k) : null), setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
};
const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

test('sign-in elsewhere: the app signs in at the launcher, the web at the account page beside the game, on its own origin', () => {
  assert.equal(signInHome(undefined), 'website');
  assert.equal(signInHome({ platform: 'win32' }), 'launcher');
  assert.equal(accountPageUrl('#create', { href: 'https://daggerfalljs.dev/play/', protocol: 'https:' }, undefined), 'https://daggerfalljs.dev/account/#create');
  assert.equal(accountPageUrl('', { href: 'http://localhost:5173/play/index.html', protocol: 'http:' }, undefined), 'http://localhost:5173/account/', 'a dev server\'s own page');
  assert.equal(accountPageUrl('#create', { href: 'dagger://game/play/index.html', protocol: 'dagger:' }, { platform: 'win32' }), `${ACCOUNT_PAGE}#create`, 'the app opens the website itself');
  const app = signedOutCard('launcher', (hash) => `page${hash}`);
  assert.match(app.blurb, /launcher/);
  assert.deepEqual(app.acts.map((a) => [a.key, a.href, a.primary]), [['register', 'page#create', true]]);
  const web = signedOutCard('website', (hash) => `page${hash}`);
  assert.deepEqual(web.acts.map((a) => [a.key, a.href, a.primary]), [['login', 'page', true], ['register', 'page#create', false]]);
});

test('sign-in elsewhere: signed out, the card asks for nothing and its Sign in opens the account page in a new window', async () => {
  const opened = [];
  const realOpen = globalThis.open;
  globalThis.open = (...args) => { opened.push(args); };
  try {
    const flow = AccountFlow({ io: { fetch: async () => { throw new Error('no network'); } }, storage: storage() });
    const doc = fakeDoc();
    const card = accountCard(doc, flow);
    await flow.start();
    card.paint();
    assert.equal(flow.stage, 'out');
    assert.equal(card.root.all.filter((n) => n.tag === 'input').length, 0, 'no username or password field in the game');
    assert.match(card.root.text, /account page/);
    const buttons = card.root.all.filter((n) => n.tag === 'button');
    assert.deepEqual(buttons.map((b) => b.textContent), ['Sign in', 'Create account']);
    buttons[0].onclick();
    assert.equal(opened.length, 1);
    assert.equal(opened[0][1], '_blank');
    assert.equal(opened[0][2], 'noopener');
    assert.equal(flow.stage, 'out', 'the press opens a page; the game signs no one in');
  } finally {
    globalThis.open = realOpen;
  }
});

test('sign-in elsewhere: a session the account page wrote is taken up on the focus or the storage event, asking only then', async () => {
  const store = storage();
  const asked = [];
  const fetch = async (url) => {
    asked.push(url);
    const body = { account: { id: 'acct-aaaaaaaaaaaa', name: 'Avel', kind: 'linked', handle: 'Avel' }, devices: [] };
    return { ok: true, status: 200, headers: { get: () => null }, json: async () => body };
  };
  const flow = AccountFlow({ io: { fetch }, storage: store });
  const doc = fakeDoc();
  accountCard(doc, flow);
  await flow.start();
  doc.defaultView.fire('focus');
  await settle();
  assert.deepEqual(asked, [], 'no session: a focus asks nothing');
  store.setItem(SESSION_KEY, JSON.stringify({ id: 'acct-aaaaaaaaaaaa', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'sec' }));
  doc.defaultView.fire('storage', { key: 'some.other.key' });
  await settle();
  assert.equal(flow.stage, 'out', 'another key is not a sign-in');
  doc.defaultView.fire('storage', { key: SESSION_KEY });
  for (let i = 0; i < 5 && flow.stage !== 'in'; i++) await settle();
  assert.equal(flow.stage, 'in');
  assert.equal(flow.account.handle, 'Avel');
  assert.equal(await flow.pickUp(), false, 'signed in, there is nothing to take up');
});

test('sign-in elsewhere: signed in, a sign-out or another account on the account page is read again here; a rewrite of the same session is not', async () => {
  const store = storage();
  const asked = [];
  const fetch = async (url, init) => {
    asked.push(url);
    const signedIn = String(init?.headers?.authorization ?? '').endsWith('sec');
    const body = signedIn ? { account: { id: 'acct-aaaaaaaaaaaa', name: 'Avel', kind: 'linked', handle: 'Avel' }, devices: [] } : { error: 'auth' };
    return { ok: signedIn, status: signedIn ? 200 : 401, headers: { get: () => null }, json: async () => body };
  };
  const old = JSON.stringify({ id: 'acct-aaaaaaaaaaaa', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'sec' });
  store.setItem(SESSION_KEY, old);
  const flow = AccountFlow({ io: { fetch }, storage: store });
  const doc = fakeDoc();
  accountCard(doc, flow);
  await flow.start();
  assert.equal(flow.stage, 'in');
  const reads = asked.length;
  doc.defaultView.fire('storage', { key: SESSION_KEY, oldValue: old, newValue: JSON.stringify({ ...JSON.parse(old), aura: 'x' }) });
  await settle();
  assert.equal(asked.length, reads, 'the same session rewritten asks nothing');
  store.removeItem(SESSION_KEY);
  doc.defaultView.fire('storage', { key: SESSION_KEY, oldValue: old, newValue: null });
  for (let i = 0; i < 5 && flow.stage !== 'out'; i++) await settle();
  assert.equal(flow.stage, 'out', 'signed out there, signed out here');
});
