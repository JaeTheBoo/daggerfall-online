// Private lines in the chat (src/scenes/chatPmHost.js, net/chatCommands.js `/pm`, ui/chatPanel.js's marks): /pm talks to
// one player, the hub's echo is the receipt, a line that reached nobody is said in red to the player alone, and the
// picker names the player a line goes to.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ChatLog, PM_TAB_ID } from '../../src/net/chat.js';
import { parseChatLine, helpLines } from '../../src/net/chatCommands.js';
import { createChatPmHost, PM_RECEIPT_MS, pmOfflineText, pmUnsentText, pmOldRelayText } from '../../src/scenes/chatPmHost.js';
import { createChatTalkHost } from '../../src/scenes/chatTalkHost.js';
import { createChatPanel } from '../../src/ui/chatPanel.js';
import { _resetForTests } from '../../src/systems/uiPrefs.js';
import { fakeDocument, fakeWindow, findAll, findOne } from '../ui/chatPanelFakes.mjs';

/** A host over a fresh log and a hub link that takes every line; timers run when the test says. */
const rig = ({ open = true, pmOk = true, takes = true } = {}) => {
  const log = new ChatLog({ now: () => 1000 });
  const sent = [];
  const link = { status: open ? 'open' : 'connecting', pmOk, sendChat: (text, options) => { sent.push([text, options]); return takes; } };
  const timers = new Map();
  let nextTimer = 1;
  const host = createChatPmHost({
    log,
    link: () => link,
    setTimer: (run, ms) => { timers.set(nextTimer, { run, ms }); return nextTimer++; },
    clearTimer: (timer) => timers.delete(timer),
  });
  const lines = () => log.tab(PM_TAB_ID).messages.map((line) => [line.text, line.red, line.to ?? null]);
  return { log, host, sent, timers, lines };
};

test('/pm: a name and words, a name alone, a name of two words in quotes, and nothing that can be a name (mutants: the words taken as the name; a quoted name split)', () => {
  assert.deepEqual(parseChatLine('/pm Bran meet me at the docks'), { kind: 'pm', to: 'Bran', text: 'meet me at the docks' });
  assert.deepEqual(parseChatLine('/pm "Bran Stone"   hello'), { kind: 'pm', to: 'Bran Stone', text: 'hello' });
  assert.deepEqual(parseChatLine('/PM Bran'), { kind: 'pm', to: 'Bran', text: '' });
  assert.deepEqual(parseChatLine('/msg Bran hi'), { kind: 'pm', to: 'Bran', text: 'hi' });
  assert.deepEqual(parseChatLine('/pm'), { kind: 'badpm', name: 'pm' });
  assert.deepEqual(parseChatLine('/pm ""'), { kind: 'badpm', name: 'pm' });
  assert.ok(helpLines().some((line) => line.startsWith('/pm <name> <words>')));
});

test('the private channel: /pm <name> names its player, puts it on the bar and makes it the channel typed in; the picker leaves it out and names the player on its button (mutants: the channel left off the bar; the picker offering it)', () => {
  _resetForTests();
  const { log, host } = rig();
  const notes = [];
  assert.equal(log.tab(PM_TAB_ID).shown, false, 'off the bar until the player has someone to talk to');
  assert.equal(host.command(parseChatLine('/pm Bran'), (line) => notes.push(line)), 'read');
  assert.equal(log.active, PM_TAB_ID);
  assert.equal(log.tab(PM_TAB_ID).place, 'Bran');
  assert.equal(host.command(parseChatLine('/pm'), (line) => notes.push(line)), false);
  assert.deepEqual(notes, ['Name a player after /pm, then your words: /pm Bran hello.']);
  const talk = createChatTalkHost({ log, joined: () => false, join: () => {}, listenFrame: () => {} });
  assert.ok(!talk.list().some((row) => row.id === PM_TAB_ID), 'a private line is begun with /pm, never from the list');
  const doc = fakeDocument();
  createChatPanel({ log, onSend: () => true, action: () => null, overlay: () => false, doc, win: fakeWindow(), touch: false, channels: talk }).open();
  const picker = findOne(doc.body.children[0], 'dfchat-talk');
  assert.equal(picker.textContent, 'Bran');
  assert.equal(picker.dataset.ch, PM_TAB_ID, 'in the private channel\'s pink');
});

