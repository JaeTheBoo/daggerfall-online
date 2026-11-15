// The Account page's guards, each proven by the case it is for: a refused sign-out, a late answer, the codes view,
// a held press, a ban, a browser with no timeout signal, the trip to Discord, the page's own window, one account's
// desk after another's, and the folded menu.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standService } from '../accountDb.mjs';
import { siteDocument, siteStorageFake } from '../siteDom.mjs';
import { sitePage } from '../../src/site/siteMap.js';
import { transformSitePage } from '../../scripts/siteHtml.mjs';
import { readSession, keepSiteSession, forgetSiteSession } from '../../src/site/account/siteSession.js';
import { siteRefusalText } from '../../src/site/account/refusalWords.js';
import { accountAsk } from '../../src/site/account/accountApi.js';
import { signIn, beginDiscordSignIn, finishDiscordSignIn, DISCORD_DEVICE_KEY } from '../../src/site/account/accountFlows.js';
import { takeDiscordReturn, fileSaver, guardCodes, SAVE_LINK_MS } from '../../src/site/account/accountWindow.js';
import { drawLinks, drawDiscordLink } from '../../src/site/account/accountDesk.js';
import { mountAccount } from '../../src/site/pages/accountPage.js';
import { foldMenu } from '../../src/site/siteShell.js';
import { askLimit, siteGet } from '../../src/site/siteApi.js';

