// The Account page's privacy tab over the real account service: the standing, an appeal from the desk and from the
// sign-in door of a banned account, a copy of the data, and asking for the account to be deleted and keeping it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { siteDocument, siteStorageFake } from '../siteDom.mjs';
import { sitePage } from '../../src/site/siteMap.js';
import { transformSitePage } from '../../scripts/siteHtml.mjs';
import { readSession, keepSiteSession } from '../../src/site/account/siteSession.js';
import { mountAccount, tabFor } from '../../src/site/pages/accountPage.js';
import { sanctionText, drawStanding, drawAppeal, deletionText, exportFileName, FOREVER } from '../../src/site/account/deskPrivacy.js';
import { siteRefusalText } from '../../src/site/account/refusalWords.js';
import { accountPageWords } from '../../src/site/words/accountPageWords.js';
import { BAN_FOREVER } from '../../src/net/safety/safetyLaw.js';
import { ERASE_GRACE_DAYS } from '../../server-account/src/accountErase.js';
import { APPEAL_MAX } from '../../server-account/src/appeals.js';

const ON = { APPEALS: 'on', ACCOUNT_DELETE: 'on', ACCOUNT_EXPORT: 'on' };
const PASSWORD = 'a good long one';
const WORDS = 'I did not say what the report says. Please read the lines again.';
const nowS = () => Math.floor(Date.now() / 1000);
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
const ban = (raw, id, reason = 'spam') => {
  raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE id = ?').run(nowS() + 86400, reason, id);
  raw.prepare("INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, at) VALUES (?, 'ban', ?, ?, 'staff', 'A moderator', ?)").run(id, nowS() + 86400, reason, nowS());
};

/** A page for a new registered account: signed in at its privacy tab, or signed out at the door. */
async function pageOf(stood, { signedIn = true } = {}) {
  const who = await stood.registered('Nystul');
  const storage = siteStorageFake();
  if (signedIn) {
    const session = stood.env.DB._raw.prepare('SELECT id FROM sessions WHERE player_id = ?').get(who.id);
    keepSiteSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: session.id, secret: who.secret });
  }
  const doc = pageDoc();
  const at = { hash: signedIn ? '#privacy' : '' };
  const files = [];
  const page = mountAccount(doc, { via: ioOf(stood), storage, hash: () => at.hash, go: (next) => { at.hash = next ? `#${next}` : ''; }, saveFile: (name, text) => files.push([name, text]) });
  await page.learn();
  await page.refresh();
  return { who, storage, doc, page, at, files };
}

test('SITE-PRIVACY the tab: an account in good standing, with nothing to appeal', async () => {
  const { doc } = await pageOf(await standService(ON));
  assert.equal(tabFor('#privacy'), 'privacy');
  assert.equal(doc.getElementById('privacy').hidden, false);
  assert.equal(doc.getElementById('desk-standing').textContent, 'Your account is in good standing.');
  assert.equal(doc.getElementById('form-appeal').hidden, true);
  assert.equal(doc.getElementById('desk-appeal').children.length, 0);
  assert.equal(doc.getElementById('leaving').hidden, true);
});

test('SITE-PRIVACY a copy of the data is saved as one file, with no secret in it', async () => {
  const { doc, files, who } = await pageOf(await standService(ON));
  await doc.getElementById('data-get').fire('click');
  assert.equal(doc.getElementById('said-data').textContent, 'The file is saved.');
  assert.equal(files.length, 1);
  assert.match(files[0][0], /^dfo-online-account-\d{4}-\d{2}-\d{2}\.json$/);
  const data = JSON.parse(files[0][1]);
  assert.equal(data.account.username, 'Nystul');
  assert.equal(files[0][1].includes(who.secret), false);
  assert.equal(exportFileName(1_800_000_000), 'dfo-online-account-2027-01-15.json');
});

test('SITE-PRIVACY deletion: asked with the password, said over the desk, and taken back', async () => {
  const stood = await standService(ON);
  const { doc, at, page } = await pageOf(stood);
  assert.equal(doc.querySelectorAll('[data-feature="deletion"]')[0].hidden, false);
  await fill(doc, 'form-delete', { password: 'not it at all' });
  assert.equal(doc.getElementById('said-delete').textContent, siteRefusalText('bad-login'));
  assert.equal(doc.getElementById('leaving').hidden, true);
  await fill(doc, 'form-delete', { password: PASSWORD });
  assert.equal(doc.getElementById('leaving').hidden, false);
  assert.match(doc.getElementById('leaving-when').textContent, /^This account will be deleted on .+\.$/);
  at.hash = '';
  await page.refresh();
  assert.equal(doc.getElementById('leaving').hidden, false, 'the notice is over every tab');
  await doc.getElementById('leaving-keep').fire('click');
  assert.equal(doc.getElementById('leaving').hidden, true);
  assert.equal(doc.getElementById('said-desk').textContent, 'Your account is kept.');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM account_deletions').get().n, 0);
  assert.ok(accountPageWords().deleteText.includes(`${ERASE_GRACE_DAYS} days`), 'the page says the service\'s own count of days');
  assert.ok(siteRefusalText('appeal-long').includes(APPEAL_MAX.toLocaleString('en')));
});

test('SITE-PRIVACY deletion is not offered where the service has it off', async () => {
  const { doc } = await pageOf(await standService());
  assert.equal(doc.querySelectorAll('[data-feature="deletion"]')[0].hidden, true);
});

