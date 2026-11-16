// The website's account area over the real account service: the session it shares with the game, the forms' own
// checks, each flow, and the page wired on a small DOM.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { siteDocument, siteStorageFake } from '../siteDom.mjs';
import { sitePage, SITE_PAGES } from '../../src/site/siteMap.js';
import { transformSitePage, sitePolicy, SITE_CONTENT_POLICY } from '../../scripts/siteHtml.mjs';
import { SITE_SESSION_KEY, readSession, keepSiteSession, adoptName, forgetSiteSession } from '../../src/site/account/siteSession.js';
import { SESSION_KEY as GAME_SESSION_KEY, storedSession, keepSession as gameKeepSession, accountRefusalText, PASSWORD_MIN_LEN as GAME_PASSWORD_MIN, PASSWORD_MAX_LEN as GAME_PASSWORD_MAX, HANDLE_MAX_LEN as GAME_HANDLE_MAX } from '../../src/net/accountClient.js';
import { handleProblem, passwordProblem, deviceLabel, SITE_PASSWORD_MIN, SITE_PASSWORD_MAX, SITE_HANDLE_MAX } from '../../src/site/account/accountLaw.js';
import { PASSWORD_MIN, PASSWORD_MAX } from '../../server-account/src/password.js';
import { handleRefusal } from '../../server-account/src/accounts.js';
import { siteRefusalText, siteBannedText, REFUSAL_WORDS } from '../../src/site/account/refusalWords.js';
import { accountAsk, askAccount, askSaveDelete } from '../../src/site/account/accountApi.js';
import { signIn, createAccount, recoverAccount, signOut, loadAccount } from '../../src/site/account/accountFlows.js';
import { accountViewFor, showView, mountAccount, ACCOUNT_VIEWS } from '../../src/site/pages/accountPage.js';
import { drawProfile, drawCharacters, drawDevices, drawSaves, drawLinks, drawCodes, codesFileText, deskDay, deskSize, patreonLinkOk } from '../../src/site/account/accountDesk.js';
import { nameAccount } from '../../src/site/siteShell.js';

const ioOf = (stood) => ({ fetch: (url, init) => stood.fetch(url, init), base: 'https://accounts.invalid' });
const pageDoc = (id) => {
  const page = sitePage(id);
  return siteDocument(transformSitePage(readFileSync(new URL(`../../${page.dir}/index.html`, import.meta.url), 'utf8'), page).html);
};
const fill = (doc, formId, values) => {
  const form = doc.getElementById(formId);
  for (const input of form.querySelectorAll('[name]')) {
    const value = values[input.getAttribute('name')];
    if (input.type === 'checkbox') input.checked = !!value;
    else input.value = value ?? '';
  }
  return form.fire('submit');
};
const shown = (doc) => doc.querySelectorAll('[data-view]').filter((section) => !section.hidden).map((section) => section.getAttribute('data-view'));
const GOOD = { handle: 'Nystul', password: 'a good long one', again: 'a good long one', terms: true, privacy: true };

test('SITE-ACCOUNT the site keeps its session where the game keeps it, in the game\'s shape', () => {
  assert.equal(SITE_SESSION_KEY, GAME_SESSION_KEY);
  const storage = siteStorageFake();
  assert.equal(readSession(storage), null);
  assert.ok(keepSiteSession(storage, { id: 'p1', name: 'Nystul', kind: 'linked', sessionId: 's1', secret: 'x'.repeat(43) }));
  assert.deepEqual(storedSession(storage), { id: 'p1', name: 'Nystul', kind: 'linked', sessionId: 's1', secret: 'x'.repeat(43) }, 'the game reads what the site wrote');
  gameKeepSession(storage, { id: 'p1', name: 'Nystul', kind: 'linked', sessionId: 's1', secret: 'y'.repeat(43), glyphs: ['founder'], aura: null });
  assert.equal(readSession(storage).secret, 'y'.repeat(43), 'the site reads what the game wrote');
  keepSiteSession(storage, { id: 'p1', name: 'Nystul', kind: 'linked', sessionId: 's2', secret: 'z'.repeat(43) });
  assert.deepEqual(readSession(storage).glyphs, ['founder'], 'the same account keeps what the game adopted');
  keepSiteSession(storage, { id: 'p2', name: 'Other', kind: 'linked', sessionId: 's3', secret: 'w'.repeat(43) });
  assert.equal(readSession(storage).glyphs, undefined, 'another account starts fresh');
  assert.equal(keepSiteSession(storage, { id: 'p3', name: 'x', kind: 'guest', sessionId: 's', secret: '' }), false);
  assert.equal(adoptName(storage, { name: 'Renamed', kind: 'linked' }, 'w'.repeat(43)), true);
  assert.equal(readSession(storage).name, 'Renamed');
  assert.equal(adoptName(storage, { name: 'Thief' }, 'not the secret'), false, 'only into the session that asked');
  assert.equal(adoptName(storage, { name: 'Renamed', kind: 'linked' }, 'w'.repeat(43)), false, 'nothing to write');
  forgetSiteSession(storage);
  assert.equal(readSession(storage), null);
  assert.equal(readSession(siteStorageFake({ [SITE_SESSION_KEY]: '{bad' })), null);
  assert.equal(readSession({ getItem() { throw new Error('private window'); } }), null);
});

