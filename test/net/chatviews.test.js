// The chat's tabs as the player makes them (src/net/chatViews.js): a name and the kinds of line each shows, over the
// channels the log keeps.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ChatLog, STAFF_TAB_ID, CHAT_PEEK, CHAT_FADE_MS } from '../../src/net/chat.js';
import { STAFF_TAB_ROW } from '../../src/net/staffChat.js';
import {
  CHAT_VIEW_KINDS, CHAT_VIEW_NAME_MAX, CHAT_VIEWS_MAX, GLOBAL_VIEW_ID, chatKindLabel, chatTabTitle, globalView, cleanViewName, viewNameRefusal,
  cleanViewKinds, readViews, storedViews, newViewId, lineKind, viewShows, viewLines, unreadLines, unreadOf, viewPeek, anyViewShows,
} from '../../src/net/chatViews.js';

test('CHAT-TABS law: the player starts with one Global tab of every kind; kept tabs are read back whole or not at all - no id, a second use of an id, no name - cut at the most a player keeps; an empty list stays empty; the Global tab under its own name is kept nameless so it follows the language (mutants: no tabs read as Global; a bad row kept; the cut lost)', () => {
  assert.deepEqual(CHAT_VIEW_KINDS, ['world', 'region', 'trade', 'lfg', 'guild', 'party', 'local', 'lang', 'pm', 'system']);
  assert.deepEqual(globalView(), { id: GLOBAL_VIEW_ID, name: 'Global', kinds: [...CHAT_VIEW_KINDS] });
  assert.deepEqual(readViews(null), [globalView()], 'never set: the one Global tab');
  assert.deepEqual(readViews('nonsense'), [globalView()]);
  assert.deepEqual(readViews([]), [], 'a player who deleted every tab keeps none');
  const read = readViews([
    { id: 'global', name: '', kinds: ['world', 'system'] },
    { id: 'tab1', name: '  Shop   talk ', kinds: ['system', 'trade', 'trade', 'shout', 'lfg'] },
    { id: 'tab1', name: 'Again', kinds: [] },
    { id: '', name: 'No id', kinds: [] },
    { id: 'tab2', name: '   ', kinds: [] },
    { id: 'x'.repeat(25), name: 'Long id', kinds: [] },
    null,
  ]);
  assert.deepEqual(read, [{ id: 'global', name: 'Global', kinds: ['world', 'system'] }, { id: 'tab1', name: 'Shop talk', kinds: ['trade', 'lfg', 'system'] }]);
  const many = Array.from({ length: CHAT_VIEWS_MAX + 3 }, (_, i) => ({ id: `tab${i + 1}`, name: `T${i}`, kinds: [] }));
  assert.equal(readViews(many).length, CHAT_VIEWS_MAX, 'the most a player keeps');
  assert.deepEqual(storedViews(read), [{ id: 'global', name: '', kinds: ['world', 'system'] }, { id: 'tab1', name: 'Shop talk', kinds: ['trade', 'lfg', 'system'] }]);
  assert.deepEqual(storedViews([{ id: 'global', name: 'Everything', kinds: [] }]), [{ id: 'global', name: 'Everything', kinds: [] }], 'a name of the player\'s own is kept');
  assert.equal(newViewId([]), 'tab1');
  assert.equal(newViewId([{ id: 'global' }, { id: 'tab2' }, { id: 'tab7' }]), 'tab8', 'past the highest in use, never a reuse');
  assert.equal(cleanViewName('x'.repeat(40)).length, CHAT_VIEW_NAME_MAX);
  assert.deepEqual(cleanViewKinds(['lang', 'world', 'nope']), ['world', 'lang']);
  assert.deepEqual(cleanViewKinds('world'), []);
});

test('CHAT-TABS names: a tab must have one, and the word filter reads it as it reads every name (mutants: a blank name taken; the filter skipped)', () => {
  assert.equal(viewNameRefusal('   '), 'Give the tab a name.');
  assert.equal(viewNameRefusal('ass'), 'That name reads as "ass". Pick another.');
  assert.equal(viewNameRefusal('Trading'), null);
  assert.equal(chatKindLabel('system'), 'System messages');
  assert.equal(chatKindLabel('lang'), 'Language');
  assert.equal(chatKindLabel(STAFF_TAB_ID), 'Staff');
  assert.equal(chatTabTitle({ place: 'Wayrest', hint: 'Everyone in your region' }), 'Wayrest - Everyone in your region');
  assert.equal(chatTabTitle({ place: null, hint: 'Everyone online' }), 'Everyone online');
});

