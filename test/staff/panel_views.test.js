// The Staff Panel's views on a small DOM, over the real service: the queue and a case's acts, the appeals, the tools
// made from the catalogue, the player card, the region map on a stand-in link, and the eyes over the bridge.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { standStaff } from '../staffRig.mjs';
import { siteDocument, SiteEl } from '../siteDom.mjs';
import { memoryStorage, memoryKeyStore, pagesFake } from '../panelRig.mjs';
import { STAFF_AUDIT_PAGE } from '../../server-account/src/staff.js';
import { APPEALS_PAGE } from '../../server-account/src/appeals.js';

// The panel makes its nodes on the page's own document. The stand-in is set before its modules are read.
const doc = siteDocument();
doc.createElementNS = (_space, tag) => doc.createElement(tag);
globalThis.document = doc;
globalThis.Node = /** @type {any} */ (class { static [Symbol.hasInstance](value) { return value instanceof SiteEl || (!!value && typeof value === 'object' && 'data' in value && 'parentNode' in value); } });

const { reportsView, caseView, recordNode, minutesWord, clickId, MUTE_MINUTES } = await import('../../staff/app/panelReports.js');
const { appealsView, outcomeText, listStands, NOTHING_LIFTED, REREADS_MAX } = await import('../../staff/app/panelAppeals.js');
const { toolsView, toolView, toolOf, nextPage } = await import('../../staff/app/panelTools.js');
const { signInView, ENROL_AGAIN_AFTER } = await import('../../staff/app/panelSignIn.js');
const { playersView, playerView, PROFILE_TABS } = await import('../../staff/app/panelPlayers.js');
const { answerNode, valueNode, isMoment, labelOf, columnsOf, tableNode } = await import('../../staff/app/panelRender.js');
const { mapView, boxOf, MAP_STATES } = await import('../../staff/app/panelMap.js');
const { eyesView, HOOK_VERSION, HOOK_ASK_MS } = await import('../../staff/app/panelEyes.js');
const { createPanelBridge } = await import('../../staff/app/panelBridge.js');
const { startStaffBridge } = await import('../../src/net/staffBridge.js');
const { make, when, ago, sureButton, panelClock, SURE_AFTER_MS, SURE_FOR_MS, NOTHING_DONE } = await import('../../staff/app/panelDom.js');
/** Let the time between two presses pass, so the second is a second press and not the end of a double-click. */
const pause = (span = SURE_AFTER_MS + 1) => {
  const at = panelClock.now() + span;
  panelClock.now = () => at;
};
const { STAFF_HOOK_VERSION } = await import('../../src/net/staffHook.js');
const { LADDER_MIN } = await import('../../src/net/safety/safetyLaw.js');
const { SESSION_KEY: GAME_SESSION_KEY } = await import('../../src/net/accountClient.js');
const { DEFAULT_SERVER } = await import('../../src/net/online.js');

const nowS = () => Math.floor(Date.now() / 1000);
const settle = async (times = 6) => {
  for (let i = 0; i < times; i++) await new Promise((go) => setTimeout(go, 15));
};
const press = (root, words) => root.querySelectorAll('button').find((button) => button.textContent.startsWith(words));
/** Wait until a view that fills itself later says so. */
const until = async (ready, tries = 200) => {
  for (let i = 0; i < tries && !ready(); i++) await new Promise((go) => setTimeout(go, 15));
  assert.ok(ready(), 'the view filled itself');
};
/** A press that asks twice, pressed twice with the time between that makes the second a yes. */
const pressTwice = async (button) => {
  await button.fire('click');
  pause();
  await button.fire('click');
};
const ctxOf = (stood, who) => ({
  session: () => ({ handle: who.handle, role: who.role, owner: who.owner === true }),
  call: async (path, body = {}) => {
    const answer = await stood.staff(path, body, who.session);
    return answer.status === 200 ? { ok: true, data: answer.body } : { ok: false, error: answer.body?.error ?? 'server', status: answer.status };
  },
  go: () => {},
});
const seedCase = (stood) => {
  const at = nowS();
  stood.raw.prepare("INSERT INTO mod_cases (id, target, source, status, opened_at, updated_at, reports, credible, ai_state, discord_state, kind) VALUES ('case-1', ?, 'report', 'open', ?, ?, 1, 1, 'off', 'off', 'chat')").run(stood.troll.id, at - 300, at - 60);
  stood.raw.prepare("INSERT INTO mod_reports (case_id, reporter, reason, note, at, counted) VALUES ('case-1', ?, 'harassment', 'It went on.', ?, 1)").run(stood.sylvia.id, at - 200);
  stood.raw.prepare("INSERT INTO mod_case_lines (case_id, at, sub, name, tab, text) VALUES ('case-1', ?, ?, 'Troll', 'world', '<b>rude</b> words')").run(at - 250, stood.troll.id);
};

test('PANEL-VIEWS the queue lists a case, and its page mutes the account through the service\'s own act', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  seedCase(stood);
  const ctx = ctxOf(stood, stood.asy);
  const list = reportsView(ctx, {});
  await settle();
  const row = list.querySelector('tbody').children[0];
  assert.equal(row.querySelector('a').textContent, 'Troll');
  assert.equal(row.querySelector('a').getAttribute('href'), `#/case/${stood.troll.id}`);
  assert.match(list.querySelector('.said').textContent, /of 1 open/);

  const page = caseView(ctx, stood.troll.id);
  await settle();
  assert.equal(page.querySelector('.lines').children.length, 1);
  assert.equal(page.querySelector('.lines').querySelectorAll('b').length, 0, 'a chat line is text, never markup');
  assert.match(page.querySelector('.lines').textContent, /<b>rude<\/b> words/);
  assert.ok(press(page, 'Claim'));
  await press(page, 'Claim').fire('click');
  await settle();
  assert.ok(press(page, 'Release'), 'the claim is this member\'s');
  await press(page, 'Mute 30 min').fire('click');
  await settle();
  assert.ok(stood.raw.prepare('SELECT muted_until FROM players WHERE id = ?').get(stood.troll.id).muted_until > nowS());
  assert.equal(stood.raw.prepare("SELECT status FROM mod_cases WHERE id = 'case-1'").get().status, 'actioned');
  assert.match(page.textContent, /no open case/, 'the page is read again, and shows the record alone');
  assert.ok(press(page, 'Lift mute'));
  assert.deepEqual([...MUTE_MINUTES], [...LADDER_MIN], 'the buttons are the ladder\'s rungs');
  assert.deepEqual([minutesWord(30), minutesWord(1440), minutesWord(90), minutesWord(120)], ['30 min', '1 d', '90 min', '2 h']);
  assert.match(clickId(), /^[0-9a-f]{24}$/);
  assert.notEqual(clickId(), clickId());
});