test('SITE-ACCOUNT the forms\' own checks are the service\'s bounds', () => {
  assert.deepEqual([SITE_PASSWORD_MIN, SITE_PASSWORD_MAX, SITE_HANDLE_MAX], [PASSWORD_MIN, PASSWORD_MAX, GAME_HANDLE_MAX]);
  assert.deepEqual([SITE_PASSWORD_MIN, SITE_PASSWORD_MAX], [GAME_PASSWORD_MIN, GAME_PASSWORD_MAX]);
  for (const name of ['Nystul', 'ab', 'a b c', '1abc', 'x'.repeat(25), 'me@example.com', 'Karolis', 'Zo-e_9']) {
    const said = handleProblem(name);
    const service = handleRefusal(name);
    assert.equal(said === null, service === null || service === 'refused', `${name}: ${said} against the service's ${service}`);
    if (said) assert.equal(said, `handle-${service}`, name);
  }
  assert.equal(passwordProblem('short'), 'password-short');
  assert.equal(passwordProblem('x'.repeat(201)), 'password-long');
  assert.equal(passwordProblem('long enough', 'long enoug'), 'mismatch');
  assert.equal(passwordProblem('long enough', 'long enough'), null);
  assert.equal(passwordProblem(null), 'password-short');
  assert.equal(deviceLabel({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/130.0 Safari/537.36' }), 'Website (Chrome, Windows)');
  assert.equal(deviceLabel({ userAgent: 'Mozilla/5.0 (X11; Linux x86_64; rv:130.0) Gecko/20100101 Firefox/130.0' }), 'Website (Firefox, Linux)');
  assert.equal(deviceLabel({ userAgent: 'Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 Version/17.0 Mobile/15E148 Safari/604.1' }), 'Website (Safari, iOS)');
  assert.equal(deviceLabel(null), 'Website');
});

test('SITE-ACCOUNT a refusal is said in the game\'s own sentences, and an unknown word as a problem at the service', () => {
  for (const word of ['handle-shape', 'handle-taken', 'handle-email', 'password-short', 'password-long', 'bad-login', 'bad-code', 'codes-moved', 'rate', 'auth', 'queue', 'server', 'offline', 'already-registered', 'terms-unaccepted', 'no-storage'])
    assert.equal(siteRefusalText(word), accountRefusalText(word), word);
  assert.equal(siteRefusalText('a word nobody knows'), accountRefusalText('server'));
  assert.equal(siteRefusalText({ error: 'mismatch' }), 'The two passwords are not the same.');
  assert.equal(siteBannedText({}), 'This account is banned.');
  assert.match(siteBannedText({ until: 1_800_000_000, reason: 'botting' }, 'en'), /^This account is banned until .*2027.*\. Reason: botting$/);
  assert.equal(siteRefusalText({ error: 'banned', until: 0, reason: null }), 'This account is banned.');
  assert.ok(REFUSAL_WORDS.includes('maintenance'));
});

test('SITE-ACCOUNT an ask carries the credential in its header alone, and every answer has one shape', async () => {
  const asked = [];
  const fetch = async (url, init) => {
    asked.push({ url, init });
    return { ok: true, status: 200, json: async () => ({ fine: true }) };
  };
  assert.deepEqual(await accountAsk({ fetch, base: 'https://a.invalid', secret: 'the-secret' }, '/v1/account'), { ok: true, data: { fine: true } });
  assert.equal(asked[0].url, 'https://a.invalid/v1/account');
  assert.equal(asked[0].init.method, 'GET');
  assert.equal(asked[0].init.headers.authorization, 'Bearer the-secret');
  assert.equal(asked[0].init.body, undefined);
  await accountAsk({ fetch, base: 'https://a.invalid', secret: 'the-secret' }, '/v1/account/password', { oldPassword: 'a', password: 'b' });
  assert.equal(asked[1].init.method, 'POST');
  assert.ok(!asked[1].url.includes('the-secret') && !asked[1].init.body.includes('the-secret'), 'never in the address or the body');
  await askSaveDelete({ fetch, base: 'https://a.invalid', secret: 'the-secret' }, 'char-1', 'my save/../x');
  assert.equal(asked[2].url, 'https://a.invalid/v1/saves/char-1/my%20save%2F..%2Fx');
  assert.equal(asked[2].init.method, 'DELETE');
  assert.deepEqual(await accountAsk({ fetch: async () => { throw new Error('down'); } }, '/v1/account'), { ok: false, error: 'offline' });
  assert.deepEqual(await accountAsk({ fetch: async () => ({ ok: false, status: 502, json: async () => { throw new Error('html'); } }) }, '/x'), { ok: false, error: 'server', status: 502 });
  assert.deepEqual(await accountAsk({ fetch: async () => ({ ok: false, status: 403, json: async () => ({ error: 'banned', until: 1_800_000_000, reason: 'x'.repeat(500) }) }) }, '/x'),
    { ok: false, error: 'banned', status: 403, until: 1_800_000_000, reason: 'x'.repeat(200) });
  assert.deepEqual(await accountAsk({ fetch: async () => ({ ok: false, status: 503, json: async () => ({ error: 'queue', position: 4, wait: 3000 }) }) }, '/x'), { ok: false, error: 'queue', status: 503, wait: 3000 });
});

test('SITE-ACCOUNT making an account: checked first, then a guest named, its recovery codes shown once', async () => {
  const stood = await standService();
  const io = ioOf(stood);
  const storage = siteStorageFake();
  assert.deepEqual(await createAccount(io, storage, { ...GOOD, terms: false }), { ok: false, error: 'terms-unaccepted' });
  assert.deepEqual(await createAccount(io, storage, { ...GOOD, handle: 'a b' }), { ok: false, error: 'handle-shape' });
  assert.deepEqual(await createAccount(io, storage, { ...GOOD, again: 'another one' }), { ok: false, error: 'mismatch' });
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n, 0, 'nothing asked of the service yet');
  const made = await createAccount(io, storage, { ...GOOD, label: 'Website (Chrome, Windows)' });
  assert.equal(made.ok, true);
  assert.equal(made.codes.length, 8);
  assert.equal(made.name, 'Nystul');
  const session = readSession(storage);
  assert.deepEqual([session.name, session.kind], ['Nystul', 'linked']);
  assert.equal(stood.env.DB._raw.prepare('SELECT handle FROM players').get().handle, 'Nystul');
  assert.equal(stood.env.DB._raw.prepare('SELECT device_label FROM sessions').get().device_label, 'Website (Chrome, Windows)');
  assert.deepEqual(await createAccount(io, storage, { ...GOOD, handle: 'Second' }), { ok: false, error: 'already-registered' }, 'a registered device makes no second account');
  const other = siteStorageFake();
  assert.deepEqual(await createAccount(io, other, GOOD), { ok: false, error: 'handle-taken' });
  assert.equal(readSession(other).kind, 'guest', 'the guest made for it is kept for the next try');
  const again = await createAccount(io, other, { ...GOOD, handle: 'Karolis' });
  assert.equal(again.ok, true);
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n, 2, 'the same guest was named, not a third made');
});

test('SITE-ACCOUNT a guest the game made on this device is the account that is named', async () => {
  const stood = await standService();
  const io = ioOf(stood);
  const guest = await stood.guest();
  const storage = siteStorageFake();
  gameKeepSession(storage, { id: guest.id, name: guest.name, kind: 'guest', sessionId: guest.sessionId, secret: guest.secret });
  const made = await createAccount(io, storage, GOOD);
  assert.equal(made.ok, true);
  assert.equal(readSession(storage).id, guest.id);
  assert.equal(readSession(storage).sessionId, guest.sessionId, 'the same session');
  // with a new secret: one copied off the device while the row was a guest's opens nothing on the named account
  assert.notEqual(readSession(storage).secret, guest.secret);
  assert.equal((await stood.call('/v1/auth/session', {}, guest.secret)).status, 401, 'the guest\'s old secret is dead');
  assert.equal((await stood.call('/v1/auth/session', {}, readSession(storage).secret)).status, 200, 'the kept secret is the account\'s');
  assert.equal(made.unkept, false);
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n, 1);
  assert.equal(storedSession(storage).name, 'Nystul', 'the game reads its new name');
});

