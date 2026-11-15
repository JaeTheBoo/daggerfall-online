// The Account page's Discord parts over the real account service: the row that links and unlinks, signing in with
// Discord through a device code, and what the page says when a browser comes back from Discord.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { siteDocument, siteStorageFake } from '../siteDom.mjs';
import { sitePage } from '../../src/site/siteMap.js';
import { transformSitePage } from '../../scripts/siteHtml.mjs';
import { readSession, keepSession } from '../../src/site/account/siteSession.js';
import { mountAccount } from '../../src/site/pages/accountPage.js';
import { discordAddressOk, DISCORD_DEVICE_KEY, finishDiscordSignIn } from '../../src/site/account/accountFlows.js';
import { drawDiscordLink } from '../../src/site/account/accountDesk.js';
import { refusalText } from '../../src/site/account/refusalWords.js';
import { DISCORD_CALLBACK_PATH } from '../../src/net/sitePaths.js';
import { DISCORD_RESULTS } from '../../server-account/src/discordSite.js';

const ON = { DISCORD_LINK: 'on', DISCORD_CLIENT_ID: '112233445566778899', DISCORD_CLIENT_SECRET: 'secret', SITE_URL: 'https://site.example', DISCORD_SIGN_IN: 'on', DEVICE_SIGN_IN: 'on' };
const BASE = 'https://accounts.invalid';
const ioOf = (stood) => ({ fetch: (url, init) => stood.fetch(url, init), base: BASE });
const pageDoc = () => {
  const page = sitePage('account');
  return siteDocument(transformSitePage(readFileSync(new URL(`../../${page.dir}/index.html`, import.meta.url), 'utf8'), page).html);
};
const shown = (doc) => doc.querySelectorAll('[data-view]').filter((section) => !section.hidden).map((section) => section.getAttribute('data-view'));

/** Discord standing in for the service's own calls: a code names a user. */
function withDiscord(t, users) {
  const real = globalThis.fetch;
  t.after(() => {
    globalThis.fetch = real;
  });
  globalThis.fetch = async (url, init = {}) => {
    if (String(url).endsWith('/oauth2/token')) return Response.json({ access_token: `at-${new URLSearchParams(init.body).get('code')}` });
    if (String(url).endsWith('/users/@me')) return Response.json(users[init.headers.authorization.slice('Bearer at-'.length)] ?? {});
    return new Response('{}', { status: 404 });
  };
}

async function pageOf(stood, { signedIn = true } = {}) {
  const who = await stood.registered('Nystul');
  const storage = siteStorageFake();
  const tab = siteStorageFake();
  if (signedIn) keepSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: 's', secret: who.secret });
  const doc = pageDoc();
  const left = [];
  const at = { hash: '' };
  const page = mountAccount(doc, { via: ioOf(stood), storage, tab, hash: () => at.hash, go: (next) => { at.hash = next ? `#${next}` : ''; }, leaveTo: (url) => left.push(url) });
  await page.learn();
  await page.refresh();
  return { who, storage, tab, doc, page, left };
}

test('SITE-DISCORD the row links an account by a trip to Discord, and unlinks it', async (t) => {
  const stood = await standService(ON);
  withDiscord(t, { good: { id: '424242424242', username: 'nystul_d', global_name: 'Nystul D' } });
  const { doc, left, page } = await pageOf(stood);
  const row = () => doc.getElementById('desk-links').querySelector('[data-link]');
  assert.equal(row().querySelector('button').textContent, 'Link Discord');
  await row().querySelector('button').fire('click');
  assert.equal(left.length, 1);
  assert.ok(discordAddressOk(left[0]), 'the browser is sent to Discord\'s own address and nowhere else');

  const back = await stood.fetch(`${BASE}${DISCORD_CALLBACK_PATH}?code=good&state=${encodeURIComponent(new URL(left[0]).searchParams.get('state'))}`, { redirect: 'manual' });
  assert.equal(back.headers.get('location'), 'https://site.example/account/?discord=linked#overview');
  await page.refresh();
  await page.fromDiscord('linked');
  assert.equal(doc.getElementById('said-desk').textContent, 'Your Discord account is linked.');
  assert.equal(row().querySelector('.state').textContent, 'Linked as Nystul D');
  assert.equal(doc.getElementById('desk-links').querySelectorAll('[data-link]').length, 1, 'the row is drawn once');
  await row().querySelector('button').fire('click');
  assert.equal(row().querySelector('button').textContent, 'Link Discord', 'unlinked');
  await page.fromDiscord('taken');
  assert.equal(doc.getElementById('said-desk').textContent, refusalText('discord-taken'));
});