test('PANEL-VIEWS one press is one act: a second press while the service is asked is not sent, and a press it had answered says so', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const real = ctxOf(stood, stood.asy);
  const sent = [];
  const ctx = { ...real, call: async (path, body) => (sent.push([path, body]), real.call(path, body)) };
  // a case page with no open case, reached from a player's card: nothing but the one-time id stands between two presses
  const page = caseView(ctx, stood.troll.id);
  await settle();
  const mute = press(page, 'Mute 30 min');
  await Promise.all([mute.fire('click'), mute.fire('click')]);
  await settle();
  const mutes = sent.filter(([path]) => path === '/v1/staff/mute');
  assert.equal(mutes.length, 1, 'the second press of a double-click is not sent');
  assert.equal(stood.raw.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = ? AND kind = 'mute'").get(stood.troll.id).n, 1);
  // the id is made again once an act is answered: the next press is a new act, not a repeat of the last
  await press(page, 'Mute 1 d').fire('click');
  await settle();
  const ids = sent.filter(([path]) => path === '/v1/staff/mute').map(([, body]) => body.click);
  assert.equal(new Set(ids).size, 2);
  assert.equal(stood.raw.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = ? AND kind = 'mute'").get(stood.troll.id).n, 2);
  // a press the service had already answered is said as nothing done, never as done
  const stale = caseView({ ...real, call: async (path, body) => (path === '/v1/staff/mute' ? { ok: true, data: { ok: true, repeat: true, target: body.target } } : real.call(path, body)) }, stood.troll.id);
  await settle();
  await press(stale, 'Mute 30 min').fire('click');
  await settle();
  assert.equal(stale.querySelector('.said').textContent, NOTHING_DONE);
});

test('PANEL-VIEWS a tool makes its own one-time id, new for every act, and nobody types one', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const sent = [];
  let repeat = false;
  const ctx = { ...ctxOf(stood, stood.asy), call: async (path, body) => (sent.push(body), { ok: true, data: repeat ? { ok: true, repeat: true } : { ok: true } }) };
  const tool = toolView(ctx, '/v1/staff/mute', { target: stood.troll.id, minutes: '30', click: 'typed-in-the-address' });
  const names = tool.querySelectorAll('[name]').map((field) => field.getAttribute('name'));
  assert.equal(names.includes('click'), false, 'the id is no field of the form');
  const fieldOf = (name) => tool.querySelectorAll('[name]').find((field) => field.getAttribute('name') === name);
  assert.deepEqual([fieldOf('target').value, fieldOf('minutes').value], [stood.troll.id, ''], 'the address fills the player, and no other field');
  fieldOf('minutes').value = '30';
  const run = async () => {
    const button = tool.querySelectorAll('button').find((each) => each.getAttribute('type') === 'submit') ?? tool.querySelector('button');
    if (button.getAttribute('type') === 'submit') await tool.querySelector('form').fire('submit');
    else {
      await button.fire('click');
      pause();
      await button.fire('click');
    }
    await settle(2);
  };
  await run();
  tool.querySelectorAll('[name]').find((field) => field.getAttribute('name') === 'target').value = stood.sylvia.id;
  await run();
  assert.equal(sent.length, 2);
  assert.match(sent[0].click, /^[0-9a-f]{24}$/);
  assert.notEqual(sent[0].click, sent[1].click, 'the same act again, on another player, is a new press to the service');
  assert.deepEqual([sent[0].target, sent[1].target], [stood.troll.id, stood.sylvia.id]);
  assert.equal(tool.querySelector('.said').textContent, 'Done.');
  repeat = true;
  await run();
  assert.equal(tool.querySelector('.said').textContent, NOTHING_DONE);
});

test('PANEL-VIEWS an appeal is granted from its card, after a second press', async (t) => {
  const stood = await standStaff({ APPEALS: 'on' });
  t.after(stood.restore);
  stood.raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE id = ?').run(nowS() + 3600, 'spam', stood.sylvia.id);
  stood.raw.prepare("INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, at) VALUES (?, 'ban', ?, 'spam', 'x', 'X', ?)").run(stood.sylvia.id, nowS() + 3600, nowS());
  await stood.call('/v1/account/appeal', { text: 'Please look at this again, I did nothing wrong here.' }, stood.sylvia.secret);
  const view = appealsView(ctxOf(stood, stood.tab), {});
  await settle();
  assert.equal(view.querySelector('.quote').textContent, 'Please look at this again, I did nothing wrong here.');
  const grant = press(view, 'Grant');
  await grant.fire('click');
  assert.ok(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.sylvia.id).banned_until > 0, 'one press lifts nothing');
  assert.equal(grant.textContent, 'Press again to confirm');
  await grant.fire('click');
  await settle();
  assert.ok(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.sylvia.id).banned_until > 0, 'the second press of a double-click is no yes');
  pause();
  await grant.fire('click');
  await settle();
  assert.equal(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.sylvia.id).banned_until, null);
  assert.match(view.textContent, /No appeals are waiting/);
  const told = view.querySelector('[role="status"]');
  assert.deepEqual([told.textContent, told.className], ['Granted for Sylvia. The ban is lifted.', 'said good'], 'the top of the view says what was done, and for whom');
  assert.equal(outcomeText({ name: 'Troll', kind: 'mute' }, false, false), 'Upheld for Troll.');
});