test('SITE-ACCOUNT signing in, the account read, signing out, and getting back in with a code', async () => {
  const stood = await standService();
  const io = ioOf(stood);
  const first = siteStorageFake();
  const made = await createAccount(io, first, GOOD);
  const storage = siteStorageFake();
  assert.deepEqual(await signIn(io, storage, { handle: 'Nystul', password: 'the wrong one' }), { ok: false, error: 'bad-login' });
  assert.equal(readSession(storage), null);
  assert.deepEqual(await signIn(io, storage, { handle: ' nystul ', password: GOOD.password }), { ok: true, name: 'Nystul' });
  const loaded = await loadAccount(io, storage);
  assert.equal(loaded.ok, true);
  assert.equal(loaded.data.account.handle, 'Nystul');
  assert.equal(loaded.data.devices.length, 2);
  assert.equal(loaded.data.account.recoveryLeft, 8);
  assert.deepEqual(await signOut(io, storage), { ok: true });
  assert.equal(readSession(storage), null);
  assert.deepEqual(await loadAccount(io, storage), { ok: false, error: 'auth' });
  assert.deepEqual(await recoverAccount(io, storage, { handle: 'Nystul', code: made.codes[0], password: 'short', again: 'short' }), { ok: false, error: 'password-short' });
  assert.deepEqual(await recoverAccount(io, storage, { handle: 'Nystul', code: 'AAAAA-BBBBB-CCCCC-DDDDD', password: 'a new long one', again: 'a new long one' }), { ok: false, error: 'bad-code' });
  const back = await recoverAccount(io, storage, { handle: 'Nystul', code: made.codes[0], password: 'a new long one', again: 'a new long one' });
  assert.equal(back.ok, true);
  assert.equal(readSession(storage).kind, 'linked');
  assert.equal((await loadAccount(io, storage)).data.account.recoveryLeft, 7, 'the code was spent');
  assert.deepEqual(await loadAccount(io, first), { ok: false, error: 'auth' }, 'the device that was signed in before the recovery is signed out');
  assert.equal(readSession(first), null, 'and it forgets a session the service no longer knows');
  assert.deepEqual(await signIn(io, storage, { handle: 'Nystul', password: 'a new long one' }), { ok: true, name: 'Nystul' });
  await signOut(io, storage, true);
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM sessions').get().n, 0, 'everywhere');
});