const BASE = 'https://accounts.invalid';
const PASSWORD = 'a good long one';
const GOOD = { handle: 'Nystul', password: PASSWORD, again: PASSWORD, terms: true, privacy: true };
const nowS = () => Math.floor(Date.now() / 1000);
const pageDoc = () => {
  const page = sitePage('account');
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
const ban = (raw, id, reason = 'spam') => {
  raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE id = ?').run(nowS() + 86400, reason, id);
  raw.prepare("INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, at) VALUES (?, 'ban', ?, ?, 'staff', 'A moderator', ?)").run(id, nowS() + 86400, reason, nowS());
};
const sessionOf = (stood, who) => stood.env.DB._raw.prepare('SELECT id FROM sessions WHERE player_id = ?').get(who.id).id;
const signedIn = (stood, storage, who, name) => keepSiteSession(storage, { id: who.id, name, kind: 'linked', sessionId: sessionOf(stood, who), secret: who.secret });

/** The service behind a gate: a call whose address matches is refused, or held until it is let go, and each is counted. */
function gated(stood) {
  const gate = { refuse: null, hold: null, asked: [] };
  const via = {
    base: BASE,
    fetch: async (url, init) => {
      gate.asked.push(String(url).slice(BASE.length));
      if (gate.refuse?.test(String(url))) return new Response('{"error":"rate"}', { status: 429 });
      if (gate.hold?.at.test(String(url))) {
        const wait = gate.hold.until;
        gate.hold = null;
        await wait;
      }
      return stood.fetch(url, init);
    },
  };
  return { gate, via };
}

/** A page, signed out, or at its desk for a new registered account. */
async function pageFor(stood, { name = 'Nystul', signed = true, hash = '', more = {} } = {}) {
  const who = await stood.registered(name);
  const storage = siteStorageFake();
  if (signed) signedIn(stood, storage, who, name);
  const { gate, via } = gated(stood);
  const doc = pageDoc();
  const at = { hash };
  const page = mountAccount(doc, { via, storage, hash: () => at.hash, go: (next) => { at.hash = next ? `#${next}` : ''; }, ...more });
  await page.learn();
  await page.refresh();
  gate.asked.length = 0;
  return { who, storage, gate, via, doc, at, page };
}

test('SITE-ACCOUNT-PROOF a refused sign-out everywhere is said, and the desk is left as it was', async () => {
  const stood = await standService();
  const { doc, gate, storage } = await pageFor(stood);
  gate.refuse = /\/v1\/auth\/logout$/;
  await doc.getElementById('sign-out-all').fire('click');
  assert.deepEqual(shown(doc), ['desk']);
  assert.equal(doc.getElementById('said-desk').textContent, siteRefusalText('rate'), 'the refusal stays on the desk\'s line');
  assert.ok(readSession(storage), 'nobody was signed out');
  assert.deepEqual(gate.asked, ['/v1/auth/logout'], 'and nothing was read again over it');
});

test('SITE-ACCOUNT-PROOF an older draw\'s late answer draws nothing over the desk that took its place', async () => {
  const stood = await standService();
  const { doc, gate, storage, page } = await pageFor(stood, { name: 'Alice', signed: false });
  const alice = stood.env.DB._raw.prepare("SELECT id FROM players WHERE handle = 'Alice'").get();
  const aliceSecret = (await signIn({ base: BASE, fetch: (url, init) => stood.fetch(url, init) }, storage, { handle: 'Alice', password: PASSWORD })).ok;
  assert.equal(aliceSecret, true);
  assert.equal(readSession(storage).id, alice.id);
  let letGo = () => {};
  gate.hold = { at: /\/v1\/account$/, until: new Promise((done) => { letGo = done; }) };
  const first = page.refresh();
  const bob = await stood.registered('Bobbin');
  signedIn(stood, storage, bob, 'Bobbin');
  await page.refresh();
  assert.match(doc.getElementById('desk-profile').textContent, /Bobbin/);
  letGo();
  await first;
  assert.match(doc.getElementById('desk-profile').textContent, /Bobbin/, 'the first account\'s answer came late and drew nothing');
  assert.equal(/Alice/.test(doc.getElementById('desk-profile').textContent), false);
});

test('SITE-ACCOUNT-PROOF while the codes show, the language picker is held and the codes outlast their session', async () => {
  const stood = await standService();
  const storage = siteStorageFake();
  const doc = pageDoc();
  const at = { hash: '#create' };
  const page = mountAccount(doc, { via: gated(stood).via, storage, hash: () => at.hash, go: (next) => { at.hash = next ? `#${next}` : ''; } });
  await page.refresh();
  const picker = doc.getElementById('site-lang');
  assert.equal(picker.hasAttribute('disabled'), false);
  await fill(doc, 'form-create', GOOD);
  assert.deepEqual(shown(doc), ['codes']);
  assert.equal(picker.hasAttribute('disabled'), true, 'a new language would read the page again and lose the codes');
  const codes = doc.getElementById('codes').textContent;
  assert.ok(codes.length > 20);
  // another tab signs this device out: the codes are the only copy, so they stay until their own Done
  forgetSiteSession(storage);
  await page.refresh();
  assert.deepEqual(shown(doc), ['codes']);
  assert.equal(doc.getElementById('codes').textContent, codes);
  assert.equal(page.codesShown(), true);
  await doc.getElementById('codes-done').fire('click');
  assert.equal(page.codesShown(), false);
  assert.equal(picker.hasAttribute('disabled'), false, 'the picker is given back');
  assert.deepEqual(shown(doc), ['sign-in']);
  assert.equal(doc.getElementById('codes').textContent, '');
});

test('SITE-ACCOUNT-PROOF a press runs once: its button is held while its act runs, and a refused row gives its button back', async () => {
  const stood = await standService({ ACCOUNT_EXPORT: 'on' });
  const files = [];
  const { doc, gate, storage, who, page } = await pageFor(stood, { more: { saveFile: (name) => files.push(name) } });
  const button = doc.getElementById('data-get');
  let letGo = () => {};
  gate.hold = { at: /\/v1\/account\/export$/, until: new Promise((done) => { letGo = done; }) };
  const first = button.fire('click');
  assert.equal(button.hasAttribute('disabled'), true, 'held while the copy is made');
  const second = button.fire('click');
  letGo();
  await Promise.all([first, second]);
  assert.equal(button.hasAttribute('disabled'), false, 'and given back');
  assert.equal(gate.asked.filter((path) => path === '/v1/account/export').length, 1, 'the second press asked for nothing');
  assert.equal(files.length, 1);

  // another device of this account, and its row's button on the desk
  assert.equal((await signIn({ base: BASE, fetch: (url, init) => stood.fetch(url, init) }, siteStorageFake(), { handle: 'Nystul', password: PASSWORD, label: 'Other' })).ok, true);
  await page.refresh();
  const close = doc.getElementById('desk-devices').querySelectorAll('button');
  assert.equal(close.length, 1, 'this device has no button of its own');
  gate.refuse = /\/v1\/auth\/session/;
  await close[0].fire('click');
  assert.equal(close[0].hasAttribute('disabled'), false, 'a refused close can be pressed again');
  assert.equal(doc.getElementById('said-desk').textContent, siteRefusalText('rate'));
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM sessions WHERE player_id = ?').get(who.id).n, 2);
  assert.ok(readSession(storage));

  // a row the desk draws by its own function holds its button the same way
  const into = siteDocument().createElement('ul');
  const waits = [];
  const letAll = () => { for (const done of waits.splice(0)) done(); };
  let acts = 0;
  drawLinks(doc, into, { on: true, linked: true }, () => {
    acts += 1;
    return new Promise((done) => waits.push(done));
  });
  const unlink = into.querySelector('button');
  const one = unlink.fire('click');
  assert.equal(unlink.hasAttribute('disabled'), true);
  const two = unlink.fire('click');
  letAll();
  await Promise.all([one, two]);
  assert.equal(acts, 1);
  assert.equal(unlink.hasAttribute('disabled'), false);
  const row = siteDocument().createElement('ul');
  const sent = [];
  drawDiscordLink(doc, row, { on: true, linked: null }, { password: false, onLink: (password) => new Promise((done) => { sent.push(password); waits.push(done); }), onUnlink() {} });
  const link = row.querySelector('button');
  const begun = link.fire('click');
  const again = link.fire('click');
  letAll();
  await Promise.all([begun, again]);
  assert.deepEqual(sent, [''], 'one trip is begun, however many presses');
});

test('SITE-ACCOUNT-PROOF a ban: no password is left in the door\'s field, the appeal line is not left for the next, and a signed-in desk can still ask to be deleted', async () => {
  const stood = await standService({ APPEALS: 'on', ACCOUNT_DELETE: 'on' });
  const { doc, who, at, page } = await pageFor(stood, { signed: false });
  ban(stood.env.DB._raw, who.id, 'spam in the market');
  await fill(doc, 'form-sign-in', { handle: 'Nystul', password: PASSWORD });
  assert.deepEqual(shown(doc), ['banned']);
  assert.equal(doc.getElementById('form-sign-in').querySelector('[name="password"]').value, '', 'the password is in memory alone, for the appeal');
  await fill(doc, 'form-banned-appeal', { text: 'I did not say what the report says. Please read the lines again.' });
  assert.match(doc.getElementById('said-banned').textContent, /^Your appeal is sent/);
  at.hash = '#sign-in';
  await page.refresh();
  assert.deepEqual(shown(doc), ['sign-in']);
  assert.equal(doc.getElementById('said-banned').textContent, '', 'the next banned account does not read that its appeal was sent');

  // the same account, banned while it was signed in: its account read is refused, and the desk goes by the session's kind
  const storage = siteStorageFake();
  keepSiteSession(storage, { id: who.id, name: 'Nystul', kind: 'linked', sessionId: 'x', secret: who.secret });
  const desk = pageDoc();
  const signed = mountAccount(desk, { via: gated(stood).via, storage, hash: () => '' });
  await signed.learn();
  await signed.refresh();
  assert.match(desk.getElementById('said-desk').textContent, /^This account is banned until /);
  const field = desk.getElementById('form-delete').querySelector('[data-for="linked"]');
  assert.equal(field.hidden, false, 'a registered account is asked for the password its deletion needs');
  await fill(desk, 'form-delete', { password: PASSWORD });
  assert.equal(desk.getElementById('said-delete').textContent, '');
  assert.equal(desk.getElementById('leaving').hidden, false, 'the deletion was asked for');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM account_deletions WHERE player_id = ?').get(who.id).n, 1);
});

test('SITE-ACCOUNT-PROOF a browser with no timeout signal still makes its calls', async (t) => {
  const real = AbortSignal.timeout;
  t.after(() => {
    AbortSignal.timeout = real;
  });
  assert.ok(askLimit(5) instanceof AbortSignal);
  AbortSignal.timeout = undefined;
  assert.equal(askLimit(5), undefined);
  const signals = [];
  const answer = await siteGet('/x', { base: BASE, fetch: async (url, init) => { signals.push(init.signal); return Response.json({ fine: true }); } });
  assert.deepEqual(answer, { ok: true, data: { fine: true } });
  const asked = await accountAsk({ base: BASE, fetch: async (url, init) => { signals.push(init.signal); return Response.json({ fine: true }); } }, '/x', {});
  assert.equal(asked.ok, true);
  assert.deepEqual(signals, [undefined, undefined]);
});

test('SITE-ACCOUNT-PROOF the trip to Discord begins only where the tab keeps its secret, and a call that never arrived spends nothing', async () => {
  const calls = [];
  const never = { base: BASE, fetch: async (url) => { calls.push(String(url)); return Response.json({}); } };
  const closed = { getItem: () => null, setItem() { throw new Error('quota'); }, removeItem() {} };
  assert.deepEqual(await beginDiscordSignIn(never, closed, 'Website'), { ok: false, error: 'not-kept' });
  assert.deepEqual(await beginDiscordSignIn(never, null, 'Website'), { ok: false, error: 'not-kept' });
  assert.deepEqual(calls, [], 'no device code was asked for a tab that could not end the trip');

  const tab = siteStorageFake({ [DISCORD_DEVICE_KEY]: 'the-device-secret' });
  const storage = siteStorageFake();
  const dead = { base: BASE, fetch: () => Promise.reject(new Error('no network')) };
  assert.deepEqual(await finishDiscordSignIn(dead, storage, tab, 'ticket-1'), { ok: false, error: 'offline' });
  assert.equal(tab.getItem(DISCORD_DEVICE_KEY), 'the-device-secret', 'the secret is kept for the next try');
  const broken = { base: BASE, fetch: async () => new Response('not json', { status: 502 }) };
  assert.deepEqual(await finishDiscordSignIn(broken, storage, tab, 'ticket-1'), { ok: false, error: 'server' });
  assert.equal(tab.getItem(DISCORD_DEVICE_KEY), 'the-device-secret');
  const refused = { base: BASE, fetch: async () => new Response('{"error":"discord-failed"}', { status: 403 }) };
  assert.deepEqual(await finishDiscordSignIn(refused, storage, tab, 'ticket-1'), { ok: false, error: 'discord-failed' });
  assert.equal(tab.getItem(DISCORD_DEVICE_KEY), null, 'an answer from the service spends it');
  assert.equal(readSession(storage), null);
});

test('SITE-ACCOUNT-PROOF the page\'s window: a return from Discord leaves the address at once, a saved file\'s link outlives its press, and leaving the codes asks first', () => {
  const replaced = [];
  const winAt = (href) => {
    const url = new URL(href);
    return { location: { href, search: url.search, hash: url.hash }, history: { replaceState: (state, title, to) => replaced.push(to) } };
  };
  assert.deepEqual(takeDiscordReturn(winAt('https://site.example/account/?discord=signed&lang=de#sign-in&ticket=abc-1.def_2')), { word: 'signed', ticket: 'abc-1.def_2' });
  assert.deepEqual(replaced, ['/account/?lang=de#sign-in'], 'the word and the ticket are in no later address');
  assert.deepEqual(takeDiscordReturn(winAt('https://site.example/account/?discord=linked#overview&ticket=t.2')), { word: 'linked', ticket: 't.2' });
  assert.equal(replaced[1], '/account/#overview');
  assert.deepEqual(takeDiscordReturn(winAt('https://site.example/account/?discord=failed')), { word: 'failed', ticket: null });
  assert.equal(replaced[2], '/account/');
  assert.deepEqual(takeDiscordReturn(winAt('https://site.example/account/?lang=de#security')), { word: null, ticket: null });
  assert.equal(replaced.length, 3, 'an address with nothing from Discord is left alone');
  // the page takes it before it waits for anything: the site's own start comes after
  const entry = readFileSync(new URL('../../src/site/pages/accountPage.js', import.meta.url), 'utf8');
  const taken = entry.indexOf('const back = takeDiscordReturn(window);');
  assert.ok(taken > 0 && taken < entry.indexOf('startSite({'), 'before startSite');
  assert.equal(entry.slice(taken).split('takeDiscordReturn').length, 2);
  // and the page it mounts saves files by the link that outlives its press, and guards its own codes
  assert.ok(entry.includes('saveFile: fileSaver(doc, window),'));
  assert.ok(entry.includes('guardCodes(window, page.codesShown);'));

  const doc = siteDocument();
  const made = doc.createElement;
  const clicks = [];
  doc.createElement = (tag) => {
    const node = made(tag);
    node.click = () => clicks.push({ href: node.href, name: node.download, inPage: doc.body.children.includes(node), hidden: node.hidden });
    return node;
  };
  const blobs = [];
  const revoked = [];
  const timers = [];
  const win = {
    Blob,
    URL: { createObjectURL: (blob) => { blobs.push(blob); return `blob:${blobs.length}`; }, revokeObjectURL: (url) => revoked.push(url) },
    setTimeout: (fn, span) => timers.push([fn, span]),
  };
  const save = fileSaver(doc, win);
  save('dfo-online-recovery-codes.txt', 'codes');
  save('dfo-online-data.json', '{}');
  assert.deepEqual(clicks, [{ href: 'blob:1', name: 'dfo-online-recovery-codes.txt', inPage: true, hidden: true }, { href: 'blob:2', name: 'dfo-online-data.json', inPage: true, hidden: true }]);
  assert.deepEqual(blobs.map((blob) => blob.type), ['text/plain', 'application/json']);
  assert.deepEqual(revoked, [], 'the address stands after the press');
  assert.deepEqual(timers.map(([, span]) => span), [SAVE_LINK_MS, SAVE_LINK_MS]);
  assert.ok(SAVE_LINK_MS >= 1000);
  assert.equal(doc.body.children.length, 2);
  for (const [fn] of timers) fn();
  assert.deepEqual(revoked, ['blob:1', 'blob:2']);
  assert.equal(doc.body.children.length, 0, 'and the links are taken out of the page');

  const listeners = {};
  let codes = false;
  guardCodes({ addEventListener: (type, fn) => { listeners[type] = fn; } }, () => codes);
  const leave = () => {
    const event = { stopped: false, preventDefault() { this.stopped = true; } };
    listeners.beforeunload(event);
    return event;
  };
  assert.deepEqual([leave().stopped, 'returnValue' in leave()], [false, false], 'a page with no codes showing lets a leave go');
  codes = true;
  assert.deepEqual([leave().stopped, leave().returnValue], [true, '']);
});

test('SITE-ACCOUNT-PROOF one account\'s typed fields are never the next one\'s, an empty tab is not offered, and an address for something else moves nothing', async () => {
  const stood = await standService({ APPEALS: 'on' });
  const { doc, gate, storage, at, page } = await pageFor(stood, { name: 'Alice' });
  const old = doc.getElementById('form-password').querySelector('[name="oldPassword"]');
  const proof = doc.getElementById('device-password');
  const appeal = doc.getElementById('form-appeal').querySelector('[name]');
  old.value = 'half typed';
  proof.value = 'typed too';
  appeal.value = 'words not sent';
  assert.equal(doc.querySelector('[data-tab-link="privacy"]').hidden, false, 'appeals are on: the tab holds the standing');
  const linked = doc.querySelectorAll('[data-for="linked"]');
  assert.ok(linked.length >= 4 && linked.every((part) => !part.hidden));
  const bob = await stood.registered('Bobbin');
  signedIn(stood, storage, bob, 'Bobbin');
  gate.refuse = /\/v1\/account$/;
  await page.refresh();
  assert.deepEqual([old.value, proof.value, appeal.value], ['', '', ''], 'what one account typed is not left for the next');
  assert.ok(doc.querySelectorAll('[data-for]').every((part) => part.hidden), 'nor is what the desk offered that account, until the next one is read');
  gate.refuse = null;
  await page.refresh();
  assert.ok(linked.every((part) => !part.hidden));

  // the skip link's address, or any address that names no view, tab or device code, changes nothing
  at.hash = '#security';
  await page.turnTo();
  assert.equal(doc.getElementById('security').hidden, false);
  old.value = 'typed again';
  gate.asked.length = 0;
  at.hash = '#main';
  assert.equal(await page.turnTo(), undefined);
  assert.equal(doc.getElementById('security').hidden, false, 'the desk stays on its tab');
  assert.equal(old.value, 'typed again');
  assert.deepEqual(gate.asked, []);

  // with nothing of the privacy tab's on, the tab is not offered; and a view that takes another's place takes the focus
  const bare = await pageFor(await standService(), { signed: false, hash: '#create' });
  assert.equal(bare.doc.querySelector('[data-tab-link="privacy"]').hidden, true);
  assert.deepEqual(shown(bare.doc), ['create']);
  bare.at.hash = '#main';
  await bare.page.turnTo();
  assert.deepEqual(shown(bare.doc), ['create'], 'the door stays where it was');
  const focused = [];
  for (const id of ['sign-in-h', 'create-h', 'recover-h']) bare.doc.getElementById(id).focus = () => focused.push(id);
  bare.at.hash = '#recover';
  await bare.page.turnTo();
  assert.deepEqual(shown(bare.doc), ['recover']);
  await bare.page.refresh();
  assert.deepEqual(focused, ['recover-h'], 'the new view\'s heading is focused, once');
  for (const id of ['sign-in-h', 'create-h', 'recover-h', 'codes-h', 'banned-h']) assert.equal(bare.doc.getElementById(id).getAttribute('tabindex'), '-1', id);
});

test('SITE-ACCOUNT-PROOF the folded menu closes on a link\'s press and on Escape', () => {
  const doc = pageDoc();
  assert.equal(foldMenu(doc), true);
  const check = doc.getElementById('bar-check');
  const focused = [];
  check.focus = () => focused.push('bar-check');
  check.checked = true;
  doc.getElementById('bar-nav').dispatch('click');
  assert.equal(check.checked, false, 'a link in the menu was pressed');
  doc.dispatch('keydown', { key: 'Escape' });
  assert.deepEqual(focused, [], 'Escape with the menu shut does nothing');
  check.checked = true;
  doc.dispatch('keydown', { key: 'Enter' });
  assert.equal(check.checked, true);
  doc.dispatch('keydown', { key: 'Escape' });
  assert.equal(check.checked, false);
  assert.deepEqual(focused, ['bar-check'], 'and the focus goes back to the menu\'s own control');
  assert.equal(foldMenu(siteDocument()), false, 'a page with no menu has none to fold');
  assert.equal(doc.getElementById('bar-nav').querySelector('.nav-account').getAttribute('href').endsWith('account/'), true, 'the folded menu holds the way to Account');
});

test('SITE-ACCOUNT-PROOF a read refused for a secret the device has since replaced signs nobody out: the desk is read again', async () => {
  const stood = await standService();
  const { doc, storage, who, via, page, gate } = await pageFor(stood);
  // the same account's other session: what the device holds once its secret has been replaced
  const other = siteStorageFake();
  assert.equal((await signIn({ base: BASE, fetch: (url, init) => stood.fetch(url, init) }, other, { handle: 'Nystul', password: PASSWORD })).ok, true);
  const next = readSession(other);
  const real = via.fetch;
  let moved = false;
  via.fetch = async (url, init) => {
    if (!moved && String(url).endsWith('/v1/account')) {
      moved = true;
      stood.env.DB._raw.prepare('DELETE FROM sessions WHERE id = ?').run(readSession(storage).sessionId);
      keepSiteSession(storage, next);
    }
    return real(url, init);
  };
  await page.refresh();
  assert.deepEqual(shown(doc), ['desk']);
  assert.equal(readSession(storage).secret, next.secret, 'the session held now is kept');
  assert.match(doc.getElementById('desk-profile').textContent, /Nystul/);
  assert.equal(gate.asked.filter((path) => path === '/v1/account').length, 2, 'the account is read again under it');
  assert.equal(forgetSiteSession(storage, who.secret), false);
  assert.ok(readSession(storage));
  // refused under the secret it does hold, the device is signed out
  stood.env.DB._raw.prepare('DELETE FROM sessions WHERE player_id = ?').run(who.id);
  await page.refresh();
  assert.deepEqual(shown(doc), ['sign-in']);
  assert.equal(readSession(storage), null);
});
