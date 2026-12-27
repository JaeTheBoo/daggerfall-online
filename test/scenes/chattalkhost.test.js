// Where a typed line goes (src/scenes/chatTalkHost.js): the channels the picker offers, a choice of one, a channel
// command said alone, and the channel a line was said on with one.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { ChatLog, NO_GUILD_TEXT, NO_LANG_TEXT } from '../../src/net/chat.js';
import { STAFF_TAB_ROW } from '../../src/net/staffChat.js';
import { NO_PARTY_TEXT } from '../../src/ui/socialPanel.js';
import { createChatTalkHost } from '../../src/scenes/chatTalkHost.js';
import { getPref, _resetForTests } from '../../src/systems/uiPrefs.js';

const rig = () => {
  _resetForTests();
  const log = new ChatLog();
  log.addTab(STAFF_TAB_ROW);
  const joined = { trade: false, lfg: true };
  const joins = [];
  let frames = 0;
  const talk = createChatTalkHost({
    log,
    joined: (id) => joined[id],
    join: (id, on, options) => { joins.push([id, on, options]); joined[id] = on; log.setShown(id, on); log.select(id); },
    listenFrame: () => { frames++; },
  });
  return { log, talk, joins, frames: () => frames };
};

test('CHAT-TALK list: the channels the player can talk in now, in the tabs\' order - Trade and LFG always (a choice joins them), Party, Guild, Language and Staff only while on the bar (mutants: a party channel offered outside a party; Trade hidden until joined)', () => {
  const { log, talk } = rig();
  log.setRoom('region', 'chat:region.17', 'Wayrest');
  assert.deepEqual(talk.list().map((row) => row.id), ['world', 'region', 'trade', 'lfg', 'local']);
  assert.deepEqual(talk.list()[1], { id: 'region', label: 'Region', title: 'Wayrest - Everyone in your region' });
  for (const id of ['party', 'guild', 'lang', 'staff']) log.setShown(id, true);
  assert.deepEqual(talk.list().map((row) => row.id), ['world', 'region', 'trade', 'lfg', 'guild', 'party', 'local', 'lang', 'staff']);
});

test('CHAT-TALK choice: Trade or LFG not joined is joined through the host\'s door, which makes it the channel typed in; any other is selected (mutants: a choice that joins nothing; a joined channel joined again)', () => {
  const { log, talk, joins } = rig();
  talk.pick('trade');
  assert.deepEqual(joins, [['trade', true, { say: true }]]);
  assert.equal(log.active, 'trade');
  log.setShown('lfg', true);
  talk.pick('lfg');
  assert.equal(joins.length, 1, 'LFG was joined already');
  assert.equal(log.active, 'lfg');
  talk.pick('region');
  assert.equal(log.active, 'region');
});

test('CHAT-TALK commands: a channel command alone switches to it, or says why the player cannot; a line said with one switches once it went, an aside never; each answer keeps the chat open (mutants: a refused switch moving the channel; a line refused still switching; /ooc moving to Local)', () => {
  const { log, talk } = rig();
  const notes = [];
  const note = (line) => notes.push(line);
  assert.equal(talk.switchTo('party', note), 'read');
  assert.equal(talk.switchTo('guild', note), 'read');
  assert.equal(talk.switchTo('lang', note), 'read');
  assert.deepEqual(notes, [NO_PARTY_TEXT, NO_GUILD_TEXT, NO_LANG_TEXT]);
  assert.equal(log.active, 'world', 'nothing moved');
  assert.equal(talk.switchTo('local', note), 'read');
  assert.equal(log.active, 'local');
  assert.equal(talk.sent({ tab: 'region', wrap: null }, false), false);
  assert.equal(log.active, 'local', 'a line that did not go moves nothing');
  assert.equal(talk.sent({ tab: 'world', wrap: null }, true), true);
  assert.equal(log.active, 'world');
  talk.sent({ tab: 'local', wrap: 'ooc' }, true);
  assert.equal(log.active, 'world', 'an aside is a line, not a channel');
});

test('CHAT-TALK listening: Trade or LFG listened to or not, quietly - the choice kept and the links moved at once (mutants: the choice not kept; a channel that is not one set)', () => {
  const { talk, frames } = rig();
  talk.listen('trade', true);
  assert.equal(getPref('chatTrade'), true);
  talk.listen('lfg', false);
  assert.equal(getPref('chatLfg'), false);
  assert.equal(frames(), 2);
  talk.listen('world', false);
  assert.equal(frames(), 2, 'World is never left');
});