test('SITE-ACCOUNT a banned account is told its ban at the door, and no session is kept', async () => {
  const stood = await standService();
  const io = ioOf(stood);
  await createAccount(io, siteStorageFake(), GOOD);
  stood.env.DB._raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE handle = ?').run(Math.floor(Date.now() / 1000) + 86400, 'botting', 'Nystul');
  const storage = siteStorageFake();
  const answer = await signIn(io, storage, { handle: 'Nystul', password: GOOD.password });
  assert.equal(answer.ok, false);
  assert.equal(answer.error, 'banned');
  assert.equal(answer.reason, 'botting');
  assert.match(siteRefusalText(answer, 'en'), /^This account is banned until .+\. Reason: botting$/);
  assert.equal(readSession(storage), null);
});

test('SITE-ACCOUNT the view: a signed-out device at a door, a signed-in one at its desk', () => {
  assert.deepEqual(ACCOUNT_VIEWS, ['sign-in', 'create', 'recover', 'codes', 'banned', 'desk']);
  assert.equal(accountViewFor('', null), 'sign-in');
  assert.equal(accountViewFor('#create', null), 'create');
  assert.equal(accountViewFor('#recover', null), 'recover');
  assert.equal(accountViewFor('#codes', null), 'sign-in', 'the codes are never shown by an address');
  assert.equal(accountViewFor('#desk', null), 'sign-in');
  assert.equal(accountViewFor('#create', { kind: 'linked' }), 'desk');
  assert.equal(accountViewFor('#create', { kind: 'guest' }), 'create', 'a guest may name itself');
  assert.equal(accountViewFor('', { kind: 'guest' }), 'desk');
  const doc = pageDoc('account');
  assert.deepEqual(doc.querySelectorAll('[data-view]').map((section) => section.getAttribute('data-view')), ACCOUNT_VIEWS);
  assert.deepEqual(shown(doc), [], 'every view starts hidden: a page with no script shows its notice alone');
  showView(doc, 'recover');
  assert.deepEqual(shown(doc), ['recover']);
});

