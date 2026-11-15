// The Account page's security tab over the real account service: the desk's tabs, what the service has on, passkeys
// added and used from the page, a device approved by its code, one device signed out, and the proof a new account pays.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { siteDocument, siteStorageFake } from '../siteDom.mjs';
import { softAuthenticator, b64u, unb64u } from '../passkeyRig.mjs';
import { sitePage } from '../../src/site/siteMap.js';
import { transformSitePage } from '../../scripts/siteHtml.mjs';
import { readSession, keepSiteSession } from '../../src/site/account/siteSession.js';
import { createAccount } from '../../src/site/account/accountFlows.js';
import { readSiteConfig } from '../../src/site/account/accountApi.js';
import { mountAccount, tabFor, showTab, DESK_TABS } from '../../src/site/pages/accountPage.js';
import { drawPasskeys, deviceForText, deviceCodeOfHash, sureButton } from '../../src/site/account/deskSecurity.js';
import { passkeysHere, creationOptions, requestOptions, makePasskey, usePasskey } from '../../src/site/account/passkeyBrowser.js';
import { siteRefusalText } from '../../src/site/account/refusalWords.js';
import { accountRefusalText } from '../../src/net/accountClient.js';
import { SITE_CONFIG_PATH, DEVICE_START_PATH, DEVICE_POLL_PATH } from '../../src/net/sitePaths.js';
import { SITE_CONFIG_KEPT_S, siteConfig } from '../../server-account/src/site.js';
import { PROOF_BITS_MIN } from '../../src/net/admitProof.js';

const RP = 'play.example.test';
const ORIGIN = 'https://play.example.test';
const ALL_ON = { PASSKEY_RP_ID: RP, PASSKEY_ORIGINS: ORIGIN, DEVICE_SIGN_IN: 'on' };
const PASSWORD = 'a good long one';
const ioOf = (stood) => ({ fetch: (url, init) => stood.fetch(url, init), base: 'https://accounts.invalid' });
const pageDoc = () => {
  const page = sitePage('account');
  return siteDocument(transformSitePage(readFileSync(new URL(`../../${page.dir}/index.html`, import.meta.url), 'utf8'), page).html);
};
const fill = (doc, formId, values) => {
  const form = doc.getElementById(formId);
  for (const input of form.querySelectorAll('[name]')) input.value = values[input.getAttribute('name')] ?? '';
  return form.fire('submit');
};
const shown = (doc) => doc.querySelectorAll('[data-view]').filter((section) => !section.hidden).map((section) => section.getAttribute('data-view'));
const featuresShown = (doc) => [...new Set(doc.querySelectorAll('[data-feature]').filter((part) => !part.hidden).map((part) => part.getAttribute('data-feature')))].sort();

/** The browser's passkey door, answered by the rig's authenticator. */
const credentialsOf = (key) => ({
  async create({ publicKey }) {
    const made = await key.attest(b64u(publicKey.challenge), ORIGIN);
    return { rawId: unb64u(key.id).buffer, response: { clientDataJSON: unb64u(made.clientData).buffer, attestationObject: unb64u(made.attestation).buffer } };
  },
  async get({ publicKey }) {
    const said = await key.assert(b64u(publicKey.challenge), ORIGIN);
    return {
      rawId: unb64u(said.id).buffer,
      response: { clientDataJSON: unb64u(said.clientData).buffer, authenticatorData: unb64u(said.authData).buffer, signature: unb64u(said.signature).buffer, userHandle: null },
    };
  },
});

/** A page at its desk for a new registered account. */
async function deskOf(stood, { credentials = null, hash = '#security' } = {}) {
  const who = await stood.registered('Nystul');
  const storage = siteStorageFake();
  const session = stood.env.DB._raw.prepare('SELECT id FROM sessions WHERE player_id = ?').get(who.id);
  keepSiteSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: session.id, secret: who.secret });
  const doc = pageDoc();
  const at = { hash };
  const page = mountAccount(doc, { via: ioOf(stood), storage, label: 'Website (Test)', hash: () => at.hash, go: (next) => { at.hash = next ? `#${next}` : ''; }, credentials });
  await page.learn();
  await page.refresh();
  return { who, storage, doc, page, at };
}

