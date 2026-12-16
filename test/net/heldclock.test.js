// The home's held clock (src/net/realm/heldClock.js): a held minute for each five live seconds, a night's sleep for
// each night the home takes, the gates' marks, and the waits the home tells the page. A raise has no gate.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  newHeld,
  heldOf,
  heldTicked,
  heldNight,
  heldTrained,
  heldRaised,
  heldActed,
  heldJourneyed,
  heldGateOpen,
  heldWaits,
  nightHeldOpen,
  HELD_MINUTES_PER_REAL_MINUTE,
  HELD_NIGHT_MINUTES,
  HELD_NIGHT_SECONDS,
  HELD_TRAIN_MINUTES,
  HELD_SESSION_MINUTES,
} from '../../src/net/realm/heldClock.js';
import { ONLINE_MINUTES_PER_MS } from '../../src/net/wire.js';
import { NIGHT_MINUTES, NIGHT_INTERVAL_MINUTES, OWN_MINUTES_PER_REAL_MINUTE } from '../../src/systems/rest/restAct.js';
import { TRAINING_COOLDOWN_MINUTES, TRAINING_HOURS } from '../../src/systems/guild/guildServiceActions.js';

test('held clock: its numbers are the realm\'s pace and the game\'s gates', () => {
  assert.equal(HELD_MINUTES_PER_REAL_MINUTE, ONLINE_MINUTES_PER_MS * 60_000);
  assert.equal(HELD_MINUTES_PER_REAL_MINUTE, OWN_MINUTES_PER_REAL_MINUTE);
  assert.equal(HELD_NIGHT_MINUTES, NIGHT_MINUTES);
  assert.equal(HELD_NIGHT_SECONDS, (NIGHT_INTERVAL_MINUTES / OWN_MINUTES_PER_REAL_MINUTE) * 60, 'ten real minutes');
  assert.equal(HELD_TRAIN_MINUTES, TRAINING_COOLDOWN_MINUTES);
  assert.equal(HELD_SESSION_MINUTES, TRAINING_HOURS * 60);
});

test('held clock: a held minute for each five live seconds, the odd seconds carried', () => {
  let h = newHeld();
  assert.deepEqual(h, { minutes: 0, seconds: 0, train: null, night: null });
  h = heldTicked(h, 7);
  assert.deepEqual([h.seconds, h.minutes], [7, 1]);
  h = heldTicked(h, 3);
  assert.deepEqual([h.seconds, h.minutes], [10, 2], 'the seconds left over count toward the next minute');
  h = heldTicked(h, 60);
  assert.deepEqual([h.seconds, h.minutes], [70, 14], 'twelve held minutes a real minute');
  for (const none of [0, -5, 1.5, NaN]) assert.equal(heldTicked(h, none), h, String(none));
});

test('held clock: a night is open at first and ten live minutes after the last one taken; it adds eight hours', () => {
  const h = newHeld();
  assert.ok(nightHeldOpen(h));
  const slept = heldNight(heldTicked(h, 30));
  assert.deepEqual([slept.night, slept.minutes], [30, 6 + HELD_NIGHT_MINUTES]);
  assert.ok(!nightHeldOpen(slept));
  assert.ok(!nightHeldOpen(heldTicked(slept, HELD_NIGHT_SECONDS - 1)));
  assert.ok(nightHeldOpen(heldTicked(slept, HELD_NIGHT_SECONDS)));
  assert.equal(heldWaits(slept).night, HELD_NIGHT_SECONDS);
  assert.equal(heldWaits(heldTicked(slept, 100)).night, HELD_NIGHT_SECONDS - 100);
  assert.equal(heldWaits(heldTicked(slept, 9_999)).night, 0);
});