test('SITE-ACCOUNT the page: create, write the codes down, the desk, a new password, signing out', async () => {
  const stood = await standService();
  const storage = siteStorageFake();
  const doc = pageDoc('account');
  let hash = '#create';
  const copied = [];
  const files = [];
  const page = mountAccount(doc, {
    via: ioOf(stood), storage, locale: 'en', label: 'Website (Test)', hash: () => hash, go: (next) => { hash = next ? `#${next}` : ''; },
    copy: (text) => copied.push(text), saveFile: (name, text) => files.push([name, text]),
  });
  await page.refresh();
  assert.deepEqual(shown(doc), ['create']);
  assert.equal(doc.getElementById('create-guest').hidden, true);
  await fill(doc, 'form-create', { ...GOOD, privacy: false });
  assert.equal(doc.getElementById('said-create').textContent, accountRefusalText('terms-unaccepted'));
  assert.equal(doc.getElementById('said-create').className, 'said bad');
  await fill(doc, 'form-create', GOOD);
  assert.deepEqual(shown(doc), ['codes']);
  const codes = doc.getElementById('codes').children.map((item) => item.textContent);
  assert.equal(codes.length, 8);
  assert.ok(codes.every((code) => /^[0-9A-Z]{5}(-[0-9A-Z]{5}){3}$/.test(code)), codes[0]);
  assert.equal(doc.getElementById('form-create').querySelector('[name="password"]').value, '', 'a password does not stay in its field');
  doc.getElementById('codes-copy').dispatch('click');
  await new Promise((done) => setTimeout(done, 0));
  assert.deepEqual(copied, [codes.join('\n')]);
  assert.equal(doc.getElementById('said-shown').textContent, 'The codes are copied.', 'a copy says that it was made');
  assert.equal(page.codesShown(), true, 'the page knows the codes are showing, so leaving it asks first');
  doc.getElementById('codes-file').dispatch('click');
  assert.equal(files[0][0], 'dfo-online-recovery-codes.txt');
  assert.ok(files[0][1].includes('Nystul') && files[0][1].includes(codes[7]));
  // the codes are shown this once: the game saving in another tab, or a moved address, does not take them away
  await page.refresh();
  assert.deepEqual(shown(doc), ['codes'], 'nothing but their own Done leaves the codes');
  assert.equal(doc.getElementById('codes').children.length, 8);
  doc.getElementById('codes-done').dispatch('click');
  await page.refresh();
  assert.deepEqual(shown(doc), ['desk']);
  assert.equal(doc.getElementById('codes').children.length, 0, 'the codes are gone from the page');
  const facts = Object.fromEntries(doc.getElementById('desk-profile').children.map((row) => [row.children[0].textContent, row.children[1].textContent]));
  assert.equal(facts.Name, 'Nystul');
  assert.equal(facts.Account, 'Registered');
  assert.equal(facts['Recovery codes'], '8 left');
  assert.equal(facts['Time played'], '0 hours');
  const devices = doc.getElementById('desk-devices').children;
  assert.equal(devices.length, 1);
  assert.equal(devices[0].querySelector('.name').textContent, 'Website (Test)');
  assert.equal(devices[0].querySelector('.state').textContent, 'This device');
  assert.match(doc.getElementById('desk-chars').textContent, /No online characters yet/);
  assert.match(doc.getElementById('desk-saves').textContent, /no saves in the cloud/);
  const forWhom = doc.querySelectorAll('[data-for]').filter((section) => !section.hidden).map((section) => section.getAttribute('data-for'));
  assert.ok(forWhom.length >= 5 && forWhom.every((who) => who === 'linked'), 'only what is a registered account\'s shows');

  await fill(doc, 'form-password', { oldPassword: 'not it', password: 'another long one', again: 'another long one' });
  assert.equal(doc.getElementById('said-password').textContent, accountRefusalText('bad-login'));
  await fill(doc, 'form-password', { oldPassword: GOOD.password, password: 'another long one', again: 'another long two' });
  assert.equal(doc.getElementById('said-password').textContent, 'The two passwords are not the same.');
  await fill(doc, 'form-password', { oldPassword: GOOD.password, password: 'another long one', again: 'another long one' });
  assert.equal(doc.getElementById('said-password').className, 'said good');

  await fill(doc, 'form-codes', { password: 'another long one', code: codes[0] });
  assert.deepEqual(shown(doc), ['codes']);
  const fresh = doc.getElementById('codes').children.map((item) => item.textContent);
  assert.equal(fresh.length, 8);
  assert.ok(!fresh.includes(codes[1]), 'a new set');
  doc.getElementById('codes-done').dispatch('click');
  await page.refresh();

  await doc.getElementById('sign-out').fire('click');
  assert.deepEqual(shown(doc), ['sign-in']);
  assert.equal(readSession(storage), null);
  await fill(doc, 'form-sign-in', { handle: 'Nystul', password: GOOD.password });
  assert.equal(doc.getElementById('said-sign-in').textContent, accountRefusalText('bad-login'), 'the old password is dead');
  await fill(doc, 'form-sign-in', { handle: 'Nystul', password: 'another long one' });
  assert.deepEqual(shown(doc), ['desk']);
});

