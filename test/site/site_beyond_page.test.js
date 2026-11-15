// The site's pages beyond the account: the halls, a character's page, and on the Account page the store, a gift
// code, the switch that shows a character, and this browser's notifications - over the real account service.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { standStaff } from '../staffRig.mjs';
import { siteDocument, siteStorageFake } from '../siteDom.mjs';
import { sitePage } from '../../src/site/siteMap.js';
import { transformSitePage, PUSH_WORKER_FILE } from '../../scripts/siteHtml.mjs';
import { keepSiteSession } from '../../src/site/account/siteSession.js';
import { mountAccount } from '../../src/site/pages/accountPage.js';
import { showHalls } from '../../src/site/pages/hallsPage.js';
import { showCharacter } from '../../src/site/pages/characterPage.js';
import { drawHalls, pageCharacterLine, guildLine, pageCharacterId, HALLS } from '../../src/site/hallsView.js';
import { drawStore, drawPublicChars, packPriceText, buyAddressOk, pushWords } from '../../src/site/account/deskStore.js';
import { pushHere, subscribePush, unsubscribePush, pushSubscription, PUSH_WORKER, PUSH_WORDS_KEY } from '../../src/site/account/pushBrowser.js';
import { siteRefusalText } from '../../src/site/account/refusalWords.js';
import { _resetSiteHallsForTests } from '../../server-account/src/siteHalls.js';
import { SITE_HALLS_PATH } from '../../src/net/sitePaths.js';

const BASE = 'https://accounts.invalid';
const ioOf = (stood) => ({ fetch: (url, init) => stood.fetch(url, init), base: BASE });
const pageDoc = (id) => {
  const page = sitePage(id);
  return siteDocument(transformSitePage(readFileSync(new URL(`../../${page.dir}/index.html`, import.meta.url), 'utf8'), page).html);
};
const fill = (doc, formId, values) => {
  const form = doc.getElementById(formId);
  for (const input of form.querySelectorAll('[name]')) input.value = values[input.getAttribute('name')] ?? '';
  return form.fire('submit');
};

/** A browser that can be told by push: its permission, its worker's subscription, its cache. */
function pushScope({ permission = 'granted' } = {}) {
  const state = { sub: null, registered: [], words: null };
  const manager = {
    getSubscription: async () => state.sub,
    subscribe: async (options) => {
      state.sub = {
        endpoint: 'https://fcm.googleapis.com/fcm/send/abc',
        options,
        toJSON: () => ({ endpoint: 'https://fcm.googleapis.com/fcm/send/abc', keys: { p256dh: state.keys.p256dh, auth: state.keys.auth } }),
        unsubscribe: async () => { state.sub = null; return true; },
      };
      return state.sub;
    },
  };
  const worker = { pushManager: manager };
  return {
    state,
    PushManager: function PushManager() {},
    Notification: Object.assign(function Notification() {}, { requestPermission: async () => permission }),
    Response: globalThis.Response,
    caches: { open: async () => ({ put: async (key, res) => { state.words = [key, await res.json()]; } }) },
    navigator: { serviceWorker: { register: async (url, how) => { state.registered.push([url, how]); return worker; }, ready: Promise.resolve(worker), getRegistration: async () => (state.registered.length ? worker : undefined) } },
  };
}

async function deskOf(stood, { hash = '', ...extra } = {}) {
  const who = await stood.registered('Nystul');
  const storage = siteStorageFake();
  keepSiteSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: 's', secret: who.secret });
  const doc = pageDoc('account');
  const at = { hash };
  const page = mountAccount(doc, { via: ioOf(stood), storage, ...extra, hash: () => at.hash, go: () => {} });
  await page.learn();
  await page.refresh();
  return { who, doc, page, at };
}

