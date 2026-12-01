// The game's half of the staff page's Settlements and direct chat: the board's heartbeat names the town it stands in
// once a page (net/noticeBook.js namePlace), and a staff member's line in the Staff tab is marked to be drawn pink
// (net/chat.js `staff`, ui/chatPanel.js `staffline`), on that tab alone.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createNoticeBook } from '../../src/net/noticeBook.js';
import { ChatLog, STAFF_TAB_ID } from '../../src/net/chat.js';
import { STAFF_TAB, STAFF_TAB_ROW } from '../../src/net/staffChat.js';

const SENTINEL = { mapId: 70_001, name: 'Sentinel', px: -140, py: 220 };

/** A notice book over a door that writes down each naming and answers it as `answer` says. */
function book(answer = { ok: true, data: { named: true } }) {
  const named = [];
  const door = {
    read: async () => ({ ok: true, data: { notes: [], notices: [] } }),
    place: async (body) => {
      named.push(body);
      return typeof answer === 'function' ? answer() : answer;
    },
  };
  let clock = 0;
  const notices = createNoticeBook({ door, nowMs: () => clock, sleep: async () => {} });
  return { notices, named, tick: (ms) => (clock += ms) };
}

/** One heartbeat of the board part for `place`'s town, answered `answer`. */
function beat(part, answer = { ok: true, data: { notes: [], notices: [] } }) {
  const map = part.body();
  part.take(answer);
  return map;
}

test("the board's heartbeat names its town once a page, by the game's own name and pixel, past the Bay too", async () => {
  const { notices, named, tick } = book();
  const part = notices.heartbeatPart(() => SENTINEL.mapId, () => SENTINEL);
  assert.equal(beat(part), SENTINEL.mapId);
  await Promise.resolve();
  assert.deepEqual(named, [{ map: 70_001, name: 'Sentinel', px: -140, py: 220 }]);
  tick(120_000);
  beat(part);
  await Promise.resolve();
  assert.equal(named.length, 1, 'named once a page');
});

test('a refused board names nothing, a lost naming is asked again, and a place of another town is never sent', async () => {
  const refused = book();
  const refusedPart = refused.notices.heartbeatPart(() => SENTINEL.mapId, () => SENTINEL);
  beat(refusedPart, { ok: false, error: 'board-closed' });
  await Promise.resolve();
  assert.equal(refused.named.length, 0, 'the board was not open to this account');

  let lost = true;
  const flaky = book(() => (lost ? { ok: false, error: 'offline' } : { ok: true, data: { named: true } }));
  const flakyPart = flaky.notices.heartbeatPart(() => SENTINEL.mapId, () => SENTINEL);
  beat(flakyPart);
  await new Promise((settled) => setTimeout(settled, 0));
  lost = false;
  flaky.tick(120_000);
  beat(flakyPart);
  await new Promise((settled) => setTimeout(settled, 0));
  assert.equal(flaky.named.length, 2, 'a lost answer is asked again on the next board');

  const elsewhere = book();
  const elsewherePart = elsewhere.notices.heartbeatPart(() => SENTINEL.mapId, () => ({ ...SENTINEL, mapId: 9 }));
  beat(elsewherePart);
  await Promise.resolve();
  assert.equal(elsewhere.named.length, 0, 'the place must be the town the board was read for');
});

test("a staff member's line is pink in the Staff tab alone, never on another tab or as the player's own line", () => {
  assert.equal(STAFF_TAB_ID, STAFF_TAB, "the chat's copy of the Staff tab's id");
  const log = new ChatLog({ now: () => 1 });
  log.addTab(STAFF_TAB_ROW);
  const staffLine = log.push(STAFF_TAB, { id: 'staff', name: 'Staff', text: 'A word, please.', staff: true });
  assert.equal(staffLine.staff, true);
  const mine = log.push(STAFF_TAB, { id: 'me', name: 'Me', text: 'Yes?', mine: true, staff: true });
  assert.equal(mine.staff, undefined, "the player's own line is never staff's");
  const world = log.push('world', { id: 'x', name: 'Someone', text: 'I am staff, honest.', staff: true });
  assert.equal(world?.staff, undefined, 'no line on another tab wears it');
  const panel = readFileSync(new URL('../../src/ui/chatPanel.js', import.meta.url), 'utf8');
  assert.match(panel, /line\.staff \? ' staffline' : ''/);
  assert.match(panel, /\.dfchat-line\.staffline \.dfchat-text/);
});