test('SITE-ACCOUNT the page for a guest: its desk offers to register, and creating keeps the guest', async () => {
  const stood = await standService();
  const guest = await stood.guest();
  const storage = siteStorageFake();
  gameKeepSession(storage, { id: guest.id, name: guest.name, kind: 'guest', sessionId: guest.sessionId, secret: guest.secret });
  const doc = pageDoc('account');
  let hash = '';
  const page = mountAccount(doc, { via: ioOf(stood), storage, hash: () => hash, go: (next) => { hash = next ? `#${next}` : ''; } });
  await page.refresh();
  assert.deepEqual(shown(doc), ['desk']);
  const forWhom = doc.querySelectorAll('[data-for]').filter((section) => !section.hidden).map((section) => section.getAttribute('data-for'));
  assert.ok(forWhom.length > 0 && forWhom.every((who) => who === 'guest'), 'only what is a guest\'s shows');
  assert.equal(doc.getElementById('form-passkey').hidden, true, 'a guest is offered no passkey form: it has no password to prove itself with');
  assert.equal(doc.getElementById('form-device').hidden, true, 'nor a device to approve');
  hash = '#create';
  await page.refresh();
  assert.deepEqual(shown(doc), ['create']);
  assert.equal(doc.getElementById('create-guest').hidden, false, 'it says the guest is kept');
  assert.ok(nameAccount(doc, storage));
  assert.equal(doc.querySelector('.bar-account').textContent, guest.name);
});

test('SITE-ACCOUNT the desk draws what the service says, as text', async () => {
  const doc = siteDocument();
  const into = doc.createElement('div');
  assert.equal(drawCharacters(doc, into, [{ name: '<i>Zoe</i>', summary: { level: 12, race: 'Breton', className: 'Mage', region: 'Wayrest' }, playing: true }, null, { summary: {} }]), 1);
  assert.equal(into.querySelector('h3').textContent, '<i>Zoe</i>');
  assert.equal(into.querySelectorAll('i').length, 0);
  assert.equal(into.querySelector('p').textContent, 'Level 12, Breton, Mage, Wayrest');
  assert.equal(into.querySelector('.state').textContent, 'Playing now');
  assert.equal(drawDevices(doc, into, [{ sessionId: 'a', label: null, lastSeen: 1_800_000_000 }, { sessionId: 'b', label: 'Game' }], 'b', 'en'), 2);
  assert.equal(into.children[0].querySelector('.name').textContent, 'Unnamed device');
  assert.equal(into.children[1].querySelector('.state').textContent, 'This device');
  const asked = [];
  assert.equal(drawSaves(doc, into, [{ characterId: 'c1', saveName: 'Before the gate', characterName: 'Zoe', bytes: 300_000, shotBytes: 50_000, updatedAt: 1_800_000_000 }], 'en', (save) => asked.push(save.saveName)), 1);
  assert.equal(into.querySelector('.name').textContent, 'Zoe: Before the gate');
  assert.match(into.querySelector('.place').textContent, /342 KB$/);
  const button = into.querySelector('button');
  button.dispatch('click');
  assert.deepEqual(asked, [], 'the first press only asks again');
  assert.equal(button.textContent, 'Press again to delete');
  button.dispatch('click');
  assert.deepEqual(asked, ['Before the gate']);
  let unlinked = 0;
  drawLinks(doc, into, { on: true, linked: true }, () => { unlinked += 1; });
  into.querySelector('button').dispatch('click');
  assert.equal(unlinked, 1);
  drawLinks(doc, into, { on: true, linked: false, link: 'https://www.patreon.com/oauth2/authorize?response_type=code&state=abc' }, () => {});
  assert.equal(into.querySelector('a').getAttribute('href'), 'https://www.patreon.com/oauth2/authorize?response_type=code&state=abc');
  drawLinks(doc, into, { on: true, linked: false, link: 'https://evil.invalid/oauth2/authorize?x' }, () => {});
  assert.equal(into.querySelectorAll('a').length, 0, 'only Patreon\'s own address is followed');
  assert.equal(patreonLinkOk('javascript:alert(1)'), false);
  drawLinks(doc, into, { on: false }, () => {});
  assert.match(into.textContent, /Not available now/);
  assert.equal(drawCodes(doc, into, ['AAAAA-BBBBB', '', null, 'CCCCC-DDDDD']), 2);
  assert.equal(codesFileText(['A', 'B'], 'Nystul'), 'DFO Online recovery codes for Nystul. Each code works once.\n\nA\nB\n');
  assert.equal(deskSize(5 * 1024 * 1024), '5.0 MB');
  assert.equal(deskSize(10), '1 KB');
  assert.match(deskDay(1_800_000_000, 'en'), /2027/);
  drawProfile(doc, into, { account: { name: 'G', kind: 'guest', playedS: 7300, recoveryLeft: null }, aurum: { balance: 120 } }, 'en');
  assert.deepEqual(into.children.map((row) => [row.children[0].textContent, row.children[1].textContent]), [['Name', 'G'], ['Account', 'Guest'], ['Time played', '2 hours'], ['Aurum', '120']]);
});