test('SITE-SECURITY the desk has tabs, and a device\'s code opens the security tab', () => {
  assert.deepEqual(DESK_TABS, ['overview', 'security', 'privacy']);
  assert.equal(tabFor(''), 'overview');
  assert.equal(tabFor('#security'), 'security');
  assert.equal(tabFor('#device=ABCD-EFGH'), 'security');
  assert.equal(tabFor('#nonsense'), 'overview');
  const doc = pageDoc();
  assert.deepEqual(doc.querySelectorAll('[data-tab]').map((part) => part.getAttribute('data-tab')), DESK_TABS);
  showTab(doc, 'security');
  assert.deepEqual(doc.querySelectorAll('[data-tab]').map((part) => part.hidden), [true, false, true]);
  assert.deepEqual(doc.querySelectorAll('[data-tab-link]').map((link) => link.getAttribute('aria-current')), [null, 'page', null]);
  assert.equal(deviceCodeOfHash('#device=abcd-efgh'), 'ABCD-EFGH');
  assert.equal(deviceCodeOfHash('#device=<script>'), '');
  assert.equal(deviceCodeOfHash('#security'), '');
});

test('SITE-SECURITY the service says what it has on, and asks its database nothing to say it', async () => {
  const off = await standService();
  assert.deepEqual((await readSiteConfig(ioOf(off))).data, { passkeys: false, device: false, appeals: false, deletion: false, discord: false, discordSignIn: false, gifts: false, push: false, pages: false, exportData: false });
  const on = await standService(ALL_ON);
  const res = await on.fetch(`https://accounts.invalid${SITE_CONFIG_PATH}`);
  assert.equal(res.headers.get('cache-control'), `public, max-age=${SITE_CONFIG_KEPT_S}`);
  assert.deepEqual(await res.json(), { passkeys: true, device: true, appeals: false, deletion: false, discord: false, discordSignIn: false, gifts: false, push: false, pages: false, exportData: false });
  assert.equal((await on.call(SITE_CONFIG_PATH, {})).status, 405);
  assert.deepEqual(siteConfig({ DEVICE_SIGN_IN: 'on', APPEALS: 'on' }), { passkeys: false, device: true, appeals: true, deletion: false, discord: false, discordSignIn: false, gifts: false, push: false, pages: false, exportData: false });
});

test('SITE-SECURITY the page offers only what the service has on and the browser can do', async () => {
  const off = await deskOf(await standService(), { credentials: credentialsOf(await softAuthenticator({ rpId: RP })) });
  assert.deepEqual(featuresShown(off.doc), [], 'a service with nothing on');
  const noKeys = await deskOf(await standService(ALL_ON));
  assert.deepEqual(featuresShown(noKeys.doc), ['device'], 'a browser with no passkeys');
  const all = await deskOf(await standService(ALL_ON), { credentials: credentialsOf(await softAuthenticator({ rpId: RP })) });
  assert.deepEqual(featuresShown(all.doc), ['device', 'passkeys']);
  assert.equal(passkeysHere({ PublicKeyCredential: function () {}, navigator: { credentials: { create() {} } } }), true);
  assert.equal(passkeysHere({ navigator: { credentials: {} } }), false);
  assert.equal(passkeysHere(undefined), false);
});