test('CHAT-TABS lines: a tab shows only the kinds it ticks, each line once and in order; the Staff thread on every tab; the player\'s own lines and the game\'s answers only where their channel or system messages are ticked (mutants: a notice twice; the Staff thread dropped; a line sent shown on a tab that does not tick its channel)', () => {
  const log = new ChatLog({ now: () => 1000 });
  log.addTab(STAFF_TAB_ROW);
  log.push('world', { id: 'a', name: 'Ann', text: 'hi' });
  log.push('trade', { id: 'b', name: 'Bob', text: 'WTS' });
  log.pushAll({ text: 'The server restarts soon.' });
  log.push('region', { id: 'me', name: 'Me', text: 'mine', mine: true });
  log.push('region', { text: 'Region channel: Wayrest.', system: true });
  log.push(STAFF_TAB_ID, { id: 'staff', name: 'Staff', text: 'a word', staff: true });
  const texts = (lines) => lines.map((line) => line.text);
  const trading = { id: 'tab1', name: 'Trading', kinds: ['trade'] };
  assert.deepEqual(texts(viewLines(log.tabs, trading)), ['WTS', 'a word'], 'its kind and the Staff thread - never a line said or answered on another channel');
  assert.deepEqual(texts(viewLines(log.tabs, { id: 'r', name: 'Here', kinds: ['region'] })), ['mine', 'Region channel: Wayrest.', 'a word'], 'the player\'s own line and the answer where their channel is ticked');
  assert.deepEqual(texts(viewLines(log.tabs, { id: 'n', name: 'News', kinds: ['system'] })), ['The server restarts soon.', 'Region channel: Wayrest.', 'a word'], 'system messages: the game\'s, and a channel\'s notice');
  assert.deepEqual(texts(viewLines(log.tabs, globalView())), ['hi', 'WTS', 'The server restarts soon.', 'mine', 'Region channel: Wayrest.', 'a word'], 'Global: everything, the notice kept on every channel once');
  assert.deepEqual(texts(viewLines(log.tabs, globalView(), 2)), ['Region channel: Wayrest.', 'a word'], 'the newest, at most `keep`');
  assert.deepEqual(viewLines(log.tabs, null), []);
  assert.equal(lineKind({ tab: null }), 'system');
  assert.equal(lineKind({ tab: 'trade' }), 'trade');
  assert.equal(viewShows(trading, { tab: 'world', mine: true }), false, 'the player\'s own line on a channel the tab does not tick');
  assert.equal(viewShows(trading, { tab: 'world', system: true }), false, 'nor the game\'s answer there');
  assert.equal(viewShows(trading, { tab: 'trade', mine: true }), true);
  assert.equal(viewShows(trading, { tab: STAFF_TAB_ID, staff: true }), true, 'staff reach the player on every tab');
  assert.equal(anyViewShows([trading], 'trade'), true);
  assert.equal(anyViewShows([trading], 'lfg'), false);
});

test('CHAT-TABS unread: what came after the line last shown, never the player\'s own nor the greeting, the lines naming the player counted too; the peek is the tab\'s newest lines and any line naming the player, faded on the log\'s clock (mutants: my own line unread; the greeting a badge; a ping of a kind the tab does not tick stood over the world)', () => {
  let clock = 1000;
  const log = new ChatLog({ now: () => clock });
  log.self = 'Me';
  log.push('world', { text: 'Welcome.', system: true }, { quiet: true });
  log.push('world', { id: 'a', name: 'Ann', text: 'hi' });
  log.push('world', { id: 'me', name: 'Me', text: 'hello', mine: true });
  log.push('trade', { id: 'b', name: 'Bob', text: '@Me 40 gold?' });
  const all = viewLines(log.tabs, globalView());
  assert.deepEqual(unreadLines(all, 0).map((line) => line.text), ['@Me 40 gold?', 'hi'], 'newest first');
  assert.deepEqual(unreadOf(all, 0), { count: 2, pings: 1 });
  assert.deepEqual(unreadOf(all, all[all.length - 1].seq), { count: 0, pings: 0 });
  const worldOnly = viewLines(log.tabs, { id: 'w', name: 'W', kinds: ['world'] });
  const peek = viewPeek(worldOnly, log.now());
  assert.deepEqual(peek.map((entry) => entry.line.text), ['Welcome.', 'hi', 'hello'], 'the ping from Trade, a kind the tab does not tick, never stands over the world');
  assert.deepEqual(viewPeek(all, log.now()).map((entry) => entry.line.text), ['Welcome.', 'hi', 'hello', '@Me 40 gold?'], 'where Trade is ticked it does');
  assert.ok(peek.every((entry) => entry.alpha === 1));
  clock += CHAT_FADE_MS * 0.875;
  assert.equal(viewPeek(worldOnly, log.now())[0].alpha, 0.5);
  clock += CHAT_FADE_MS;
  assert.deepEqual(viewPeek(worldOnly, log.now()), []);
  assert.ok(CHAT_PEEK >= 4);
});