test('SITE-PRIVACY a banned account still signed in reads its standing and appeals from its desk', async () => {
  const stood = await standService(ON);
  const { who } = await pageOf(stood);
  ban(stood.env.DB._raw, who.id, 'spam in the market');
  const again = pageDoc();
  const storage = siteStorageFake();
  keepSiteSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: 'x', secret: who.secret });
  const page = mountAccount(again, { via: ioOf(stood), storage, hash: () => '' });
  await page.learn();
  await page.refresh();
  assert.match(again.getElementById('said-desk').textContent, /^This account is banned until /);
  assert.equal(again.getElementById('privacy').hidden, false, 'the desk opens on its privacy tab');
  assert.match(again.getElementById('desk-standing').textContent, /^Banned until .+\.Reason: spam in the market/);
  assert.equal(again.getElementById('form-appeal').hidden, false);
  await fill(again, 'form-appeal', { text: 'short' });
  assert.equal(again.getElementById('said-appeal').textContent, siteRefusalText('appeal-short'));
  await fill(again, 'form-appeal', { text: WORDS });
  assert.equal(again.getElementById('said-desk').textContent, 'Your appeal is sent. The answer appears on this page.', 'said outside the form, which the answer hides');
  assert.equal(again.getElementById('form-appeal').hidden, true);
  assert.equal(again.getElementById('desk-appeal').querySelector('h3').textContent, 'Waiting for an answer');
  assert.equal(again.getElementById('desk-appeal').querySelector('.quote').textContent, WORDS);
});

test('SITE-PRIVACY a banned account at the sign-in door reads its ban and appeals there, with no session', async () => {
  const stood = await standService(ON);
  const { doc, who, storage, at, page } = await pageOf(stood, { signedIn: false });
  ban(stood.env.DB._raw, who.id, 'spam in the market');
  await fill(doc, 'form-sign-in', { handle: 'Nystul', password: PASSWORD });
  assert.deepEqual(shown(doc), ['banned']);
  assert.equal(readSession(storage), null);
  assert.match(doc.getElementById('banned-standing').textContent, /^Banned until .+\.Reason: spam in the market/);
  assert.equal(doc.getElementById('form-banned-appeal').hidden, false);
  await page.refresh();
  assert.deepEqual(shown(doc), ['banned'], 'another tab signing in or out does not take the view away');

  await fill(doc, 'form-banned-appeal', { text: WORDS });
  assert.equal(doc.getElementById('said-banned').textContent, 'Your appeal is sent. The answer appears on this page.', 'said outside the form, which the answer hides');
  assert.equal(doc.getElementById('form-banned-appeal').hidden, true);
  assert.equal(doc.getElementById('banned-appeal').querySelector('h3').textContent, 'Waiting for an answer');
  assert.equal(doc.getElementById('form-banned-appeal').querySelector('[name]').value, '');
  assert.equal(stood.env.DB._raw.prepare('SELECT text FROM appeals').get().text, WORDS);

  at.hash = '#sign-in';
  await page.refresh();
  assert.deepEqual(shown(doc), ['sign-in']);
  at.hash = '#banned';
  await page.refresh();
  assert.deepEqual(shown(doc), ['sign-in'], 'gone back to the door, the password is forgotten');
});

test('SITE-PRIVACY with appeals off, a banned sign-in is told its ban at the door as before', async () => {
  const stood = await standService();
  const { doc, who } = await pageOf(stood, { signedIn: false });
  ban(stood.env.DB._raw, who.id);
  await fill(doc, 'form-sign-in', { handle: 'Nystul', password: PASSWORD });
  assert.deepEqual(shown(doc), ['sign-in']);
  assert.match(doc.getElementById('said-sign-in').textContent, /^This account is banned until /);
});

test('SITE-PRIVACY the rows are drawn as text: a standing, its record, an appeal and its answer', () => {
  assert.equal(FOREVER, BAN_FOREVER);
  assert.equal(sanctionText(null, 'en'), 'Your account is in good standing.');
  assert.match(sanctionText({ kind: 'mute', until: 1_800_000_000 }, 'en'), /^Muted in chat until Jan 15, 2027\.$/);
  assert.equal(sanctionText({ kind: 'ban', until: BAN_FOREVER }, 'en'), 'Banned, with no end date.');
  const doc = siteDocument();
  const into = doc.createElement('div');
  const history = [{ kind: 'ban', at: 1_800_000_000, reason: '<b>spam</b>' }, { kind: 'unmute', at: 1_799_000_000 }, { kind: 'mystery', at: 1 }, null];
  assert.equal(drawStanding(doc, into, { sanction: { kind: 'ban', until: 1_800_086_400, reason: '<i>x</i>' }, history }, 'en'), 2);
  assert.equal(into.querySelectorAll('b').length + into.querySelectorAll('i').length, 0);
  assert.deepEqual(into.querySelectorAll('.name').map((node) => node.textContent), ['Banned', 'Mute lifted']);
  assert.equal(drawAppeal(doc, into, null, 'en'), false);
  assert.equal(drawAppeal(doc, into, { status: 'upheld', text: 'my <u>words</u>', createdAt: 1_800_000_000, answer: 'No.' }, 'en'), true);
  assert.equal(into.querySelector('h3').textContent, 'Not granted');
  assert.equal(into.querySelector('.quote').textContent, 'my <u>words</u>');
  assert.equal(into.querySelectorAll('u').length, 0);
  assert.match(into.textContent, /Answer: No\./);
  assert.equal(drawAppeal(doc, into, { status: 'granted', text: 'x', createdAt: 1 }, 'en'), true);
  assert.equal(into.querySelector('h3').textContent, 'Granted');
  assert.match(deletionText({ dueAt: 1_800_000_000 }, 'en'), /^This account will be deleted on Jan 15, 2027\.$/);
});