test('a line said privately goes down the hub link to the player named; its echo is the receipt, and with none in PM_RECEIPT_MS the player is told in red (mutants: no timer; the echo leaving the timer to fire)', () => {
  const { log, host, sent, timers, lines } = rig();
  host.talkTo('Bran');
  assert.equal(host.send('hello'), true);
  assert.deepEqual(sent, [['hello', { ch: 'pm', to: 'Bran', me: false, item: null, items: null }]]);
  assert.equal(timers.size, 1);
  assert.equal([...timers.values()][0].ms, PM_RECEIPT_MS);
  host.heard({ id: 'me', name: 'Ada', text: 'hello', mine: true, to: 'Bran' });
  assert.equal(timers.size, 0, 'the echo settles it');
  assert.deepEqual(lines(), [['hello', false, 'Bran']], 'my own line keeps whom it went to');
  host.send('still there?');
  for (const { run } of timers.values()) run();
  assert.deepEqual(lines().at(-1), [pmUnsentText(), true, 'Bran']);
  assert.equal(log.tab(PM_TAB_ID).messages.at(-1).system, true, 'a line the game says, to this player alone');
});

test('the hub\'s word on a line that reached nobody, a link that cannot send and an older relay are each said to the player alone (mutants: offline said for every refusal; a closed link sending)', () => {
  const { host, timers, lines } = rig();
  host.talkTo('Dagoth');
  host.send('are you there?');
  host.failed({ to: 'Dagoth', why: 'offline' });
  assert.equal(timers.size, 0);
  assert.deepEqual(lines(), [[pmOfflineText(), true, 'Dagoth']]);
  assert.equal(pmOfflineText(), 'The player is offline currently.');
  host.send('hello?');
  host.failed({ to: 'Dagoth', why: 'unsent' });
  assert.deepEqual(lines().at(-1), [pmUnsentText(), true, 'Dagoth']);
  assert.equal(pmUnsentText(), 'Message could not be received.');
  const closed = rig({ open: false, takes: false });
  closed.host.talkTo('Bran');
  assert.equal(closed.host.send('hi'), false, 'kept in the field');
  assert.deepEqual(closed.lines(), [[pmUnsentText(), true, 'Bran']]);
  assert.equal(closed.timers.size, 0);
  const old = rig({ pmOk: false });
  old.host.talkTo('Bran');
  assert.equal(old.host.send('hi'), false);
  assert.deepEqual(old.sent, []);
  assert.deepEqual(old.lines(), [[pmOldRelayText(), false, null]]);
});

test('another player\'s private line pings, and the panel marks each private line: "To" and its player on mine, "Private" on theirs (mutants: a private line counted as any line; my line marked as theirs)', () => {
  _resetForTests();
  const { log, host } = rig();
  host.heard({ id: 'bran-01', name: 'Bran', text: 'are you coming?', mine: false, to: 'Ada', sub: 'acct-bran' });
  const theirs = log.tab(PM_TAB_ID).messages[0];
  assert.equal(theirs.ping, true, 'said to me alone');
  assert.equal(theirs.to, undefined, 'their line names nobody but me');
  assert.equal(log.pingSeq, theirs.seq);
  host.talkTo('Bran');
  host.send('on my way');
  host.heard({ id: 'me', name: 'Ada', text: 'on my way', mine: true, to: 'Bran' });
  const doc = fakeDocument();
  const panel = createChatPanel({ log, onSend: () => true, action: () => null, overlay: () => false, doc, win: fakeWindow(), touch: false });
  panel.open();
  panel.render({});
  const marks = findAll(doc.body.children[0], 'dfchat-line').map((line) => line.children[0]);
  assert.deepEqual(marks.map((mark) => [mark.className, mark.textContent, mark.dataset.tab]), [['dfchat-chan', 'Private', PM_TAB_ID], ['dfchat-chan', 'To Bran', PM_TAB_ID]]);
});
