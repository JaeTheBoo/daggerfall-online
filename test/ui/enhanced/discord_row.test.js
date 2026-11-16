// The account card's Discord row and the flow behind it: a link is made on the account page, where the account proves
// its password and signs in to Discord; the row opens it, says where to go, shows a link the account read reports, and
// unlinks through the service's own route.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { discordRow } from '../../../src/ui/enhanced/discordRow.js';
import { AccountFlow } from '../../../src/ui/accountFlow.js';
import { SESSION_KEY, DEFAULT_ACCOUNT_SERVICE } from '../../../src/net/accountClient.js';

/** Elements as plain objects: a tag, a class, text and children. */
const el = (tag, cls = '', txt = '') => ({ tag, cls, text: txt, kids: [], append(...k) { this.kids.push(...k); } });
const act = (label, onclick, o = {}) => ({ tag: 'button', label, onclick, ...o });
const words = (n) => (n ? [n.text, n.label, ...(n.kids ?? []).map(words)].filter(Boolean).join(' | ') : '');
const buttonOf = (n, label) => (n?.label === label ? n : (n?.kids ?? []).map((k) => buttonOf(k, label)).find(Boolean));

test('the row: none for a guest or a service without the PDA; Link Discord opens the account page by the press; Linked as a name with Unlink', () => {
  const opened = [];
  let away = 0;
  const flow = { account: { handle: 'Avel' }, discord: { linked: false, canLink: true }, discordAway: false, busy: false, awayToLinkDiscord: () => { away += 1; return true; } };
  const o = { el, act, open: (href) => opened.push(href), pageOf: (hash) => `page${hash}` };
  assert.equal(discordRow({ flow: { ...flow, account: { handle: null } }, ...o }), null);
  assert.equal(discordRow({ flow: { ...flow, discord: null }, ...o }), null);
  assert.equal(discordRow({ flow: { ...flow, discord: { canLink: false } }, ...o }), null);
  const row = discordRow({ flow, ...o });
  assert.match(words(row), /Keep your journal in Discord/);
  assert.doesNotMatch(words(row), /code/i, 'no code is offered');
  buttonOf(row, 'Link Discord').onclick();
  assert.deepEqual([opened, away], [['page'], 1]);
  assert.match(words(discordRow({ flow: { ...flow, discordAway: true }, ...o })), /on your account page, then come back/);
  const linked = discordRow({ flow: { ...flow, discord: { linked: true, canLink: true, name: 'avel' } }, ...o });
  assert.match(words(linked), /Linked as avel/);
  assert.match(words(linked), /Unlink/);
});

test('the row: with the website\'s door shut, no button: the desktop app is sent to the launcher while its door is open, else told linking is not open', () => {
  const flow = { account: { handle: 'Avel' }, discordAway: false, busy: false, awayToLinkDiscord: () => true };
  const o = { el, act, open: () => assert.fail('nothing opens'), pageOf: (hash) => `page${hash}` };
  const shut = (discord, home) => discordRow({ flow: { ...flow, discord: { linked: false, canLink: true, ...discord } }, ...o, home });
  for (const row of [shut({ site: false, signIn: true }, 'launcher'), shut({ site: false, signIn: false }, 'launcher'), shut({ site: false, signIn: true }, 'website')]) {
    assert.equal(buttonOf(row, 'Link Discord'), undefined);
  }
  assert.match(words(shut({ site: false, signIn: true }, 'launcher')), /in the launcher/);
  assert.match(words(shut({ site: false, signIn: false }, 'launcher')), /not open yet/);
  assert.match(words(shut({ site: false, signIn: true }, 'website')), /not open yet/, 'the web has no launcher');
  assert.ok(buttonOf(shut({ site: true, signIn: false }, 'website'), 'Link Discord'), 'the website\'s door open: the page');
  const linked = discordRow({ flow: { ...flow, discord: { linked: true, canLink: true, site: false, name: 'avel' } }, ...o });
  assert.match(words(linked), /Unlink/, 'a link is unlinked here whatever door is open');
});