test('PANEL-VIEWS the tools are the catalogue\'s, by role, and a tool is its form and its answer', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const moderator = toolsView(ctxOf(stood, stood.asy));
  const owner = toolsView(ctxOf(stood, { ...stood.chief, handle: 'SirMcMobdon', owner: true }));
  const count = (view) => view.querySelectorAll('.tools a').length;
  assert.ok(count(moderator) > 30 && count(owner) > count(moderator), `${count(moderator)} and ${count(owner)}`);
  assert.equal(moderator.querySelectorAll('a').some((link) => link.getAttribute('href') === '#/tool/v1/staff/players'), false);
  assert.equal(moderator.querySelectorAll('a').some((link) => link.getAttribute('href') === '#/tool/v1/staff/login'), false, 'signing in is no tool');

  const refused = toolView(ctxOf(stood, stood.asy), '/v1/staff/players', {});
  assert.equal(refused.textContent, 'Only an Admin can do that.');
  assert.equal(toolView(ctxOf(stood, stood.asy), '/v1/staff/nope', {}).textContent, 'There is no such tool.');

  const read = toolView(ctxOf(stood, stood.asy), '/v1/staff/strikes', { target: stood.troll.id }, true);
  await settle();
  assert.equal(read.querySelector('input').value, stood.troll.id, 'the address fills the field');
  assert.match(read.querySelector('.facts').textContent, /Troll/, 'a read the panel\'s own link led to, its fields filled, is asked at once');
  const idle = toolView(ctxOf(stood, stood.asy), '/v1/staff/strikes', {});
  await settle();
  assert.equal(idle.querySelector('.facts'), null, 'one that needs a player waits for one');
  const form = idle.querySelector('form');
  form.querySelector('input').value = 'not an id';
  await form.fire('submit');
  await settle();
  assert.equal(idle.querySelector('.said').textContent, 'target is an account id, 24 characters.');
});

test('PANEL-VIEWS a player\'s card: the summary, the record, and each tab of the profile', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const ctx = ctxOf(stood, { ...stood.chief, handle: 'SirMcMobdon', role: 'admin', owner: true });
  const found = playersView(ctx, { q: 'tro' }, true);
  await settle();
  assert.equal(found.querySelector('tbody').querySelector('a').getAttribute('href'), `#/player/${stood.troll.id}`);
  const card = playerView(ctx, stood.troll.id);
  await settle(10);
  assert.equal(card.querySelector('h1').textContent.trim(), 'Troll');
  const tabs = card.querySelectorAll('button').filter((button) => button.getAttribute('data-tab'));
  assert.deepEqual(tabs.map((button) => button.getAttribute('data-tab')), [...PROFILE_TABS]);
  assert.equal(tabs[0].getAttribute('aria-pressed'), 'true');
  await tabs[7].fire('click');
  await settle();
  assert.equal(tabs[7].getAttribute('aria-pressed'), 'true');
  assert.ok(card.querySelectorAll('a').some((link) => link.getAttribute('href') === `#/tool/v1/staff/message?target=${stood.troll.id}`));
  assert.equal(playerView(ctx, 'short').textContent, 'That is not an account id.');
});

test('PANEL-VIEWS an answer is drawn by its shape: facts, tables, moments and links', () => {
  assert.equal(isMoment('openedAt', 1_800_000_000), true);
  assert.equal(isMoment('until', 1_800_000_000), true);
  assert.equal(isMoment('count', 1_800_000_000), false);
  assert.equal(isMoment('at', 12), false);
  for (const key of ['asOf', 'lastUsed', 'lastSeen']) assert.equal(valueNode(key, 1_800_000_000).textContent, when(1_800_000_000), `${key} is drawn as a time`);
  assert.equal(isMoment('used', 1_800_000_000), false);
  assert.equal(labelOf('lastSeen'), 'last seen');
  assert.equal(labelOf('banned_until'), 'banned until');
  assert.deepEqual(columnsOf([{ a: 1 }, { b: 2, a: 3 }]), ['a', 'b']);
  const id = 'a'.repeat(24);
  assert.equal(valueNode('target', id).getAttribute('href'), `#/player/${id}`);
  assert.equal(valueNode('note', id).textContent, id, 'an id under another key is text');
  assert.equal(valueNode('ok', true).textContent, 'yes');
  assert.equal(valueNode('reason', '<i>x</i>').textContent, '<i>x</i>');
  const node = answerNode({ total: 2, cases: [{ id: 'c1', target: id }, { id: 'c2', target: id }], next: null });
  assert.equal(node.querySelector('h3').textContent, 'cases (2)');
  assert.equal(node.querySelectorAll('tbody tr').length, 2);
  assert.equal(node.querySelector('.facts').children.length, 4);
  assert.equal(tableNode([{ id: 'x' }], { open: (row) => `#/case/${row.id}` }).querySelector('a').getAttribute('href'), '#/case/x');
  assert.equal(recordNode({ strikes: 3, next: 'ban', history: [] }).textContent.includes('a ban'), true);
  assert.equal(when(0), '');
  assert.equal(when(253402300799), 'never');
  assert.equal(ago(100, 100 + 7200), '2 h ago');
  let acted = 0;
  const button = sureButton('Ban', () => { acted += 1; });
  button.dispatch('click');
  button.dispatch('click');
  assert.deepEqual([acted, button.textContent], [0, 'Press again to confirm'], 'a double-click is one press');
  pause();
  button.dispatch('click');
  assert.deepEqual([acted, button.textContent], [1, 'Ban']);
  button.dispatch('click');
  pause(SURE_FOR_MS + 1);
  button.dispatch('click');
  assert.equal(acted, 1, 'a first press is forgotten after a few seconds: the next is a first press again');
  assert.ok(make('p', { class: 'x', hidden: true }, 'a', null, 5).hidden);
});