test('SITE-SECURITY a passkey is added from the page, signs the account in, and is removed', async () => {
  const stood = await standService(ALL_ON);
  const key = await softAuthenticator({ rpId: RP });
  const { doc, storage, who, page, at } = await deskOf(stood, { credentials: credentialsOf(key) });
  assert.match(doc.getElementById('desk-passkeys').textContent, /No passkeys yet/);

  await fill(doc, 'form-passkey', { password: 'not it at all', label: 'Laptop' });
  assert.equal(doc.getElementById('said-passkey').textContent, accountRefusalText('bad-login'));
  await fill(doc, 'form-passkey', { password: PASSWORD, label: 'Laptop' });
  assert.equal(doc.getElementById('said-passkey').className, 'said good');
  const rows = doc.getElementById('desk-passkeys').children;
  assert.equal(rows.length, 1);
  assert.equal(rows[0].querySelector('.name').textContent, 'Laptop');
  assert.equal(rows[0].querySelector('.place').textContent, 'Not used yet');
  assert.equal(doc.getElementById('form-passkey').querySelector('[name="password"]').value, '');

  await doc.getElementById('sign-out').fire('click');
  assert.deepEqual(shown(doc), ['sign-in']);
  await doc.getElementById('sign-in-passkey').fire('click');
  assert.deepEqual(shown(doc), ['desk']);
  assert.equal(readSession(storage).id, who.id);
  assert.equal(readSession(storage).kind, 'linked');

  at.hash = '#security';
  await page.refresh();
  const button = doc.getElementById('desk-passkeys').querySelector('button');
  assert.match(doc.getElementById('desk-passkeys').querySelector('.place').textContent, /^Last used /);
  button.dispatch('click');
  assert.equal(button.textContent, 'Press again to remove');
  await button.fire('click');
  assert.match(doc.getElementById('desk-passkeys').textContent, /No passkeys yet/);

  await doc.getElementById('sign-out').fire('click');
  await doc.getElementById('sign-in-passkey').fire('click');
  assert.equal(doc.getElementById('said-sign-in').textContent, siteRefusalText('bad-passkey'));
  assert.deepEqual(shown(doc), ['sign-in']);
});

test('SITE-SECURITY a prompt the person closes is said, and nothing is kept', async () => {
  const stood = await standService(ALL_ON);
  const closing = { create: async () => Promise.reject(new Error('NotAllowedError')), get: async () => null };
  const { doc } = await deskOf(stood, { credentials: closing });
  await fill(doc, 'form-passkey', { password: PASSWORD, label: '' });
  assert.equal(doc.getElementById('said-passkey').textContent, siteRefusalText('passkey-cancelled'));
  assert.deepEqual(await makePasskey(closing, { challenge: 'YQ', rp: { id: RP, name: 'x' }, user: { id: 'YQ', name: 'n' }, algs: [-7], exclude: [], timeout: 1 }, null), { ok: false, error: 'passkey-cancelled' });
  assert.deepEqual(await usePasskey(closing, { challenge: 'YQ', rpId: RP, timeout: 1 }, null), { ok: false, error: 'passkey-cancelled' });
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM passkeys').get().n, 0);
});

test('SITE-SECURITY the browser is asked for a passkey that lives on the device, with no attestation', () => {
  const made = creationOptions({ challenge: 'AQID', rp: { id: RP, name: 'DFO Online' }, user: { id: 'cDE', name: 'Nystul' }, algs: [-7, -8], exclude: ['BAUG'], timeout: 300000 }).publicKey;
  assert.deepEqual([...made.challenge], [1, 2, 3]);
  assert.deepEqual(made.rp, { id: RP, name: 'DFO Online' });
  assert.equal(new TextDecoder().decode(made.user.id), 'p1');
  assert.deepEqual(made.pubKeyCredParams, [{ type: 'public-key', alg: -7 }, { type: 'public-key', alg: -8 }]);
  assert.deepEqual([...made.excludeCredentials[0].id], [4, 5, 6]);
  assert.deepEqual(made.authenticatorSelection, { residentKey: 'required', userVerification: 'required' });
  assert.equal(made.attestation, 'none');
  const asked = requestOptions({ challenge: 'AQID', rpId: RP, timeout: 9 }).publicKey;
  assert.deepEqual([asked.rpId, asked.userVerification, asked.timeout], [RP, 'required', 9]);
  assert.equal('allowCredentials' in asked, false, 'the passkey says whose it is');
});

