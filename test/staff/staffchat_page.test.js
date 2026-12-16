// The staff page's chat box, its pure part (staff/app/chatModel.js) and its made-up answers (staff/app/actionsMock.js):
// how a World line reads, what a red line may hold, the words a refusal shows, and the mock's lines and send.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { RED_TEXT_MAX, CHAT_POLL_MS, CHAT_FOLLOW_PX, chatLineView, redTextFault, chatRefusalWords, chatPrint, redConfirmWords, redPress, scrollFromBottom } from '../../staff/app/chatModel.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { CHAT_MAX } from '../../src/net/wire.js';

test("a World line reads as the game shows it: a player's with its name, a red one with none", () => {
  const player = chatLineView({ at: Date.UTC(2026, 10, 29, 18, 5), name: 'Alice', text: 'hello all' }, 'en-GB');
  assert.deepEqual([player.who, player.text, player.red], ['Alice', 'hello all', false]);
  assert.match(player.when, /^\d{2}:\d{2}$/);
  const red = chatLineView({ at: 1, text: 'The server restarts soon.', red: true });
  assert.deepEqual([red.who, red.red], ['', true], 'a red line names nobody');
  assert.equal(chatLineView({ text: 'x' }).who, 'Someone', 'a line with no name');
  assert.equal(chatLineView({}).when, '');
});

test("a red line holds chat's own bound, a refusal reads as words, and a read that brought nothing new is the same print", () => {
  assert.equal(RED_TEXT_MAX, CHAT_MAX, "the box's bound is chat's");
  assert.ok(CHAT_POLL_MS >= 5000 && CHAT_POLL_MS <= 10000);
  assert.equal(redTextFault('   '), 'Write a line first.');
  assert.match(redTextFault('x'.repeat(RED_TEXT_MAX + 1)), /at most 240/);
  assert.equal(redTextFault(` ${'x'.repeat(RED_TEXT_MAX)} `), '');
  assert.equal(chatRefusalWords('rate'), 'Wait a few seconds between red lines.');
  assert.equal(chatRefusalWords('chat-relay'), 'The relay did not answer. Try again in a moment.');
  assert.equal(chatRefusalWords('staff-admin'), 'Only an Admin can do this.', "the tab's own words for every other");
  const lines = [{ at: 1, text: 'a' }, { at: 2, text: 'b' }];
  assert.equal(chatPrint(lines), chatPrint([...lines]));
  assert.notEqual(chatPrint(lines), chatPrint([...lines, { at: 3, text: 'c' }]));
  assert.equal(chatPrint([]), '');
});

test('the made-up chat: World lines with a red one among them, a red line sent, and an empty one refused', () => {
  const now = Date.UTC(2026, 10, 29, 18, 0);
  const read = actionsMockAnswer('/v1/staff/chat/world', {}, now);
  assert.equal(read.ok, true);
  assert.ok(read.data.lines.some((line) => line.red) && read.data.lines.some((line) => line.name));
  assert.ok(read.data.lines.every((line, index, all) => index === 0 || all[index - 1].at <= line.at), 'oldest first');
  assert.deepEqual(actionsMockAnswer('/v1/staff/chat/red', { text: 'hello' }, now).data, { ok: true, reached: 3 });
  assert.equal(actionsMockAnswer('/v1/staff/chat/red', { text: ' ' }, now).error, 'chat-text');
});

test('a red line is shown as everyone will read it before it goes out', () => {
  assert.equal(redConfirmWords('  The server restarts soon.  '), 'Say "The server restarts soon." in red to every player online?');
});

test('Send in red, or Enter, first asks; the same words pressed again say the line; changed words ask again', () => {
  assert.deepEqual(redPress('  Server restarts soon  ', ''), { fault: '', say: false, text: 'Server restarts soon' }, 'the first press asks');
  assert.deepEqual(redPress('Server restarts soon', 'Server restarts soon'), { fault: '', say: true, text: 'Server restarts soon' }, 'Enter on the question says it');
  assert.equal(redPress('Server restarts in 5', 'Server restarts soon').say, false, 'other words ask again');
  assert.deepEqual(redPress('   ', 'Server restarts soon'), { fault: 'Write a line first.', say: false, text: '' });
  assert.equal(redPress('x'.repeat(RED_TEXT_MAX + 1), '').fault, `A red line holds at most ${RED_TEXT_MAX} characters.`);
});

test("the chat box keeps how far above the newest line its reader stands, so a move in the page puts them back", () => {
  assert.equal(scrollFromBottom({ scrollHeight: 1000, scrollTop: 700, clientHeight: 300 }), 0, 'at the bottom');
  assert.equal(scrollFromBottom({ scrollHeight: 1000, scrollTop: 400, clientHeight: 300 }), 300);
  assert.equal(scrollFromBottom({ scrollHeight: 200, scrollTop: 0, clientHeight: 300 }), 0, 'a short box is at its bottom');
  assert.ok(CHAT_FOLLOW_PX > 0 && CHAT_FOLLOW_PX < 40, 'a reader a few pixels off the bottom still follows the new lines');
});