test('SITE-BEYOND the halls draw each season\'s champion by name, and say so where there is none', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const who = await stood.registered('Champion');
  stood.env.DB._raw.prepare('INSERT INTO arena_champions (season, player, at) VALUES (3, ?, 1)').run(who.id);
  stood.env.DB._raw.prepare("INSERT INTO eg_champions (season, bracket, account) VALUES (2, 'solo', ?)").run(who.id);
  const doc = pageDoc('halls');
  const answer = await (await stood.fetch(`${BASE}${SITE_HALLS_PATH}`)).json();
  assert.equal(showHalls(doc, { ok: true, data: answer }), 2);
  const wins = doc.getElementById('halls').children;
  assert.deepEqual(wins.map((win) => win.querySelector('h2').textContent), ['The Arena', 'Iliac Hand', "The King's Gambit", 'The Elite Breach']);
  assert.equal(wins[0].querySelector('.name').textContent, 'Champion');
  assert.equal(wins[0].querySelector('.place').textContent, 'Season 3');
  assert.equal(wins[3].querySelector('.place').textContent, 'Season 2, solo');
  assert.equal(wins[1].querySelector('.note').textContent, 'No champion yet.');
  assert.equal(doc.getElementById('halls-said').hidden, true);
  assert.equal(showHalls(doc, { ok: false, error: 'site-closed' }), 0);
  assert.equal(doc.getElementById('halls-said').hidden, false);
  const into = siteDocument().createElement('div');
  drawHalls(siteDocument(), into, { arena: [{ season: 1, name: '<b>x</b>' }, { season: 2, name: null }, { name: 'no season' }] });
  assert.equal(into.querySelectorAll('b').length, 0);
  assert.deepEqual(into.querySelectorAll('.name').map((node) => node.textContent), ['<b>x</b>', 'A player who has left']);
  assert.equal(HALLS.length, 4);
});

test('SITE-BEYOND a character\'s page says what its record says, or that it is not shown', () => {
  const doc = pageDoc('character');
  assert.equal(showCharacter(doc, null, ''), false);
  assert.equal(doc.getElementById('character').hidden, true);
  assert.match(doc.getElementById('character-said').textContent, /^This character is not shown/);
  const who = { name: 'Zoe <i>the</i> Bold', level: 12, race: 'Breton', className: 'Mage', guild: { name: 'The Test', tag: 'TST' }, fallen: false };
  assert.equal(showCharacter(doc, who, `${BASE}/v1/site/card?id=r1`), true);
  assert.equal(doc.getElementById('character-name').textContent, 'Zoe <i>the</i> Bold');
  assert.equal(doc.getElementById('character').querySelectorAll('i').length, 0);
  assert.equal(doc.getElementById('character-what').textContent, 'Level 12, Breton, Mage');
  assert.equal(doc.getElementById('character-guild').textContent, '[TST] The Test');
  assert.equal(doc.getElementById('character-fallen').hidden, true);
  assert.equal(doc.getElementById('character-card').getAttribute('data-card'), `${BASE}/v1/site/card?id=r1`);
  assert.equal(pageCharacterLine({ level: null, race: 'Nord' }), 'Nord');
  assert.equal(guildLine(null), '');
  assert.equal(pageCharacterId(`?id=r${'a'.repeat(20)}`), `r${'a'.repeat(20)}`);
  assert.equal(pageCharacterId('?id=<script>'), '');
});

test('SITE-BEYOND the store lists the Aurum packs on sale, each with the service\'s own Buy page', () => {
  const doc = siteDocument();
  const into = doc.createElement('ul');
  const shop = { on: true, wares: [{ id: 'aurum500', sale: true, cents: 499, buy: `${BASE}/v1/shop/buy?t=ticket` }, { id: 'aurum1200', sale: true, cents: 999, buy: 'https://evil.example/v1/shop/buy?t=x' }, { id: 'title', sale: true, price: 300 }, { id: 'aurum9', sale: false, cents: 1 }] };
  assert.equal(drawStore(doc, into, shop, BASE, 'en'), 2);
  assert.equal(into.children[0].querySelector('.place').textContent, '$4.99');
  assert.equal(into.children[0].querySelector('a').getAttribute('href'), `${BASE}/v1/shop/buy?t=ticket`);
  assert.equal(into.children[0].querySelector('a').getAttribute('rel'), 'noopener');
  assert.equal(into.children[1].querySelector('a'), null, 'a Buy that leads anywhere else is not offered');
  assert.equal(drawStore(doc, into, { on: false, wares: shop.wares }, BASE, 'en'), 0);
  assert.equal(into.textContent, 'Nothing is on sale right now.');
  assert.equal(buyAddressOk(`${BASE}/v1/shop/buy?t=1`, BASE), true);
  assert.equal(buyAddressOk(`${BASE}.evil/v1/shop/buy?t=1`, BASE), false);
  assert.match(packPriceText(1050, 'en'), /10\.50/);
});