test('SITE-ACCOUNT every page carries the content policy: its own scripts only, and nothing framed into a form elsewhere', () => {
  assert.match(SITE_CONTENT_POLICY, /script-src 'self'(;|$)/);
  assert.doesNotMatch(SITE_CONTENT_POLICY.split(';').find((part) => part.trim().startsWith('script-src')), /unsafe|https:|\*/);
  assert.match(SITE_CONTENT_POLICY, /object-src 'none'/);
  assert.match(SITE_CONTENT_POLICY, /base-uri 'none'/);
  for (const page of SITE_PAGES) {
    const source = readFileSync(new URL(`../../${page.dir}/index.html`, import.meta.url), 'utf8');
    const { tags } = transformSitePage(source, page);
    const policy = tags.find((tag) => tag.attrs['http-equiv'] === 'Content-Security-Policy');
    // a page widens the site's policy only where its map says so: the Discord bot's page shows pictures from anywhere
    assert.equal(policy?.attrs.content, sitePolicy(page), page.dir);
    assert.equal(policy.attrs.content === SITE_CONTENT_POLICY, page.pictures !== 'https', page.dir);
    assert.equal(policy.injectTo, 'head-prepend');
    assert.doesNotMatch(source, /\son[a-z]+="|style="/, `${page.dir}: no inline handler or style of its own`);
    assert.deepEqual(source.match(/<script\b[^>]*>[^<]*<\/script>/g), [`<script type="module" src="../src/site/pages/${page.entry}"></script>`], `${page.dir}: one script, its entry, and none inline`);
  }
});

test('SITE-ACCOUNT the account read the page asks is the service\'s, for the session it holds', async () => {
  const stood = await standService();
  const who = await stood.registered('Karolis');
  const answer = await askAccount({ ...ioOf(stood), secret: who.secret });
  assert.equal(answer.ok, true);
  assert.deepEqual(Object.keys(answer.data).sort(), ['account', 'aurum', 'devices', 'discord', 'pass', 'patreon', 'shop', 'wardrobe']);
});

test('SITE-ACCOUNT a browser that keeps nothing is told, and no guest is made for it', async () => {
  const stood = await standService();
  const closed = { getItem: () => null, setItem() { throw new Error('quota'); }, removeItem() {} };
  const before = stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n;
  const made = await createAccount(ioOf(stood), closed, { ...GOOD, label: 'Website' });
  assert.deepEqual(made, { ok: false, error: 'not-kept' });
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM players').get().n, before, 'no guest was left behind');
  await stood.registered('Nystul');
  assert.deepEqual(await signIn(ioOf(stood), closed, { handle: 'Nystul', password: GOOD.password }), { ok: false, error: 'not-kept' });
  assert.match(siteRefusalText('not-kept'), /would not keep you signed in/);
});

test('SITE-ACCOUNT signing out everywhere that never reached the service signs nobody out, and says so', async () => {
  const stood = await standService();
  const who = await stood.registered('Nystul');
  const storage = siteStorageFake();
  const session = stood.env.DB._raw.prepare('SELECT id FROM sessions WHERE player_id = ?').get(who.id);
  keepSiteSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: session.id, secret: who.secret });
  const dead = { fetch: () => Promise.reject(new Error('no network')), base: 'https://accounts.invalid' };
  assert.deepEqual(await signOut(dead, storage, true), { ok: false, error: 'offline' });
  assert.ok(readSession(storage), 'the session stays: the page can try again');
  assert.deepEqual(await signOut(dead, storage, false), { ok: true, unsaid: 'offline' });
  assert.equal(readSession(storage), null, 'this device is signed out all the same');

  keepSiteSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: session.id, secret: who.secret });
  const doc = pageDoc('account');
  let hash = '';
  let via = ioOf(stood);
  const page = mountAccount(doc, { via: { fetch: (url, init) => via.fetch(url, init), base: via.base }, storage, hash: () => hash, go: (next) => { hash = next ? `#${next}` : ''; } });
  await page.refresh();
  assert.deepEqual(shown(doc), ['desk']);
  via = dead;
  await doc.getElementById('sign-out-all').fire('click');
  assert.deepEqual(shown(doc), ['desk'], 'the desk stays');
  assert.equal(doc.getElementById('said-desk').textContent, siteRefusalText('offline'));
  await doc.getElementById('sign-out').fire('click');
  assert.deepEqual(shown(doc), ['sign-in']);
  assert.match(doc.getElementById('said-sign-in').textContent, /^You are signed out on this device\. The service could not be reached/);
});

