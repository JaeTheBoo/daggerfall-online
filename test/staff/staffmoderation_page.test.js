// The Characters tab's moderation cards (staff/app/moderationModel.js, moderationCards.js): their bounds held to the
// service's, the struck, banned and watchlist rows in words, a rename's body, a message's OK told by a toast, and the
// made-up answers (staff/app/moderationMock.js) in the shapes the routes answer.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import '../../server-account/src/staff.js';
import { STAFF_NOTE_MAX } from '../../server-account/src/staffDesk.js';
import { REALM_NAME_MAX } from '../../server-account/src/realm.js';
import { CHAT_MAX } from '../../src/net/wire.js';
import {
  NOTE_MAX, DIRECT_CHAT_MAX, RENAME_MAX, RENAME_KINDS, MESSAGE_WAIT_MS, moderationRefusalWords, struckLine, bannedLine, watchEventWords,
  watchRows, directLineView, directChatFault, messageOutcome, renameBody,
} from '../../staff/app/moderationModel.js';
import { createMessageWatch } from '../../staff/app/moderationCards.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';

const NOW_SECONDS = 1_800_000_000;

test("the cards' bounds are the service's own", () => {
  assert.equal(NOTE_MAX, STAFF_NOTE_MAX);
  assert.equal(DIRECT_CHAT_MAX, CHAT_MAX);
  assert.equal(RENAME_MAX, REALM_NAME_MAX);
  assert.equal(moderationRefusalWords('discord-again'), 'Discord did not confirm your role. Sign in again.');
  assert.equal(moderationRefusalWords('no-gold'), 'The purse holds no gold.', "the Characters tab's own words stand behind these");
});

test('struck, banned and watched accounts in words', () => {
  const struck = struckLine({ name: 'Copyhand', strikes: 3, lastKind: 'mute', lastAt: NOW_SECONDS - 60, mutedUntil: NOW_SECONDS + 600, next: 'ban' }, 'en-US');
  assert.equal(struck.title, 'Copyhand');
  assert.match(struck.facts, /^3 strikes · last mute .* · muted until .* · next is a ban$/);
  assert.match(bannedLine({ name: 'Gloomfang', banForever: true, banReason: 'Spam', bannedBy: { name: 'Ada' }, banAdmin: true }).facts, /^for good · "Spam" · by Ada · an Admin's ban$/);
  const rows = watchRows([{ sub: 'a', name: 'Ann' }, { sub: 'b', name: 'Bo' }], [{ sub: 'b' }], [{ sub: 'a' }, { sub: 'a' }]);
  assert.deepEqual(rows, [{ sub: 'a', name: 'Ann', playing: false, events: 2 }, { sub: 'b', name: 'Bo', playing: true, events: 0 }]);
  assert.match(watchEventWords({ kind: 'trade', at: NOW_SECONDS, name: 'Ann', gold: 40_000, items: 2, withName: 'Bo' }, 'en-US'), /Ann traded 40,000 gold and 2 pieces with Bo$/);
  assert.match(watchEventWords({ kind: 'sale', at: NOW_SECONDS, name: 'Ann', side: 'seller', what: 'iron', total: 300, currency: 'marks' }), /Ann sold iron for 300 silver$/);
});

test("a direct chat line and a rename's body", () => {
  assert.deepEqual(directLineView({ staff: true, by: 'Ada', text: 'Hi', at: 0 }, 'Bo'), { who: 'Ada (staff)', when: '', text: 'Hi', staff: true });
  assert.equal(directLineView({ staff: false, text: 'Yes?' }, 'Bo').who, 'Bo');
  assert.equal(directChatFault('  '), 'Write something to send.');
  assert.match(directChatFault('x'.repeat(DIRECT_CHAT_MAX + 1)), /at most/);
  assert.equal(directChatFault('Hello'), null);
  assert.deepEqual(RENAME_KINDS.map((kind) => kind.key), ['character', 'account']);
  assert.deepEqual(renameBody({ kind: 'character', to: ' Brenna ', accountId: 'acc', characterId: 'chr' }), { body: { target: 'acc', to: 'Brenna', char: 'chr' } });
  assert.deepEqual(renameBody({ kind: 'account', to: 'Brenna', accountId: 'acc', characterId: 'chr' }), { body: { target: 'acc', to: 'Brenna' } });
  assert.ok(renameBody({ kind: 'account', to: '', accountId: 'acc', characterId: 'chr' }).fault);
});

test('a sent message is watched until its player presses OK, and the toast says so', async () => {
  assert.deepEqual(messageOutcome({ state: 'delivered' }, 'Bo'), { done: false, words: '', warn: false });
  assert.equal(messageOutcome({ state: 'old-game' }, 'Bo').warn, true);
  const states = ['delivered', 'ok'];
  const asked = [];
  const toasts = [];
  let clock = 0;
  const staff = {
    call: async (path, body) => {
      asked.push([path, body]);
      return { ok: true, data: { messages: [{ id: 'm1', state: states.shift() ?? 'ok' }] } };
    },
  };
  const watch = createMessageWatch({ staff, setStatus: () => null, toast: (words) => toasts.push(words), now: () => clock });
  watch.watch('m1', 'acc', 'Bo');
  await watch.check();
  assert.equal(watch.waiting(), 1, 'delivered is not yet OK');
  await watch.check();
  assert.deepEqual(toasts, ['Bo pressed OK on your message.']);
  assert.equal(watch.waiting(), 0);
  assert.deepEqual(asked[0], ['/v1/staff/messages', { target: 'acc', poll: true }], 'a poll keeps no idle session awake');
  watch.watch('m2', 'acc', 'Bo');
  clock = MESSAGE_WAIT_MS + 1;
  await watch.check();
  assert.equal(watch.waiting(), 0, 'it stops asking after the wait');
});

test("the made-up answers are the routes' shapes", () => {
  const answer = (path, body = {}) => actionsMockAnswer(path, body, NOW_SECONDS * 1000).data;
  assert.ok(answer('/v1/staff/struck').players.every((row) => typeof row.strikes === 'number'));
  assert.ok(answer('/v1/staff/banned').banned.every((row) => typeof row.bannedUntil === 'number'));
  assert.equal(answer('/v1/staff/watch').max, 50);
  assert.ok(Array.isArray(answer('/v1/staff/watch/events').events));
  assert.equal(answer('/v1/staff/notes/add', { text: 'Hi' }).note.text, 'Hi');
  assert.equal(answer('/v1/staff/chat', { target: 'a' }).open, true);
  assert.equal(answer('/v1/staff/message', { target: 'a', text: 'Hi' }).message.id, 'mock-message-1');
  assert.equal(answer('/v1/staff/messages', { target: 'a' }).messages[0].state, 'ok');
  assert.equal(answer('/v1/staff/player/rename', { target: 'a', to: 'New' }).to, 'New');
});