test('PANEL-VIEWS the map asks for a game sign-in, then draws the marks its link hands it', async (t) => {
  const signedOut = mapView({ storage: memoryStorage(), go: () => {}, hide: async () => true }).node;
  assert.equal(signedOut.querySelector('.said').textContent, MAP_STATES.loading, 'the map\'s own code is read when the map is opened');
  await until(() => signedOut.querySelector('.said').textContent !== MAP_STATES.loading);
  assert.equal(signedOut.querySelector('.said').textContent.startsWith('Sign in to the game'), true);
  assert.deepEqual(boxOf([]), { x: 0, y: 0, w: 24, h: 24 });
  const box = boxOf([{ px: 100, py: 200 }, { px: 160, py: 210 }]);
  assert.deepEqual([box.w, box.h, box.x, box.y], [66, 24, 97, 193]);
  assert.ok(MAP_STATES.hide.includes('Hide me'));

  const sessions = [];
  class Link {
    constructor(options) {
      this.options = options;
      this.status = 'open';
      sessions.push(this);
    }
    join(room) { this.room = room; }
    leave() { this.left = true; }
    tick() {}
  }
  const storage = memoryStorage({ [GAME_SESSION_KEY]: JSON.stringify({ id: 'p1', name: 'Staff', kind: 'linked', sessionId: 's', secret: 'x'.repeat(43) }) });
  const went = [];
  const view = mapView({ storage, go: (hash) => went.push(hash), hide: async () => true, Session: Link });
  // the view ticks its link on a timer of its own until it is left: a pin that fails must still let go of it
  t.after(() => view.leave());
  await until(() => view.node.querySelector('select'));
  const pick = view.node.querySelector('select');
  assert.ok(pick.children.length > 40, 'every region of the map');
  pick.value = '5';
  pick.dispatch('change');
  assert.equal(sessions.length, 1);
  assert.match(sessions[0].room, /./);
  sessions[0].onTravellerRoom([{ id: 'peer1', sub: 'a'.repeat(24), name: 'Troll', p: { px: 120, py: 300, fx: 0, fy: 0, m: 0, tv: 1 } }]);
  await new Promise((go) => setTimeout(go, 400));
  const dots = view.node.querySelectorAll('circle');
  assert.equal(dots.length, 1);
  assert.equal(dots[0].getAttribute('class'), 'road');
  dots[0].dispatch('click');
  assert.deepEqual(went, [`#/player/${'a'.repeat(24)}`]);
  // the link goes to the game's relay, and the page's own policy lets it: both are read from what the map was given
  assert.equal(sessions[0].options.url, DEFAULT_SERVER);
  const allowed = readFileSync(new URL('../../staff/index.html', import.meta.url), 'utf8').match(/connect-src ([^;"]*)/)[1].split(' ');
  assert.ok(allowed.includes(sessions[0].options.url), `connect-src names ${sessions[0].options.url}`);
  // a link that fails says so in words, never as the state's own name
  sessions[0].status = 'error';
  sessions[0].onTravellerLeft('peer1');
  await until(() => view.node.querySelector('.said').textContent === MAP_STATES.error);
  for (const state of ['off', 'hide', 'open', 'connecting', 'closed', 'error']) assert.equal(typeof MAP_STATES[state], 'string', state);
  view.leave();
  assert.equal(sessions[0].left, true, 'leaving the view closes the link');
  // a view left before its code arrived opens no link
  const early = mapView({ storage, go: () => {}, hide: async () => true, Session: Link });
  early.leave();
  await settle();
  assert.equal(sessions.length, 1);
  // The map's code does not arrive. A browser keeps a module that failed as failed while the page stands, so the
  // view says to load the page again, and its button does.
  let reloads = 0;
  const lost = async () => {
    throw new TypeError('Failed to fetch dynamically imported module');
  };
  const failed = mapView({ storage, go: () => {}, hide: async () => true, Session: Link, parts: lost, reload: () => {
    reloads += 1;
  } });
  await until(() => failed.node.querySelector('.said').textContent !== MAP_STATES.loading);
  assert.deepEqual([failed.node.querySelector('.said').textContent, failed.node.querySelector('.said').className], ['The map could not be loaded. Reload the page.', 'said bad']);
  assert.equal(MAP_STATES.failed, 'The map could not be loaded. Reload the page.');
  assert.equal(failed.node.querySelector('select'), null);
  await press(failed.node, 'Reload the page').fire('click');
  assert.equal(reloads, 1, 'the button loads the page again');
  failed.leave();
  assert.equal(sessions.length, 1, 'and no link was opened');
});

test('PANEL-VIEWS the eyes follow once the game\'s hook answers, on the version the panel knows, and speak to their own game pages alone', async (t) => {
  assert.equal(HOOK_VERSION, STAFF_HOOK_VERSION);
  const pages = pagesFake();
  const panelPage = pages.page();
  const game = pages.page({ search: '?staff=1', parent: panelPage });
  const origin = game.self.location.origin;
  const bridge = createPanelBridge({ call: async () => ({ ok: true, data: { hidden: false } }), win: panelPage.self });
  // a tab the staff member plays in, opened from the panel before this view: it is no part of the eyes
  const playing = bridge.open('../play/?staff=1');
  const own = panelPage.opened[0];
  startStaffBridge(own.self);
  const target = 'b'.repeat(24);
  t.mock.timers.enable({ apis: ['setInterval'] });
  const view = eyesView({ bridge, hide: async () => true, hidden: async () => false }, { sub: target }, true);
  t.after(() => view.leave());
  const frame = view.node.querySelector('iframe');
  assert.equal(frame.getAttribute('src'), '../play/?staff=1');
  frame.contentWindow = pages.view(game, panelPage);
  const stopGame = startStaffBridge(game.self);
  await pages.settle();
  assert.deepEqual(game.spoken.at(-1), { dfoStaff: 'hook?' }, 'a game page that arrives is asked for its hook');
  game.self.postMessage({ dfoStaff: 'hook', v: STAFF_HOOK_VERSION }, origin);
  await pages.settle();
  assert.deepEqual(game.spoken.at(-1), { dfoStaff: 'follow', sub: target });
  assert.match(view.node.querySelector('.said').textContent, /^Following/);
  assert.deepEqual(own.spoken, [], 'the tab they play in is told to follow nobody');
  game.self.postMessage({ dfoStaff: 'hook', v: 99 }, origin);
  await pages.settle();
  assert.match(view.node.querySelector('.said').textContent, /version 99/);
  const asks = () => game.spoken.filter((word) => word.dfoStaff === 'hook?').length;
  game.self.postMessage({ dfoStaff: 'hook', v: STAFF_HOOK_VERSION }, origin);
  await pages.settle();
  const answered = asks();
  t.mock.timers.tick(HOOK_ASK_MS);
  await pages.settle();
  assert.equal(asks(), answered, 'a page whose hook answered is asked no more');
  // The game page loads again (a return to the title menu). Its bridge is back at once and its hook only when its
  // world is up, so the first ask goes unanswered: the page is asked until it answers, and told whom to follow again.
  stopGame();
  startStaffBridge(game.self);
  await pages.settle();
  const asked = asks();
  t.mock.timers.tick(HOOK_ASK_MS);
  await pages.settle();
  assert.equal(asks(), asked + 1, 'a page that loaded again is asked for its hook until it answers');
  game.self.postMessage({ dfoStaff: 'hook', v: STAFF_HOOK_VERSION }, origin);
  await pages.settle();
  assert.deepEqual(game.spoken.at(-1), { dfoStaff: 'follow', sub: target }, 'and the follow is sent again');
  t.mock.timers.tick(HOOK_ASK_MS);
  await pages.settle();
  assert.equal(asks(), asked + 1, 'a page that answered is asked no more');
  // a tab opened from the view is one of its own
  await press(view.node, 'Open the game in a tab').fire('click');
  const extra = panelPage.opened[1];
  startStaffBridge(extra.self);
  await pages.settle();
  assert.deepEqual(extra.spoken.at(-1), { dfoStaff: 'hook?' });
  view.leave();
  await pages.settle();
  assert.deepEqual([game.spoken.at(-1), extra.spoken.at(-1)], [{ dfoStaff: 'unlock' }, { dfoStaff: 'unlock' }], 'leaving lets go');
  assert.deepEqual(own.spoken, []);
  assert.equal(bridge.tabs().includes(playing), true);
  bridge.close();
  assert.equal(eyesView({ bridge: null, hide: async () => true, hidden: async () => null }, {}).node.querySelector('.said').textContent.includes('no channel'), true);
});

test('PANEL-VIEWS an address from outside the panel fills a tool\'s player and nothing else, and asks nothing until a press', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const real = ctxOf(stood, stood.asy);
  const sent = [];
  const ctx = { ...real, call: async (path, body) => {
    sent.push([path, body]);
    return real.call(path, body);
  } };
  const valuesOf = (tool) => Object.fromEntries(tool.querySelectorAll('[name]').map((field) => [field.getAttribute('name'), field.value]));
  // a read whose player the address names: the form is filled and waits
  const read = toolView(ctx, '/v1/staff/strikes', { target: stood.troll.id });
  await settle();
  assert.deepEqual([sent, valuesOf(read).target, read.querySelector('.said').textContent], [[], stood.troll.id, 'Press Read to ask.']);
  await read.querySelector('form').fire('submit');
  await settle();
  assert.match(read.querySelector('.facts').textContent, /Troll/, 'the press asks');
  // an act: the words a player would read are never taken from the address, and it asks twice
  const message = toolView(ctx, '/v1/staff/message', { target: stood.sylvia.id, text: 'Your account is at risk. Sign in at example.invalid' });
  assert.deepEqual(valuesOf(message), { target: stood.sylvia.id, text: '' });
  const admin = ctxOf(stood, { ...stood.chief, handle: 'SirMcMobdon', owner: true });
  const notice = toolView(admin, '/v1/staff/notice', { subject: 'Free Aurum', body: 'Claim it before midnight.', days: '14' });
  assert.deepEqual(valuesOf(notice), { subject: '', body: '', days: '' });
  for (const tool of [message, notice]) {
    assert.deepEqual(tool.querySelectorAll('button').map((button) => button.getAttribute('type')), ['button'], 'no button a key in a field would press');
    await tool.querySelector('form').fire('submit');
  }
  // a target that is no account id is not put in the form
  assert.equal(valuesOf(toolView(ctx, '/v1/staff/strikes', { target: 'not an id' })).target, '');
  await settle();
  assert.equal(sent.length, 1, 'nothing but the one pressed read was asked');
  assert.equal(stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_messages').get().n, 0);
});

test('PANEL-VIEWS a key held down on a button that asks twice is one press', () => {
  let acted = 0;
  const button = sureButton('Ban 1 d', () => {
    acted += 1;
  });
  // a browser turns a key going down on a button into a press unless the page stops it, and a held key goes down again
  // and again
  const keyDown = (repeat) => {
    let stopped = false;
    button.dispatch('keydown', { key: 'Enter', repeat, preventDefault: () => {
      stopped = true;
    } });
    if (!stopped) button.dispatch('click');
  };
  keyDown(false);
  for (let i = 0; i < 12; i++) {
    pause(60);
    keyDown(true);
  }
  assert.deepEqual([acted, button.textContent], [0, 'Press again to confirm'], 'the key still held never confirms');
  pause();
  keyDown(false);
  assert.equal(acted, 1, 'the key let go and pressed again does');
});

test('PANEL-VIEWS the appeals are read a page at a time, the longest wait first', async (t) => {
  const stood = await standStaff({ APPEALS: 'on' });
  t.after(stood.restore);
  const extra = 5;
  for (let i = 0; i < APPEALS_PAGE + extra; i++) {
    const who = await stood.registered(`Appellant${i}`);
    stood.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowS() + 86400, who.id);
    stood.raw.prepare("INSERT INTO appeals (id, player_id, kind, action_id, text, created_at) VALUES (?, ?, 'ban', NULL, 'Please look at this again, I did nothing wrong.', ?)").run(`ap-${i}`, who.id, nowS() - 3600 * (APPEALS_PAGE + extra - i));
  }
  const real = ctxOf(stood, stood.tab);
  const sent = [];
  const view = appealsView({ ...real, call: async (path, body) => {
    sent.push(body);
    return real.call(path, body);
  } }, {});
  await settle();
  const names = () => view.querySelectorAll('.card').map((card) => card.querySelector('a').textContent);
  assert.equal(names().length, APPEALS_PAGE);
  assert.deepEqual(names().slice(0, 2), ['Appellant0', 'Appellant1'], 'the service lists the one that waited longest first, so the first page holds it');
  await press(view, 'More').fire('click');
  await settle();
  assert.deepEqual(sent[0], { all: false });
  assert.deepEqual([sent.length, sent[1].all, sent[1].from.open, sent[1].from.id], [2, false, true, `ap-${APPEALS_PAGE - 1}`], 'the second page is asked for after the last appeal of the first');
  assert.equal(names().length, APPEALS_PAGE + extra, 'each appeal once');
  assert.deepEqual(names().slice(0, 2), ['Appellant0', 'Appellant1'], 'the oldest of them all leads once it is read');
  assert.equal(press(view, 'More'), undefined, 'the last page offers no more');
});

test('PANEL-VIEWS an appeal answered between two pages leaves none unread: the list is read again from its start', async (t) => {
  const stood = await standStaff({ APPEALS: 'on' });
  t.after(stood.restore);
  const extra = 5;
  for (let i = 0; i < APPEALS_PAGE + extra; i++) {
    const who = await stood.registered(`Appellant${i}`);
    stood.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowS() + 86400, who.id);
    stood.raw.prepare("INSERT INTO appeals (id, player_id, kind, action_id, text, created_at) VALUES (?, ?, 'ban', NULL, 'Please look at this again, I did nothing wrong.', ?)").run(`ap-${i}`, who.id, nowS() - 3600 * (APPEALS_PAGE + extra - i));
  }
  const waiting = () => stood.raw.prepare("SELECT p.handle FROM appeals a JOIN players p ON p.id = a.player_id WHERE a.status = 'open' ORDER BY a.created_at").all().map((row) => row.handle);
  const real = ctxOf(stood, stood.tab);
  const sent = [];
  const view = appealsView({ ...real, call: async (path, body) => {
    sent.push(body);
    return real.call(path, body);
  } }, {});
  await settle();
  const names = () => view.querySelectorAll('.card').map((card) => card.querySelector('a').textContent);
  assert.equal(names().length, APPEALS_PAGE);
  // another member upholds one of the first page while this one reads it, and a new appeal is sent: the count that
  // waits is what it was. The next page starts after the last appeal read, so none is passed over; the answered one
  // is still held as waiting, which the count shows, and the list is read again
  assert.equal((await stood.staff('/v1/staff/appeal/answer', { id: 'ap-3', grant: false }, stood.asy.session)).status, 200);
  const late = await stood.registered('Latecomer');
  stood.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowS() + 86400, late.id);
  stood.raw.prepare("INSERT INTO appeals (id, player_id, kind, action_id, text, created_at) VALUES ('ap-late', ?, 'ban', NULL, 'Please look at this again, I did nothing wrong.', ?)").run(late.id, nowS());
  await press(view, 'More').fire('click');
  await settle(12);
  assert.deepEqual(names(), waiting(), 'every appeal that waits is on the page, and the answered one is gone');
  assert.equal(names().length, APPEALS_PAGE + extra);
  assert.equal(names().includes(`Appellant${APPEALS_PAGE}`), true, 'the first appeal of the second page was not passed over');
  assert.equal(names().includes('Latecomer'), true);
  assert.equal(new Set(names()).size, names().length, 'each once');
  assert.deepEqual(sent.map((body) => [body.all, body.from?.id ?? null, body.from?.open ?? null]), [[false, null, null], [false, `ap-${APPEALS_PAGE - 1}`, true], [false, null, null], [false, `ap-${APPEALS_PAGE}`, true]],
    'the two pages, each after the last appeal read, then the two again from the start');
  assert.equal(press(view, 'More'), undefined);

  // the rule the view reads by: the count that waits is the same on every page, and is the count of waiting cards
  const open = (count) => Array.from({ length: count }, (_, i) => ({ id: `a${i}`, status: 'open' }));
  assert.equal(listStands(open(29), [30, 29]), false, 'the count changed between two pages');
  assert.equal(listStands(open(30), [30, 29]), false, 'whatever number of cards is held');
  assert.equal(listStands(open(29), [30, 30]), false, 'a row came twice and was kept once, so one is missing');
  assert.equal(listStands([...open(30), { id: 'x', status: 'upheld' }], [30, 30]), true);
  assert.equal(listStands(open(3), []), true);
  assert.equal(listStands(open(3), [undefined]), true, 'a service that says no count is taken at its word');
});

