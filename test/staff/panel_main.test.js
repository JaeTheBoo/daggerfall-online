// The Staff Panel's entry on its own page, over the real service: what the page loads before it can sign in, the
// address it trusts, the bar's counts, signing out, the tab it names its own, and an address nobody can read.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standStaff, STAFF_PASSWORD } from '../staffRig.mjs';
import { siteDocument, SiteEl } from '../siteDom.mjs';
import { panelWindowFake, pagesFake, staticGraph, indexedDbFake, gameEntryDrop } from '../panelRig.mjs';
import { graph } from '../importGraph.mjs';
import { APPEALS_PAGE } from '../../server-account/src/appeals.js';

// The entry starts the panel on the page it is read in. Here it is read before any page stands, and each pin starts
// it on a page of its own.
const { startPanel, viewFor, COUNTS_EVERY_MS } = await import('../../staff/app/panelMain.js');
const { ACCOUNT_SERVICE, SESSION_KEY, NOT_TOLD } = await import('../../staff/app/panelApi.js');
const { createPanelBridge } = await import('../../staff/app/panelBridge.js');
const { toolOf } = await import('../../staff/app/panelTools.js');
const { startStaffBridge, dropCopiedSession, STAFF_PANEL_TAB } = await import('../../src/net/staffBridge.js');
const { STAFF_HOOK_VERSION } = await import('../../src/net/staffHook.js');
globalThis.Node = /** @type {any} */ (class { static [Symbol.hasInstance](value) { return value instanceof SiteEl || (!!value && typeof value === 'object' && 'data' in value && 'parentNode' in value); } });

const PAGE = readFileSync(new URL('../../staff/index.html', import.meta.url), 'utf8');
const nowS = () => Math.floor(Date.now() / 1000);
const settle = async (times = 8) => {
  for (let i = 0; i < times; i++) await new Promise((go) => setTimeout(go, 15));
};

/** The panel's own page, and the panel started on it as `who`, its calls answered by the stood service and kept. */
function panelOn(stood, who, hash = '') {
  const doc = siteDocument(PAGE);
  doc.createElementNS = (_space, tag) => doc.createElement(tag);
  globalThis.document = doc;
  doc.getElementById('view').focus = () => {};
  const asked = [];
  stood.door.other = (url, init) => {
    if (!String(url).startsWith(ACCOUNT_SERVICE)) return Promise.reject(new Error(`the panel asked ${url}`));
    asked.push([new URL(url).pathname, JSON.parse(init.body)]);
    return stood.fetch(String(url).replace(ACCOUNT_SERVICE, 'https://accounts.invalid'), { ...init, headers: { ...init.headers, 'cf-connecting-ip': '203.0.113.61' } });
  };
  const session = { token: who.session, handle: who.handle, role: who.role, owner: who.owner === true, expiresAt: nowS() + 600 };
  const fake = panelWindowFake({ hash, session: { [SESSION_KEY]: JSON.stringify(session) }, indexedDB: indexedDbFake() });
  startPanel(doc, fake.win);
  /** A press on a link as the page hears it: the primary button and no key held, unless `how` says otherwise. */
  const pressOn = (link, how = {}) => doc.dispatch('click', { target: link, button: 0, ctrlKey: false, metaKey: false, shiftKey: false, altKey: false, ...how });
  /** The staff member presses a link of the panel: the page hears the press, and the browser moves the address. */
  const follow = (link) => {
    pressOn(link);
    fake.move(link.getAttribute('href'));
  };
  const linkTo = (href) => doc.querySelectorAll('a').find((link) => link.getAttribute('href') === href);
  return { doc, asked, follow, pressOn, linkTo, view: doc.getElementById('view'), ...fake };
}

test('PANEL-MAIN the sign-in page loads the panel alone: the game\'s network code is read when the map is opened', () => {
  assert.match(PAGE, /<script type="module" src="\.\/app\/panelMain\.js"><\/script>/);
  const loaded = staticGraph('staff/app/panelMain.js');
  assert.equal(loaded.includes('src/net/online.js'), false, 'the relay client is no part of what the sign-in page waits for');
  assert.deepEqual(loaded.filter((file) => !file.startsWith('staff/app/')).sort(), ['src/net/staffBridge.js', 'src/systems/pageQuery.js'], 'of the game, the bridge\'s words alone');
  assert.ok(loaded.length < 30, `${loaded.length} modules`);
  assert.equal(graph('staff/app/panelMap.js').includes('src/net/online.js'), true, 'the map still reaches it, behind the door it opens');
});

