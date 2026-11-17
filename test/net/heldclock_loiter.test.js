// A loiter on the home's held clock (src/net/realm/heldClock.js): its hours pass for a raise's wait and a training
// session's, and the night's wait, which is live time, is not touched. A loiter told sooner than
// one of its hours could have run on a page is not open. The mark it leaves rides the clock's shape.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  newHeld, heldOf, heldTicked, heldNight, heldTrained, heldRaised, heldGateOpen, heldWaits, heldLoitered, loiterHeldOpen, loiterFrameOk,
  HELD_LOITER_HOURS_MOST, HELD_LOITER_SECONDS_PER_HOUR, HELD_TRAIN_MINUTES, HELD_SESSION_MINUTES,
} from '../../src/net/realm/heldClock.js';
import { LOITER_WAIT_PER_HOUR } from '../../src/systems/rest/restSession.js';

test('held loiter: the hours open a raise and a session, and never a night', () => {
  let held = heldTicked(newHeld(), 100);
  held = heldNight(held);
  held = heldRaised(held);
  held = heldTrained(held);
  assert.deepEqual([heldGateOpen(held, 'raise'), heldGateOpen(held, 'train'), heldGateOpen(held, 'lesson')], [false, false, false]);
  const waits = heldWaits(held);
  const nine = heldLoitered(heldLoitered(heldLoitered(held, 3), 3), 3);
  assert.equal(nine.minutes - held.minutes, 540);
  assert.equal(nine.minutes - /** @type {number} */ (nine.train), HELD_SESSION_MINUTES + 540);
  assert.ok(HELD_SESSION_MINUTES + 540 >= HELD_TRAIN_MINUTES, 'three hours of the session and nine loitered are the twelve (guard)');
  assert.deepEqual([heldGateOpen(nine, 'train'), heldGateOpen(nine, 'lesson'), heldGateOpen(nine, 'raise')], [true, true, true]);
  assert.deepEqual([heldWaits(nine).raise, heldWaits(nine).night, heldWaits(nine).train], [0, waits.night, 0], 'the night waits as it did');
  // six hours are not more than six: the raise opens past them, as it does on live time
  const raised = heldRaised(heldTicked(newHeld(), 100));
  const six = heldLoitered(heldLoitered(raised, 3), 3);
  assert.deepEqual([heldGateOpen(raised, 'raise'), heldGateOpen(six, 'raise'), heldGateOpen(heldLoitered(six, 1), 'raise')], [false, false, true]);
  assert.ok(heldWaits(six).raise > 0 && heldWaits(six).raise < heldWaits(raised).raise, 'and each loitered hour shortens its wait');
  assert.equal(nine.night, held.night);
  assert.equal(nine.lo, held.seconds, 'the live second it was taken at');
  assert.deepEqual(heldOf(JSON.parse(JSON.stringify(nine))), nine, 'the mark rides the clock');
  assert.equal('lo' in /** @type {any} */ (heldOf({ ...held, lo: held.seconds + 1 })), false, 'a mark past the clock is none');
  assert.equal('lo' in held, false, 'a clock no loiter touched carries none');
});

test('held loiter: a loiter is open once one of its hours could have run since the last, and its frame is whole hours to the most', () => {
  assert.equal(HELD_LOITER_SECONDS_PER_HOUR, LOITER_WAIT_PER_HOUR, 'the page\'s own pace of a loitered hour');
  const taken = heldLoitered(heldTicked(newHeld(), 50), 3);
  assert.equal(loiterHeldOpen(newHeld(), 12), true, 'the first is open');
  assert.deepEqual([0, 1, 2, 3, 13, 14].map((s) => loiterHeldOpen(heldTicked(taken, s), 3)), [false, false, true, true, true, true]);
  assert.deepEqual([0, 2, 13, 14, 15].map((s) => loiterHeldOpen(heldTicked(taken, s), 12)), [false, false, false, true, true]);
  assert.deepEqual([{ h: 1 }, { h: 3, q: 7 }, { h: HELD_LOITER_HOURS_MOST }].map(loiterFrameOk), [true, true, true]);
  for (const m of [null, {}, { h: 0 }, { h: -1 }, { h: 2.5 }, { h: '3' }, { h: HELD_LOITER_HOURS_MOST + 1 }, { h: 3, q: 'x' }]) assert.equal(loiterFrameOk(m), false, JSON.stringify(m));
});