test('the flow: back from the account page, a link the next read reports is said once; unlinking asks the service', async () => {
  const calls = [];
  let linked = false;
  const accountRead = () => ({ account: { id: 'acct-aaaaaaaaaaaa', name: 'Avel', kind: 'linked', handle: 'Avel' }, devices: [], discord: { linked, name: linked ? 'avel' : null, linkedAt: linked ? 1 : null, canLink: true } });
  const fetch = async (url) => {
    const path = url.replace(DEFAULT_ACCOUNT_SERVICE, '').replace(/^https?:\/\/[^/]+/, '');
    calls.push(path);
    const body = path === '/v1/account' ? accountRead() : path === '/v1/discord/unlink' ? { unlinked: 1, name: 'Avel' } : null;
    return { ok: !!body, status: body ? 200 : 404, json: async () => body ?? { error: 'not-found' } };
  };
  const m = new Map([[SESSION_KEY, JSON.stringify({ id: 'acct-aaaaaaaaaaaa', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'sec' })]]);
  const storage = { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) };
  const flow = AccountFlow({ io: { fetch }, storage });
  await flow.start();
  assert.equal(flow.stage, 'in');
  assert.equal(flow.awayToLinkDiscord(), true);
  assert.equal(flow.discordAway, true);
  linked = true;
  assert.equal(await flow.refresh(), true);
  assert.equal(flow.discordAway, false);
  assert.match(flow.note, /Discord linked/);
  assert.equal(await flow.unlinkDiscord(), true);
  assert.equal(flow.discord.linked, false);
  assert.ok(calls.includes('/v1/discord/unlink'));
  assert.ok(!calls.some((c) => /code|link\/start/.test(c)), 'the game starts no link itself');
});

test('the card: back with the focus from linking on the account page, it reads the account again', async () => {
  const { accountCard } = await import('../../../src/ui/enhanced/enhancedAccount.js');
  let reads = 0;
  const fetch = async (url) => {
    const path = url.replace(DEFAULT_ACCOUNT_SERVICE, '').replace(/^https?:\/\/[^/]+/, '');
    if (path === '/v1/account') reads += 1;
    const body = path === '/v1/account' ? { account: { id: 'acct-aaaaaaaaaaaa', name: 'Avel', kind: 'linked', handle: 'Avel' }, devices: [], discord: { linked: false, canLink: true } } : null;
    return { ok: !!body, status: body ? 200 : 404, json: async () => body ?? { error: 'not-found' } };
  };
  const m = new Map([[SESSION_KEY, JSON.stringify({ id: 'acct-aaaaaaaaaaaa', name: 'Avel', kind: 'linked', sessionId: 's', secret: 'sec' })]]);
  const flow = AccountFlow({ io: { fetch }, storage: { getItem: (k) => m.get(k) ?? null, setItem: (k, v) => m.set(k, String(v)), removeItem: (k) => m.delete(k) } });
  await flow.start();
  const heard = {};
  const win = { addEventListener: (type, fn) => { heard[type] = fn; }, removeEventListener() {} };
  const mk = (tag) => { const n = { tag, children: [], attrs: {}, append: (...k) => n.children.push(...k.filter(Boolean)), setAttribute: (k, v) => { n.attrs[k] = v; } }; return n; };
  const card = accountCard({ createElement: mk, defaultView: win }, flow);
  card.root.isConnected = true;
  const before = reads;
  heard.focus();
  await new Promise((res) => setTimeout(res, 5));
  assert.equal(reads, before, 'nothing asked while nothing waits');
  flow.awayToLinkDiscord();
  heard.focus();
  await new Promise((res) => setTimeout(res, 5));
  assert.equal(reads, before + 1, 'back from the account page, the link is read');
  card.off();
});