test('PANEL-MAIN a read tool asks by itself only when a link of the panel led to it', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const troll = stood.troll.id;
  const panel = panelOn(stood, stood.asy, `#/tool/v1/staff/strikes?target=${troll}`);
  const reads = (path) => panel.asked.filter(([asked, body]) => asked === path && body.poll !== true).length;
  await settle();
  assert.equal(panel.view.querySelector('h1').textContent, toolOf('/v1/staff/strikes').title);
  assert.equal(panel.view.querySelector('input').value, troll, 'the address the tab opened on fills the player');
  assert.equal(reads('/v1/staff/strikes'), 0, 'and asks nothing: no link of the panel led here');
  // the address moved from outside the panel (another page that opened this tab can do that)
  panel.move(`#/tool/v1/staff/notes?target=${troll}`);
  await settle();
  assert.deepEqual([panel.view.querySelector('input').value, reads('/v1/staff/notes')], [troll, 0]);
  // a link of the panel, pressed: the case page's own link to the same tool
  panel.move(`#/case/${troll}`);
  await settle();
  const notes = panel.linkTo(`#/tool/v1/staff/notes?target=${troll}`);
  assert.ok(notes, 'the case page links to the notes');
  panel.follow(notes);
  await settle();
  assert.equal(reads('/v1/staff/notes'), 1, 'the panel\'s own link asks at once');
  // a press does not vouch for another address: the link pressed went one way, the address was moved another
  const strikes = reads('/v1/staff/strikes');
  panel.pressOn(panel.linkTo('#/tools'));
  panel.move(`#/tool/v1/staff/strikes?target=${stood.sylvia.id}`);
  await settle();
  assert.equal(reads('/v1/staff/strikes'), strikes);
  // nor for the next address after its own
  panel.follow(panel.linkTo('#/tools'));
  await settle();
  panel.move(`#/tool/v1/staff/strikes?target=${troll}`);
  await settle();
  assert.equal(reads('/v1/staff/strikes'), strikes);
  // the same address again, reached from outside this time: the press that once led there vouches for it no more
  panel.move(`#/case/${troll}`);
  await settle();
  panel.follow(panel.linkTo(`#/tool/v1/staff/notes?target=${troll}`));
  await settle();
  assert.equal(reads('/v1/staff/notes'), 2);
  panel.move('#/home');
  await settle();
  panel.move(`#/tool/v1/staff/notes?target=${troll}`);
  await settle();
  assert.equal(reads('/v1/staff/notes'), 2, 'the mark is spent by the draw it was made for');
});

test('PANEL-MAIN a press that does not move this tab vouches for no address', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const troll = stood.troll.id;
  const panel = panelOn(stood, stood.asy, `#/case/${troll}`);
  const reads = (path) => panel.asked.filter(([asked, body]) => asked === path && body.poll !== true).length;
  await settle();
  const notes = `#/tool/v1/staff/notes?target=${troll}`;
  // A press with a key held, or with another button, opens the link in another tab or window: this tab stays where
  // it is. The address is then moved to the link's own from outside.
  for (const how of [{ ctrlKey: true }, { metaKey: true }, { shiftKey: true }, { altKey: true }, { button: 1 }, { button: 2 }]) {
    panel.pressOn(panel.linkTo(notes), how);
    panel.move(notes);
    await settle();
    assert.equal(reads('/v1/staff/notes'), 0, `${JSON.stringify(how)}: the tool waits for a press`);
    assert.equal(panel.view.querySelector('.said').textContent, 'Press Read to ask.');
    panel.move(`#/case/${troll}`);
    await settle();
  }
  // a link to the address the tab is at moves nothing either: a later address that reads the same is not the panel's
  panel.move(notes);
  await settle();
  const self = panel.doc.createElement('a');
  self.setAttribute('href', notes);
  panel.view.append(self);
  panel.pressOn(self);
  await panel.fire('hashchange');
  await settle();
  assert.equal(reads('/v1/staff/notes'), 0);
  // the plain press still vouches
  panel.move(`#/case/${troll}`);
  await settle();
  panel.follow(panel.linkTo(notes));
  await settle();
  assert.equal(reads('/v1/staff/notes'), 1);
});

test('PANEL-MAIN the Players view follows the address rule: an address from outside searches for nothing and opens no card', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const troll = stood.troll.id;
  const refused = stood.audits('refused').length;
  // a Moderator's tab, sent to the Players view by an address another page set: by an id, and by a name
  const panel = panelOn(stood, stood.asy, `#/players?q=${troll}`);
  const reads = (path) => panel.asked.filter(([asked, body]) => asked === path && body.poll !== true).length;
  await settle();
  assert.deepEqual([panel.win.location.hash, panel.view.querySelector('h1').textContent, panel.view.querySelector('input').value], [`#/players?q=${troll}`, 'Players', troll], 'the id is in the box, and no card is opened');
  panel.move('#/players?q=Tro');
  await settle();
  assert.deepEqual([panel.view.querySelector('input').value, panel.view.querySelector('.said').textContent], ['Tro', 'Press Find to ask.']);
  assert.deepEqual([reads('/v1/staff/players'), reads('/v1/staff/player'), reads('/v1/staff/strikes'), stood.audits('refused').length], [0, 0, 0, refused], 'nothing was asked, so nothing was written down as refused');
});