test("held clock: training's mark comes first, then the session's three hours, so a night and five minutes open the next", () => {
  const before = heldTicked(newHeld(), 100);
  const trained = heldTrained(before);
  assert.equal(trained.train, before.minutes, 'the mark is the clock before the session');
  assert.equal(trained.minutes, before.minutes + HELD_SESSION_MINUTES, 'and then the three hours pass');
  assert.equal(heldWaits(trained).train, (HELD_TRAIN_MINUTES - HELD_SESSION_MINUTES) * 5);
  // the three hours, a night and five live minutes make twelve: the night's own wait keeps sessions ten minutes apart.
  // With the mark after the three hours they would be ten and twenty minutes apart in turn.
  assert.equal(heldWaits(heldNight(heldTicked(trained, 300))).train, 0);
  assert.equal(heldWaits(heldNight(heldTicked(trained, 295))).train, 5, 'a held minute short');
  assert.ok(heldWaits(heldTicked(trained, HELD_NIGHT_SECONDS)).train > 0, 'ten minutes with no night are not enough');
});

test('held clock: a raise has no gate and no wait, and a kept raise passes the uses it owed (mutants: a raise held to a wait; the owed uses kept)', () => {
  const owed = { ...heldTicked(newHeld(), 12), ro: new Array(35).fill(4) };
  assert.equal(heldGateOpen(owed, 'raise'), true, 'at once');
  const raised = heldActed(owed, 'raise');
  assert.equal('ro' in raised, false, 'nothing is owed any more');
  assert.deepEqual(raised, heldRaised(owed));
  assert.deepEqual(Object.keys(heldWaits(raised)), ['night', 'train'], 'no raise wait is told');
  assert.equal(heldGateOpen(raised, 'raise'), true, 'and the next raise is open at once too');
  assert.deepEqual([raised.minutes, raised.seconds, raised.train], [owed.minutes, owed.seconds, owed.train], 'no mark stamped');
});

test("held clock: a journey's minutes pass, but training's gate stands as it was; a night still opens it (mutants: the mark left behind)", () => {
  const marked = heldTrained(heldTicked(newHeld(), 100));
  const far = heldJourneyed(marked, 6240);
  assert.equal(far.minutes, marked.minutes + 6240, 'loans and rooms see the trip');
  assert.equal(far.train, /** @type {number} */ (marked.train) + 6240);
  assert.deepEqual(heldWaits(far), heldWaits(marked));
  for (const k of ['train', 'lesson']) assert.equal(heldGateOpen(far, k), false, k);
  assert.equal(heldGateOpen(far, 'raise'), true, 'a raise has no gate to stand');
  assert.deepEqual(heldOf(far), far, 'the mark stays within the clock');
  // a night and five live minutes open it, as with no journey
  const slept = heldNight(heldTicked(far, 300));
  assert.equal(heldGateOpen(slept, 'train'), true);
  const fresh = heldJourneyed(newHeld(), 600);
  assert.deepEqual([fresh.minutes, fresh.train], [600, null], 'a mark never set stays unset');
  assert.deepEqual(heldJourneyed(marked, -5), marked, 'no minutes, no move');
});

test('held clock: only a whole clock with marks within it is one', () => {
  const h = heldNight(heldTicked(newHeld(), 50));
  assert.deepEqual(heldOf(h), h);
  assert.notEqual(heldOf(h), h, 'a fresh copy');
  assert.deepEqual(heldOf({ minutes: 3, seconds: 9 }), { minutes: 3, seconds: 9, train: null, night: null });
  assert.deepEqual(heldOf({ minutes: 10, seconds: 50, raise: 11 }), { minutes: 10, seconds: 50, train: null, night: null }, 'a raise mark is no part of a clock');
  for (const bad of [
    null,
    7,
    [1, 2],
    { minutes: -1, seconds: 0 },
    { minutes: 1.5, seconds: 0 },
    { minutes: 1, seconds: '9' },
    { minutes: 10, seconds: 50, train: -1 },
    { minutes: 10, seconds: 50, night: 51 },
  ])
    assert.equal(heldOf(bad), null, JSON.stringify(bad));
});