test('PANEL-VIEWS an appeal the service lists twice is shown once, and a list that never settles is read a bounded number of times', async () => {
  const row = (id, status = 'open') => ({ id, player: 'p'.repeat(24), name: id, kind: 'ban', status, text: 'Please look again.', createdAt: nowS() - 600, sanction: null, mine: false, answeredAt: nowS() - 60, answeredBy: 'Staff', answer: null });
  // "Answered too": the service names the next page however it likes, and the view hands that back as it came. A
  // row that comes on two pages is one card
  const pages = { 0: { appeals: [row('w1'), row('w2'), row('a1', 'upheld')], next: 3, total: 2 }, 3: { appeals: [row('a1', 'upheld'), row('a2', 'granted')], next: null, total: 2 } };
  const sent = [];
  const view = appealsView({ call: async (_path, body) => {
    sent.push(body.from ?? 0);
    return { ok: true, data: pages[body.from ?? 0] };
  } }, { all: '1' });
  await settle(2);
  await press(view, 'More').fire('click');
  await settle(2);
  const ids = () => view.querySelectorAll('.card').map((card) => card.getAttribute('data-appeal'));
  assert.deepEqual(ids(), ['w1', 'w2', 'a1', 'a2'], 'the repeated row is one card');
  assert.deepEqual(sent, [0, 3], 'and a list that stands is not read again');

  // a service whose list moves under every read: the view stops after its tries, and still shows each appeal once
  let reads = 0;
  const moving = appealsView({ call: async (_path, body) => {
    reads += 1;
    return { ok: true, data: body.from ? { appeals: [row('w2'), row('w3')], next: null, total: 3 + reads } : { appeals: [row('w1'), row('w2')], next: 2, total: 3 + reads } };
  } }, {});
  await settle(2);
  await press(moving, 'More').fire('click');
  await settle(4);
  assert.equal(reads, 2 + 2 * REREADS_MAX, 'the two pages, then the whole list as often as the view tries');
  assert.deepEqual(moving.querySelectorAll('.card').map((card) => card.getAttribute('data-appeal')), ['w1', 'w2', 'w3']);
});