test('SITE-SECURITY a device is approved by the code its link carries, after its owner reads what it is for', async () => {
  const stood = await standService(ALL_ON);
  const started = (await stood.call(DEVICE_START_PATH, { label: 'Desktop app' })).body;
  const { doc, who } = await deskOf(stood, { hash: `#device=${started.code}` });
  assert.equal(doc.getElementById('security').hidden, false);
  assert.equal(doc.getElementById('form-device').querySelector('[name]').value, started.code);
  assert.equal(doc.getElementById('device-found').hidden, true);

  await fill(doc, 'form-device', { code: 'ABCD-EFGH' });
  assert.equal(doc.getElementById('said-device').textContent, siteRefusalText('device-code'));
  assert.equal(doc.getElementById('device-found').hidden, true);
  await fill(doc, 'form-device', { code: started.code });
  assert.equal(doc.getElementById('device-found').hidden, false);
  assert.equal(doc.getElementById('device-for').textContent, 'This code is for: Desktop app');
  assert.deepEqual((await stood.call(DEVICE_POLL_PATH, { device: started.device })).body, { pending: true }, 'a look approves nothing');

  // approving opens a new way in, so the account's password is asked: a wrong one approves nothing and keeps the code waiting
  doc.getElementById('device-password').value = 'not it at all';
  await doc.getElementById('device-approve').fire('click');
  assert.equal(doc.getElementById('said-device').textContent, siteRefusalText('bad-login'));
  assert.equal(doc.getElementById('device-found').hidden, false);
  assert.equal(doc.getElementById('device-password').value, '', 'the password typed is not kept on the page');
  assert.deepEqual((await stood.call(DEVICE_POLL_PATH, { device: started.device })).body, { pending: true });
  doc.getElementById('device-password').value = PASSWORD;
  await doc.getElementById('device-approve').fire('click');
  assert.equal(doc.getElementById('said-device').textContent, 'The device is signed in.');
  assert.equal(doc.getElementById('device-found').hidden, true);
  assert.equal((await stood.call(DEVICE_POLL_PATH, { device: started.device })).body.id, who.id);
  assert.equal(deviceForText(null), 'This code is for a device with no name.');
});

test('SITE-SECURITY another device is signed out from its row, and this one has no such button', async () => {
  const stood = await standService();
  const { doc, page } = await deskOf(stood);
  const phone = (await stood.call('/v1/auth/login', { handle: 'Nystul', password: PASSWORD, label: 'Phone' })).body;
  await page.refresh();
  const rows = doc.getElementById('desk-devices').children;
  assert.equal(rows.length, 2);
  const mine = rows.find((row) => row.querySelector('.state'));
  const other = rows.find((row) => !row.querySelector('.state'));
  assert.equal(mine.querySelector('button'), null);
  assert.equal(other.querySelector('.name').textContent, 'Phone');
  await other.querySelector('button').fire('click');
  assert.equal(doc.getElementById('desk-devices').children.length, 1);
  assert.equal((await stood.call('/v1/auth/session', {}, phone.secret)).status, 401);
});

test('SITE-SECURITY the passkey rows are text, and a row asks twice before it removes', () => {
  const doc = siteDocument();
  const into = doc.createElement('ul');
  const removed = [];
  assert.equal(drawPasskeys(doc, into, [{ id: 'a', label: '<b>Key</b>', lastUsed: 1_800_000_000 }, { id: 'b', label: null, lastUsed: null }, null], 'en', (passkey) => removed.push(passkey.id)), 2);
  assert.equal(into.children[0].querySelector('.name').textContent, '<b>Key</b>');
  assert.equal(into.querySelectorAll('b').length, 0);
  assert.equal(into.children[1].querySelector('.name').textContent, 'Passkey');
  let acted = 0;
  const button = sureButton(doc, 'Remove', 'Sure?', () => { acted += 1; });
  button.dispatch('click');
  assert.deepEqual([button.textContent, acted], ['Sure?', 0]);
  button.dispatch('click');
  assert.equal(acted, 1);
});

test('SITE-SECURITY the site\'s own sign-up pays the proof a new account costs', async () => {
  const stood = await standService({ ADMIT_PROOF: 'on', ADMIT_PROOF_BITS: String(PROOF_BITS_MIN) });
  const storage = siteStorageFake();
  const made = await createAccount(ioOf(stood), storage, { handle: 'Proven', password: PASSWORD, again: PASSWORD, terms: true, privacy: true, label: 'Website' });
  assert.equal(made.ok, true);
  assert.equal(readSession(storage).name, 'Proven');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM auth_proofs').get().n, 1);
});

test('SITE-SECURITY every new refusal has a sentence of its own', () => {
  const server = siteRefusalText('server');
  for (const word of ['password-breached', 'proof-needed', 'proof-bad', 'proof-weak', 'proof-spent', 'bad-passkey', 'passkey-cancelled', 'passkeys-off', 'passkeys-full', 'passkey-taken', 'device-code', 'device-off'])
    assert.notEqual(siteRefusalText(word), server, word);
  assert.equal(accountRefusalText('password-breached'), siteRefusalText('password-breached'), 'the game says the same');
});