test('SITE-ACCOUNT one account\'s desk is never left for the next, and a read that failed is not drawn as a fact', async () => {
  const stood = await standService();
  const alice = await stood.registered('Alice');
  const bob = await stood.registered('Bobbin');
  const storage = siteStorageFake();
  const sessionOf = (who) => stood.env.DB._raw.prepare('SELECT id FROM sessions WHERE player_id = ?').get(who.id).id;
  keepSiteSession(storage, { id: alice.id, name: 'Alice', kind: 'linked', sessionId: sessionOf(alice), secret: alice.secret });
  const doc = pageDoc('account');
  let hash = '';
  let failing = null;
  const via = { base: 'https://accounts.invalid', fetch: (url, init) => (failing && failing.test(String(url)) ? Promise.resolve(new Response('{"error":"rate"}', { status: 429 })) : stood.fetch(url, init)) };
  const page = mountAccount(doc, { via, storage, hash: () => hash, go: (next) => { hash = next ? `#${next}` : ''; } });
  await page.refresh();
  assert.match(doc.getElementById('desk-profile').textContent, /Alice/);
  // Bob signs in on the same browser while his own account read fails: Alice's rows are gone, not shown as his
  keepSiteSession(storage, { id: bob.id, name: 'Bobbin', kind: 'linked', sessionId: sessionOf(bob), secret: bob.secret });
  failing = /\/v1\/account$/;
  await page.refresh();
  assert.equal(doc.getElementById('desk-profile').textContent, '', 'the desk was emptied for the new session');
  assert.equal(doc.getElementById('said-desk').textContent, siteRefusalText('rate'));
  failing = /\/v1\/saves|\/v1\/realm/;
  await page.refresh();
  assert.match(doc.getElementById('desk-profile').textContent, /Bobbin/);
  assert.equal(doc.getElementById('desk-saves').textContent, '', 'a failed read draws nothing, not "there are no saves"');
  assert.equal(doc.getElementById('said-desk').textContent, siteRefusalText('rate'), 'and it is said');
  // the address turning to another tab redraws nothing: what was typed in a form stays
  failing = null;
  await page.refresh();
  const typed = doc.getElementById('form-password').querySelector('[name="oldPassword"]');
  typed.value = 'half typed';
  const asked = [];
  const real = via.fetch;
  via.fetch = (url, init) => {
    asked.push(String(url));
    return real(url, init);
  };
  hash = '#security';
  await page.turnTo();
  assert.equal(doc.getElementById('security').hidden, false);
  assert.equal(typed.value, 'half typed');
  assert.deepEqual(asked, [], 'a tab is turned to without asking the service again');
});

test('SITE-ACCOUNT a code the address carried is kept through the sign-in, and a ban with no end is said as one', async () => {
  const stood = await standService();
  await stood.registered('Nystul');
  const storage = siteStorageFake();
  const doc = pageDoc('account');
  let hash = '#device=ABCD-EFGH';
  const page = mountAccount(doc, { via: ioOf(stood), storage, hash: () => hash, go: (next) => { hash = next ? `#${next}` : ''; } });
  await page.refresh();
  assert.deepEqual(shown(doc), ['sign-in']);
  await fill(doc, 'form-sign-in', { handle: 'Nystul', password: GOOD.password });
  assert.deepEqual(shown(doc), ['desk']);
  assert.equal(hash, '#device=ABCD-EFGH', 'the code is still in the address');
  assert.equal(doc.getElementById('security').hidden, false, 'and the desk opens where the code is entered');
  assert.equal(siteBannedText({ until: 253402300799 }), 'This account is banned.');
  assert.match(siteBannedText({ until: 1_900_000_000 }), /^This account is banned until /);
  assert.equal(deskDay(Number.NaN, 'en'), '');
});