test('PANEL-VIEWS a grant that lifted nothing says so, and its card says what the appeal was about and what stands', async (t) => {
  const stood = await standStaff({ APPEALS: 'on' });
  t.after(stood.restore);
  const ban = (reason, until) => {
    stood.raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ? WHERE id = ?').run(until, reason, stood.sylvia.id);
    stood.raw.prepare("INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, at) VALUES (?, 'ban', ?, ?, 'x', 'X', ?)").run(stood.sylvia.id, until, reason, nowS());
  };
  ban('spam', nowS() + 3600);
  await stood.call('/v1/account/appeal', { text: 'Please look at this again, I did nothing wrong here.' }, stood.sylvia.secret);
  // a newer ban is laid over the one appealed, while the appeal waits
  ban('threats', nowS() + 30 * 86400);
  // others wait too, sent later: this appeal is the first card until it is answered, and the last one after
  for (let i = 0; i < 3; i++) {
    const who = await stood.registered(`Waiting${i}`);
    stood.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(nowS() + 86400, who.id);
    stood.raw.prepare("INSERT INTO appeals (id, player_id, kind, action_id, text, created_at) VALUES (?, ?, 'ban', NULL, 'Please look at this again, I did nothing wrong.', ?)").run(`ap-${i}`, who.id, nowS() + 60 + i);
  }
  const view = appealsView(ctxOf(stood, stood.tab), {});
  await settle();
  assert.equal(view.querySelector('.card').querySelector('a').textContent, 'Sylvia');
  assert.match(view.querySelector('.about').textContent, /^About the ban that stood when it was sent, .*\. Stands now: a ban until .* \(threats\)\.$/);
  const told = view.querySelector('[role="status"]');
  assert.equal(told.textContent, '', 'nothing is said before an answer');
  let shown = 0;
  told.scrollIntoView = () => {
    shown += 1;
  };
  await pressTwice(press(view, 'Grant'));
  await settle();
  assert.ok(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.sylvia.id).banned_until > nowS(), 'the newer ban stands');
  assert.equal(stood.raw.prepare("SELECT status FROM appeals WHERE player_id = ?").get(stood.sylvia.id).status, 'granted');
  // the top of the view says it, with the player's name, and is brought into sight: the card itself sorts last
  assert.deepEqual([told.textContent, told.className, shown], ['Granted for Sylvia. Nothing was lifted: a newer sanction stands.', 'said bad', 1]);
  assert.equal(view.children.indexOf(told), 1, 'right under the heading, above every card');
  const cards = view.querySelectorAll('.card');
  assert.deepEqual([cards.length, cards.at(-1).querySelector('a').textContent, cards[0].querySelector('a').textContent], [4, 'Sylvia', 'Waiting0']);
  const card = cards.at(-1);
  assert.ok(card, 'the card stays on the page');
  assert.equal(card.querySelector('.said').textContent, NOTHING_LIFTED);
  assert.equal(card.querySelector('.chip').textContent, 'granted');
  assert.match(card.querySelector('.about').textContent, /Stands now: a ban until .* \(threats\)\./);
  assert.equal(press(card, 'Grant'), undefined, 'it is answered: nothing is left to press but the record');
  assert.ok(card.querySelectorAll('a').some((link) => link.getAttribute('href') === `#/case/${stood.sylvia.id}`));
});