test('PANEL-MAIN the panel names its tab, so the game leaves its session alone when that tab is taken to the game', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const panel = panelOn(stood, stood.asy, '#/home');
  await settle();
  assert.equal(panel.win.name, STAFF_PANEL_TAB);
  const held = panel.win.sessionStorage.getItem(SESSION_KEY);
  assert.ok(held);
  // The tab has an opener (another page opened the panel), and is taken to the game by its address: typed, or set by
  // the page that opened it. A tab keeps its name and its storage across that. The game starts, and its bridge after.
  const asGame = (name) => ({ name, opener: {}, location: { origin: panel.win.location.origin, search: '?staff=1' }, sessionStorage: panel.win.sessionStorage, addEventListener: () => {} });
  const tab = asGame(panel.win.name);
  tab.parent = tab;
  gameEntryDrop().run(tab);
  dropCopiedSession(tab);
  assert.equal(panel.win.sessionStorage.getItem(SESSION_KEY), held, 'the panel\'s own session is no copy: Back finds the panel signed in');
  // without the name this is a tab a page opened, and what it holds is a copy
  const copy = asGame('');
  copy.parent = copy;
  gameEntryDrop().run(copy);
  assert.equal(panel.win.sessionStorage.getItem(SESSION_KEY), null);
});

test('PANEL-MAIN the eyes follow at once for the panel\'s own link, and wait for a press for any other address', async () => {
  const sub = 'd'.repeat(24);
  const followed = async (own) => {
    const pages = pagesFake();
    const panelPage = pages.page();
    const game = pages.page({ search: '?staff=1', parent: panelPage });
    const bridge = createPanelBridge({ call: async () => ({ ok: true, data: { hidden: false } }), win: panelPage.self });
    globalThis.document = siteDocument();
    const view = viewFor({ bridge, hide: async () => true, hidden: async () => false }, { path: '/eyes', parts: ['eyes'], query: { sub }, own });
    view.node.querySelector('iframe').contentWindow = pages.view(game, panelPage);
    startStaffBridge(game.self);
    await pages.settle();
    game.self.postMessage({ dfoStaff: 'hook', v: STAFF_HOOK_VERSION }, game.self.location.origin);
    await pages.settle();
    view.leave();
    bridge.close();
    return game.spoken.some((word) => word.dfoStaff === 'follow' && word.sub === sub);
  };
  assert.deepEqual([await followed(true), await followed(false), await followed(undefined)], [true, false, false]);
});

test('PANEL-MAIN the bar\'s counts stay through a change of view, count every appeal that waits, and are asked as tallies', async (t) => {
  const stood = await standStaff({ APPEALS: 'on' });
  t.after(stood.restore);
  const appeal = async (name, i) => {
    const who = await stood.registered(name);
    stood.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowS() + 86400, who.id);
    stood.raw.prepare("INSERT INTO appeals (id, player_id, kind, action_id, text, created_at) VALUES (?, ?, 'ban', NULL, 'Please look at this again, I did nothing wrong.', ?)").run(`ap-${name}`, who.id, nowS() - 60 * i);
  };
  await appeal('First', 1);
  await appeal('Second', 2);
  const panel = panelOn(stood, stood.asy, '#/home');
  const countOn = (path) => panel.doc.getElementById('nav').querySelector(`[data-path="${path}"]`).querySelector('.count')?.textContent ?? null;
  await settle();
  assert.equal(countOn('/appeals'), '2');
  const read = panel.asked.length;
  panel.follow(panel.linkTo('#/tools'));
  await settle();
  assert.equal(panel.view.querySelector('h1').textContent, 'Tools');
  assert.equal(countOn('/appeals'), '2', 'the bar drawn again for the new view keeps its counts');
  assert.deepEqual(panel.asked.slice(read).filter(([path]) => path === '/v1/staff/appeals'), [], 'without asking again');
  // more waiting than one page holds: the count is of them all
  for (let i = 0; i < APPEALS_PAGE; i++) await appeal(`More${i}`, 3 + i);
  assert.deepEqual(panel.timers.map((timer) => timer.ms), [COUNTS_EVERY_MS], 'the counts are read on one clock');
  await panel.timers[0].fn();
  assert.equal(countOn('/appeals'), String(APPEALS_PAGE + 2));
  const bar = panel.asked.filter(([path, body]) => (path === '/v1/staff/appeals' || path === '/v1/staff/cases') && Object.keys(body).sort().join() === 'poll,tally');
  assert.equal(bar.length, 4, 'two asks of the bar, each of the cases and the appeals');
  assert.ok(bar.every(([, body]) => body.poll === true && body.tally === true), 'each a poll, so it does not keep the session alive, and a tally, so it is answered counts alone');
  assert.equal(stood.audits('appeals-read').length + stood.audits('cases-read').length, 0, 'the bar reads no list, so it writes no read');
});