test('SITE-BEYOND a gift code is redeemed from the Account page, once', async (t) => {
  const stood = await standStaff({ GIFT_CODES: 'on', AURUM_OPEN: 'on' });
  t.after(stood.restore);
  const made = (await stood.staff('/v1/staff/gift/make', { aurum: 250, uses: 5, days: 3 }, stood.chief.session)).body;
  const { doc } = await deskOf(stood);
  assert.equal(doc.getElementById('form-gift').parentNode.hidden, false);
  await fill(doc, 'form-gift', { code: 'AAAAA-BBBBB-CCCCC' });
  assert.equal(doc.getElementById('said-gift').textContent, siteRefusalText('gift-code'));
  await fill(doc, 'form-gift', { code: made.code });
  assert.equal(doc.getElementById('said-gift').textContent, 'You received 250 Aurum.');
  assert.equal(doc.getElementById('form-gift').querySelector('[name]').value, made.code, 'a code is not a password: the field is left as typed');
  await fill(doc, 'form-gift', { code: made.code });
  assert.equal(doc.getElementById('said-gift').textContent, siteRefusalText('gift-used'));
  const off = await deskOf(await standService());
  assert.equal(off.doc.getElementById('form-gift').parentNode.hidden, true);
});

test('SITE-BEYOND a character is shown on the website by its owner\'s own switch', async () => {
  const stood = await standService({ SITE_FEEDS: 'on' });
  _resetSiteHallsForTests();
  const { doc, who } = await deskOf(stood);
  assert.match(doc.getElementById('desk-pages').textContent, /No characters yet/);
  const id = `r${'b'.repeat(20)}`;
  stood.env.DB._raw.prepare("INSERT INTO realm_characters (id, player, name, summary, seq, bytes, created_at, updated_at) VALUES (?, ?, 'Zoe', '{}', 1, 10, 1, 1)").run(id, who.id);
  const again = await deskOf2(stood, who);
  const row = () => again.getElementById('desk-pages').children[0];
  assert.equal(row().querySelector('button').textContent, 'Show on the website');
  assert.equal(row().querySelector('a'), null);
  await row().querySelector('button').fire('click');
  assert.equal(row().querySelector('button').textContent, 'Hide');
  assert.equal(row().querySelector('a').getAttribute('href'), `../character/?id=${id}`);
  assert.equal((await stood.fetch(`${BASE}/v1/site/character?id=${id}`)).status, 200);
  await row().querySelector('button').fire('click');
  assert.equal(row().querySelector('button').textContent, 'Show on the website');
  const none = siteDocument().createElement('ul');
  assert.equal(drawPublicChars(siteDocument(), none, [null, { name: 'x' }], () => {}), 0);
});

async function deskOf2(stood, who) {
  const storage = siteStorageFake();
  keepSiteSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: 's', secret: who.secret });
  const doc = pageDoc('account');
  const page = mountAccount(doc, { via: ioOf(stood), storage, hash: () => '' });
  await page.learn();
  await page.refresh();
  return doc;
}