test('PANEL-VIEWS an address from outside fills the Players box and waits for a press; the panel\'s own link searches at once', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const real = ctxOf(stood, { ...stood.chief, handle: 'SirMcMobdon', role: 'admin', owner: true });
  const sent = [];
  const went = [];
  const ctx = { ...real, go: (hash) => went.push(hash), call: async (path, body) => {
    sent.push([path, body]);
    return real.call(path, body);
  } };
  // a name in an address nobody of the panel made: shown in the box, and not asked for
  const outside = playersView(ctx, { q: 'tro' });
  await settle();
  assert.deepEqual([outside.querySelector('input').value, sent, outside.querySelector('.said').textContent], ['tro', [], 'Press Find to ask.']);
  assert.equal(outside.querySelector('tbody'), null);
  await outside.querySelector('form').fire('submit');
  await settle();
  assert.deepEqual(sent, [['/v1/staff/players', { q: 'tro' }]], 'the press asks');
  assert.equal(outside.querySelector('tbody').querySelector('a').getAttribute('href'), `#/player/${stood.troll.id}`);
  // an account id in such an address opens no card by itself
  const named = playersView(ctx, { q: stood.troll.id });
  await settle();
  assert.deepEqual([named.querySelector('input').value, went], [stood.troll.id, []]);
  await named.querySelector('form').fire('submit');
  assert.deepEqual(went, [`#/player/${stood.troll.id}`], 'the press does');
  // the panel's own link acts at once, on a name and on an id
  sent.length = 0;
  went.length = 0;
  const own = playersView(ctx, { q: 'tro' }, true);
  await settle();
  assert.deepEqual(sent, [['/v1/staff/players', { q: 'tro' }]]);
  assert.ok(own.querySelector('tbody'));
  playersView(ctx, { q: stood.troll.id }, true);
  await settle();
  assert.deepEqual(went, [`#/player/${stood.troll.id}`]);
  // no name in the address: nothing is said and nothing asked
  sent.length = 0;
  assert.equal(playersView(ctx, {}).querySelector('.said').textContent, '');
  assert.deepEqual(sent, []);
});

test('PANEL-VIEWS a Moderator\'s player card asks for nothing an Admin alone may read', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const real = ctxOf(stood, stood.asy);
  const sent = [];
  const refusedBefore = stood.audits('refused').length;
  const card = playerView({ ...real, call: async (path, body) => {
    sent.push(path);
    return real.call(path, body);
  } }, stood.troll.id);
  await settle(10);
  assert.deepEqual(sent.sort(), ['/v1/staff/notes', '/v1/staff/strikes']);
  assert.equal(stood.audits('refused').length, refusedBefore, 'an ordinary click is not written down as refused');
  assert.equal(card.querySelector('h1').textContent.trim(), 'Troll');
  assert.match(card.textContent, /The profile is for Admins\./);
});