test('SITE-DISCORD a linked account signs in with Discord, and the page takes its session on the way back', async (t) => {
  const stood = await standService(ON);
  withDiscord(t, { mine: { id: '565656565656', username: 'nystul_d' } });
  const { doc, who, storage, tab, left, page } = await pageOf(stood, { signedIn: false });
  stood.env.DB._raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('565656565656', ?, 'nystul_d', 1)").run(who.id);
  assert.equal(doc.getElementById('sign-in-discord').parentNode.hidden, false);
  await doc.getElementById('sign-in-discord').fire('click');
  assert.ok(discordAddressOk(left[0]));
  assert.match(tab.getItem(DISCORD_DEVICE_KEY), /^[A-Za-z0-9_-]{43}$/, 'the code\'s secret stays in this tab');
  assert.equal(left[0].includes(tab.getItem(DISCORD_DEVICE_KEY)), false, 'and never rides the address');

  await page.fromDiscord('signed');
  assert.equal(doc.getElementById('said-sign-in').textContent, refusalText('discord-failed'), 'a trip that never came back signs nobody in');
  assert.equal(readSession(storage), null);

  await doc.getElementById('sign-in-discord').fire('click');
  const state = new URL(left[1]).searchParams.get('state');
  const back = await stood.fetch(`${BASE}${DISCORD_CALLBACK_PATH}?code=mine&state=${encodeURIComponent(state)}`, { redirect: 'manual' });
  assert.equal(back.headers.get('location'), 'https://site.example/account/?discord=signed#sign-in');
  await page.fromDiscord('signed');
  assert.deepEqual(shown(doc), ['desk']);
  assert.equal(readSession(storage).id, who.id);
  assert.equal(tab.getItem(DISCORD_DEVICE_KEY), null, 'the secret is spent');
  assert.deepEqual(await finishDiscordSignIn(ioOf(stood), storage, tab), { ok: false, error: 'discord-failed' });
});

test('SITE-DISCORD the page offers Discord only where the service has it on, and says each way back', async () => {
  const off = await pageOf(await standService(), { signedIn: false });
  assert.equal(off.doc.getElementById('sign-in-discord').parentNode.hidden, true);
  const desk = await pageOf(await standService());
  assert.equal(desk.doc.getElementById('desk-links').querySelector('[data-link]'), null);
  await off.page.fromDiscord('failed');
  assert.equal(off.doc.getElementById('said-sign-in').textContent, refusalText('discord-failed'));
  await off.page.fromDiscord('banned');
  assert.equal(off.doc.getElementById('said-sign-in').textContent, 'This account is banned.');
  assert.equal(await off.page.fromDiscord(null), undefined);
  for (const word of DISCORD_RESULTS) assert.ok(['linked', 'signed', 'taken', 'banned', 'failed'].includes(word));
  assert.equal(discordAddressOk('https://discord.com.evil.example/oauth2/authorize?x'), false);
  assert.equal(discordAddressOk('javascript:alert(1)'), false);
  const doc = siteDocument();
  const into = doc.createElement('ul');
  assert.equal(drawDiscordLink(doc, into, { on: false }, { onLink() {}, onUnlink() {} }), 0);
  assert.equal(drawDiscordLink(doc, into, { on: true, linked: { name: '<b>x</b>', at: 1 } }, { onLink() {}, onUnlink() {} }), 1);
  assert.equal(into.querySelectorAll('b').length, 0);
});