test('PANEL-MAIN the bar\'s counts are cleared on sign-out: the next session never shows the last one\'s', async (t) => {
  const stood = await standStaff({ APPEALS: 'on' });
  t.after(stood.restore);
  for (const [name, i] of [['First', 1], ['Second', 2]]) {
    const who = await stood.registered(name);
    stood.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowS() + 86400, who.id);
    stood.raw.prepare("INSERT INTO appeals (id, player_id, kind, action_id, text, created_at) VALUES (?, ?, 'ban', NULL, 'Please look at this again, I did nothing wrong.', ?)").run(`ap-${name}`, who.id, nowS() - 60 * i);
  }
  const panel = panelOn(stood, stood.asy, '#/home');
  const countOn = (path) => panel.doc.getElementById('nav').querySelector(`[data-path="${path}"]`).querySelector('.count')?.textContent ?? null;
  await settle();
  assert.equal(countOn('/appeals'), '2');
  await panel.doc.getElementById('sign-out').fire('click');
  assert.ok(panel.view.querySelector('form [name="password"]'), 'signed out');
  // Another member signs in on the same page, through the panel's own form. The service has not answered the bar's
  // first ask of the counts yet: the bar shows none, never the counts the last session read.
  const service = stood.door.other;
  let waiting = 0;
  stood.door.other = (url, init) => {
    if (JSON.parse(init.body).tally !== true) return service(url, init);
    waiting += 1;
    return new Promise(() => {});
  };
  const invite = (await stood.staff('/v1/staff/invite', { handle: 'Tabbyvish' }, stood.chief.session)).body.invite;
  const fieldOf = (name) => panel.view.querySelectorAll('[name]').find((field) => field.getAttribute('name') === name);
  fieldOf('handle').value = 'Tabbyvish';
  fieldOf('password').value = STAFF_PASSWORD;
  await panel.view.querySelector('form').fire('submit');
  fieldOf('invite').value = invite;
  await panel.view.querySelector('form').fire('submit');
  await settle();
  assert.deepEqual([panel.doc.getElementById('top').hidden, panel.doc.getElementById('me-name').textContent], [false, 'Tabbyvish'], 'the new session is open');
  assert.equal(waiting, 2, 'and has asked for its counts, of the cases and of the appeals');
  assert.equal(countOn('/appeals'), null);
});

test('PANEL-MAIN a sign-out the service did not hear says so', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const panel = panelOn(stood, stood.asy, '#/home');
  await settle();
  const banner = panel.doc.getElementById('banner');
  assert.deepEqual([banner.hidden, panel.doc.getElementById('top').hidden], [true, false]);
  stood.door.other = () => Promise.reject(new Error('down'));
  await panel.doc.getElementById('sign-out').fire('click');
  assert.deepEqual([banner.hidden, banner.textContent, banner.className], [false, NOT_TOLD, 'banner bad']);
  assert.equal(panel.win.sessionStorage.getItem(SESSION_KEY), null, 'the tab lets go of the session all the same');
  assert.ok(panel.view.querySelector('form [name="password"]'), 'and shows the sign-in');
  assert.equal(stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_sessions').get().n > 0, true, 'the service still holds it, as the words say');

  // a sign-out the service heard, and one for a session it had already ended, say nothing
  const heard = panelOn(stood, stood.tab, '#/home');
  await settle();
  await heard.doc.getElementById('sign-out').fire('click');
  assert.equal(heard.doc.getElementById('banner').hidden, true);
  const ended = panelOn(stood, stood.asy, '#/home');
  await settle();
  stood.raw.prepare('DELETE FROM staff_sessions').run();
  await ended.doc.getElementById('sign-out').fire('click');
  assert.equal(ended.doc.getElementById('banner').hidden, true);
  assert.ok(ended.view.querySelector('form [name="password"]'));
});

test('PANEL-MAIN an address that cannot be read draws the page that says so', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const panel = panelOn(stood, stood.asy, '#/case/%');
  await settle();
  assert.equal(panel.view.textContent, 'There is no such page.');
  panel.move('#/home');
  await settle();
  assert.equal(panel.view.querySelector('h1').textContent, 'Home');
  panel.move('#/player/%E0%A4%A');
  await settle();
  assert.equal(panel.view.textContent, 'There is no such page.');
});