test('PANEL-VIEWS a tool\'s form sends each field as the route takes it, and pages a list that names no next page', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const chief = ctxOf(stood, { ...stood.chief, handle: 'SirMcMobdon', owner: true });
  const sent = [];
  const ctx = { ...chief, call: async (path, body) => {
    sent.push(body);
    return chief.call(path, body);
  } };
  const fieldOf = (tool, name) => tool.querySelectorAll('[name]').find((field) => field.getAttribute('name') === name);
  // a choice of numbers goes as a number
  const home = toolView(ctx, '/v1/staff/home', {});
  fieldOf(home, 'n').value = '10';
  await home.querySelector('form').fire('submit');
  await settle();
  assert.deepEqual(sent.at(-1), { n: 10 });
  assert.equal(home.querySelector('.said').textContent, '', 'and the service takes it');
  // an optional switch is left out, true or false
  const hide = toolView(ctx, '/v1/staff/hide', {});
  const on = fieldOf(hide, 'on');
  assert.deepEqual([on.tagName, on.children.map((option) => option.value)], ['SELECT', ['', 'true', 'false']]);
  for (const [picked, body] of [['', {}], ['true', { on: true }], ['false', { on: false }]]) {
    on.value = picked;
    await hide.querySelector('form').fire('submit');
    await settle(2);
    assert.deepEqual(sent.at(-1), body);
  }
  assert.equal(stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_audit WHERE act LIKE ?').get('hide%').n > 0, true);
  // the audit log names no next page: the panel pages it by the last row's id while a page comes back full
  const audit = toolView(ctx, '/v1/staff/audit', {});
  fieldOf(audit, 'limit').value = '2';
  await audit.querySelector('form').fire('submit');
  await settle();
  const idsOf = () => audit.querySelectorAll('tbody tr').map((row) => Number(row.children[0].textContent.replace(/\D/g, '')));
  const first = idsOf();
  assert.equal(first.length, 2);
  await press(audit, 'Next page').fire('click');
  await settle();
  assert.deepEqual(sent.at(-1), { limit: 2, before: first[1] });
  assert.ok(idsOf().every((id) => id < first[1]), 'the next page is older rows');
  const tool = toolOf('/v1/staff/audit');
  const rows = (count) => ({ rows: Array.from({ length: count }, (_, i) => ({ id: 500 - i })) });
  assert.deepEqual(nextPage(tool, rows(STAFF_AUDIT_PAGE), {}), { before: 500 - STAFF_AUDIT_PAGE + 1 });
  assert.equal(nextPage(tool, rows(STAFF_AUDIT_PAGE - 1), {}), null, 'a page that is not full is the last');
  assert.equal(nextPage(tool, rows(3), { limit: 5 }), null);
  assert.deepEqual(nextPage(tool, rows(5), { limit: 5 }), { before: 496 });
  // a limit above what the route gives: the page that comes back is full at the route's own size
  assert.equal(tool.page, STAFF_AUDIT_PAGE);
  assert.deepEqual(nextPage(tool, rows(STAFF_AUDIT_PAGE), { limit: 500 }), { before: 500 - STAFF_AUDIT_PAGE + 1 });
  assert.equal(nextPage(tool, rows(STAFF_AUDIT_PAGE - 1), { limit: 500 }), null);
  assert.deepEqual(nextPage(toolOf('/v1/staff/cases'), { cases: [], next: 25 }, {}), { from: 25 });
  assert.deepEqual(nextPage(toolOf('/v1/staff/messages'), { messages: [], next: 7 }, {}), { before: 7 });
  assert.equal(nextPage(toolOf('/v1/staff/cases'), { cases: [], next: null }, {}), null);
});

test('PANEL-VIEWS an address from outside names the player to watch, and the follow waits for a press', async (t) => {
  const pages = pagesFake();
  const panelPage = pages.page();
  const game = pages.page({ search: '?staff=1', parent: panelPage });
  const origin = game.self.location.origin;
  const bridge = createPanelBridge({ call: async () => ({ ok: true, data: { hidden: false } }), win: panelPage.self });
  const target = 'c'.repeat(24);
  const view = eyesView({ bridge, hide: async () => true, hidden: async () => false }, { sub: target });
  t.after(() => {
    view.leave();
    bridge.close();
  });
  view.node.querySelector('iframe').contentWindow = pages.view(game, panelPage);
  startStaffBridge(game.self);
  await pages.settle();
  game.self.postMessage({ dfoStaff: 'hook', v: STAFF_HOOK_VERSION }, origin);
  await pages.settle();
  assert.equal(view.node.querySelector('input').value, target, 'the player is shown');
  assert.equal(game.spoken.some((word) => word.dfoStaff === 'follow'), false, 'and nobody is followed for an address alone');
  assert.equal(view.node.querySelector('.said').textContent, 'The game is ready. Press Follow to watch this player.');
  await press(view.node, 'Follow').fire('click');
  await pages.settle();
  assert.deepEqual(game.spoken.at(-1), { dfoStaff: 'follow', sub: target });
});

test('PANEL-VIEWS enrolling again is offered after a refusal that may mean the key, and after no other', async () => {
  assert.deepEqual([...ENROL_AGAIN_AFTER], ['staff-key', 'staff-login']);
  const { deviceKey } = await import('../../staff/app/panelKey.js');
  const { REFUSALS } = await import('../../staff/app/panelApi.js');
  /** A sign-in view on a browser enrolled for Asynian, over a service that refuses with `error`. */
  const viewOn = async (error, status) => {
    const store = memoryKeyStore();
    const key = deviceKey('asynian', { store, subtle: globalThis.crypto.subtle });
    await key.markEnrolled(0, await key.make());
    const asked = [];
    const view = signInView({ api: { open: async (form) => {
      asked.push(form.invite ? 'enroll' : 'login');
      return { ok: false, error, status };
    } }, store, subtle: globalThis.crypto.subtle }, () => {});
    const fieldOf = (name) => view.querySelectorAll('[name]').find((field) => field.getAttribute('name') === name);
    const submit = async (handle = 'Asynian') => {
      fieldOf('handle').value = handle;
      fieldOf('password').value = 'a password';
      await view.querySelector('form').fire('submit');
      return [!press(view, 'Enrol this browser again').hidden, view.querySelector('.said').textContent];
    };
    return { view, fieldOf, submit, asked, inviteShown: () => !fieldOf('invite').parentNode.parentNode.hidden };
  };
  const offered = async (error, status) => (await viewOn(error, status)).submit();
  assert.deepEqual(await offered('staff-key', 401), [true, REFUSALS['staff-key']], 'the service says the key is no longer taken');
  assert.deepEqual(await offered('staff-login', 401), [true, REFUSALS['staff-login']], 'a refused sign-in may be a key the service does not hold, and the new key is made beside the old');
  for (const [error, status] of [['offline', undefined], ['rate', 429], ['server', 500], ['maintenance', 503], ['staff-banned', 409], ['key-taken', 409]]) {
    assert.equal((await offered(error, status))[0], false, `${error} is no word about the key`);
  }
  // The invite box is open already (a slip in the handle opened it), and then the key's own word comes: the offer
  // shows all the same. An invite typed in the box alone still signs with the old key.
  const open = await viewOn('staff-key', 401);
  assert.deepEqual(await open.submit('Asynia'), [false, 'This browser is not enrolled for that handle. Ask an owner for an invite and enter it below.']);
  assert.equal(open.inviteShown(), true);
  assert.deepEqual(await open.submit(), [true, REFUSALS['staff-key']], 'offered while the invite box shows');
  open.fieldOf('invite').value = 'AAAAA-BBBBB-CCCCC-DDDDD';
  assert.equal((await open.submit())[0], true);
  assert.deepEqual(open.asked, ['login', 'login'], 'the invite alone changed nothing: each try signed with the old key');
  // the offer taken: the next try enrols a new key, and the offer is not made a second time
  await press(open.view, 'Enrol this browser again').fire('click');
  assert.equal(press(open.view, 'Enrol this browser again').hidden, true);
  assert.equal((await open.submit())[0], false);
  assert.deepEqual(open.asked, ['login', 'login', 'enroll']);
});