test('SITE-BEYOND this browser is subscribed to notifications and unsubscribed, by one button', async () => {
  const { subtle } = globalThis.crypto;
  const pair = await subtle.generateKey({ name: 'ECDSA', namedCurve: 'P-256' }, true, ['sign', 'verify']);
  const jwk = await subtle.exportKey('jwk', pair.privateKey);
  const env = { WEB_PUSH: 'on', VAPID_PUBLIC_KEY: Buffer.from(await subtle.exportKey('raw', pair.publicKey)).toString('base64url'), VAPID_PRIVATE_KEY: jwk.d };
  const stood = await standService(env);
  const scope = pushScope();
  const browser = await subtle.generateKey({ name: 'ECDH', namedCurve: 'P-256' }, true, ['deriveBits']);
  scope.state.keys = { p256dh: Buffer.from(await subtle.exportKey('raw', browser.publicKey)).toString('base64url'), auth: Buffer.from(globalThis.crypto.getRandomValues(new Uint8Array(16))).toString('base64url') };
  const { doc, who } = await deskOf(stood, { scope, hash: '#privacy' });
  const button = doc.getElementById('push-toggle');
  assert.equal(button.parentNode.parentNode.hidden, false);
  assert.equal(button.textContent, 'Turn notifications on');
  await button.fire('click');
  assert.equal(button.textContent, 'Turn notifications off');
  assert.deepEqual(scope.state.registered, [[PUSH_WORKER, { scope: './' }]], 'the worker is the Account page\'s alone');
  assert.deepEqual([...scope.state.sub.options.applicationServerKey], [...Buffer.from(env.VAPID_PUBLIC_KEY, 'base64url')]);
  assert.deepEqual(scope.state.words, [PUSH_WORDS_KEY, pushWords()], 'the worker is handed the reader\'s own words');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM push_subs').get().n, 1);
  await button.fire('click');
  assert.equal(button.textContent, 'Turn notifications on');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM push_subs').get().n, 0);

  // signing out takes the subscription with it: the next person at this browser is shown nothing of this account's
  await button.fire('click');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM push_subs').get().n, 1);
  await doc.getElementById('sign-out').fire('click');
  assert.equal(scope.state.sub, null, 'the browser is unsubscribed');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM push_subs').get().n, 0, 'and the service forgot it while the session still stood');

  const denied = pushScope({ permission: 'denied' });
  assert.deepEqual(await subscribePush(denied, env.VAPID_PUBLIC_KEY, {}), { ok: false, error: 'push-denied' });
  assert.equal(await unsubscribePush(denied), null);
  assert.equal(await pushSubscription({ navigator: { serviceWorker: { getRegistration: async () => Promise.reject(new Error('x')) } } }), null);
  assert.equal(pushHere(scope), true);
  assert.equal(pushHere({ navigator: {} }), false);
  const plain = await deskOf2(stood, who);
  assert.equal(plain.getElementById('push-toggle').parentNode.parentNode.hidden, true, 'a browser that cannot be told is not offered it');
});

test('SITE-BEYOND the push worker is a plain file beside the Account page, and shows only the words it was handed', () => {
  assert.equal(PUSH_WORKER_FILE, 'account/push-sw.js');
  const source = readFileSync(new URL(`../../${PUSH_WORKER_FILE}`, import.meta.url), 'utf8');
  assert.equal(/\bimport\b|importScripts|fetch\(/.test(source), false, 'it loads nothing and asks nothing');
  assert.match(source, /asked\.origin === self\.location\.origin/, 'a press opens this site alone, by its whole origin');
  assert.equal(/startsWith\(self\.location\.origin\)/.test(source), false, 'an address that only begins like the site\'s is not the site\'s');
  // the worker's own check, run: this site's addresses open as asked, and anything else opens the Account page itself
  const opened = [];
  const ears = {};
  const home = 'https://daggerfallonline.com/account/';
  const self = { location: { origin: 'https://daggerfallonline.com' }, addEventListener: (type, fn) => { ears[type] = fn; }, clients: { openWindow: (url) => opened.push(url) }, registration: { scope: home } };
  new Function('self', 'caches', source)(self, {});
  for (const url of ['https://daggerfallonline.com/account/#privacy', '/account/#privacy', 'https://daggerfallonline.com.evil.example/', 'https://daggerfallonline.com@evil.example/', 'javascript:alert(1)', undefined, 7])
    ears.notificationclick({ notification: { close() {}, data: { url } }, waitUntil() {} });
  assert.deepEqual(opened, ['https://daggerfallonline.com/account/#privacy', 'https://daggerfallonline.com/account/#privacy', home, home, home, home, `${home}7`]);
  assert.ok(opened.every((url) => new URL(url).origin === 'https://daggerfallonline.com'), 'no press ever opens another site');
  for (const key of Object.keys(pushWords())) assert.ok(source.includes(`'${key}'`) || source.includes(`${key}:`), `the worker has English for ${key}`);
});
