// The home's held clock (src/net/realm/heldClock.js): a held minute for each five live seconds, a night's sleep for
// each night the home takes, the gates' marks, and the waits the home tells the page.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  newHeld,
  heldOf,
  heldTicked,
  heldNight,
  heldTrained,
  heldRaised,
  heldJourneyed,
  heldGateOpen,
  heldWaits,
  nightHeldOpen,
  HELD_MINUTES_PER_REAL_MINUTE,
  HELD_NIGHT_MINUTES,
  HELD_NIGHT_SECONDS,
  HELD_RAISE_MINUTES,
  HELD_TRAIN_MINUTES,
  HELD_SESSION_MINUTES,
} from '../../src/net/realm/heldClock.js';
import { ONLINE_MINUTES_PER_MS } from '../../src/net/wire.js';
import { NIGHT_MINUTES, NIGHT_INTERVAL_MINUTES, OWN_MINUTES_PER_REAL_MINUTE } from '../../src/systems/rest/restAct.js';
import { SKILL_RAISE_CHECK_INTERVAL } from '../../src/systems/advancement.js';
import { TRAINING_COOLDOWN_MINUTES, TRAINING_HOURS } from '../../src/systems/guild/guildServiceActions.js';

test('held clock: its numbers are the realm\'s pace and the game\'s gates', () => {
  assert.equal(HELD_MINUTES_PER_REAL_MINUTE, ONLINE_MINUTES_PER_MS * 60_000);
  assert.equal(HELD_MINUTES_PER_REAL_MINUTE, OWN_MINUTES_PER_REAL_MINUTE);
  assert.equal(HELD_NIGHT_MINUTES, NIGHT_MINUTES);
  assert.equal(HELD_NIGHT_SECONDS, (NIGHT_INTERVAL_MINUTES / OWN_MINUTES_PER_REAL_MINUTE) * 60, 'ten real minutes');
  assert.equal(HELD_RAISE_MINUTES, SKILL_RAISE_CHECK_INTERVAL);
  assert.equal(HELD_TRAIN_MINUTES, TRAINING_COOLDOWN_MINUTES);
  assert.equal(HELD_SESSION_MINUTES, TRAINING_HOURS * 60);
});

test('held clock: a held minute for each five live seconds, the odd seconds carried', () => {
  let h = newHeld();
  assert.deepEqual(h, { minutes: 0, seconds: 0, raise: null, train: null, night: null });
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

test('held clock: a raise opens past six held hours since the last', () => {
  const raised = heldRaised(heldTicked(newHeld(), 12));
  assert.equal(raised.raise, raised.minutes);
  const at = (/** @type {number} */ minutes) => ({ ...raised, minutes: raised.raise + minutes, seconds: raised.seconds });
  assert.equal(heldWaits(at(HELD_RAISE_MINUTES)).raise > 0, true, 'six hours are not past six hours');
  assert.equal(heldWaits(at(HELD_RAISE_MINUTES + 1)).raise, 0);
  assert.equal(heldWaits(raised).raise, (HELD_RAISE_MINUTES + 1) * 5 - (raised.seconds % 5));
  assert.equal(heldWaits(heldNight(raised)).raise, 0, 'a night is eight hours: the next pass is open');
});

test("held clock: a journey's minutes pass, but the raise's and training's gates stand as they were; a night still opens them (mutants: the marks left behind)", () => {
  const marked = heldRaised(heldTrained(heldTicked(newHeld(), 100)));
  const far = heldJourneyed(marked, 6240);
  assert.equal(far.minutes, marked.minutes + 6240, 'loans and rooms see the trip');
  assert.deepEqual([far.raise, far.train], [marked.raise + 6240, marked.train + 6240]);
  assert.deepEqual(heldWaits(far), heldWaits(marked));
  for (const k of ['raise', 'train', 'lesson']) assert.equal(heldGateOpen(far, k), false, k);
  assert.deepEqual(heldOf(far), far, 'the marks stay within the clock');
  // a night and five live minutes open both, as with no journey
  const slept = heldNight(heldTicked(far, 300));
  assert.deepEqual([heldGateOpen(slept, 'raise'), heldGateOpen(slept, 'train')], [true, true]);
  const fresh = heldJourneyed(newHeld(), 600);
  assert.deepEqual([fresh.minutes, fresh.raise, fresh.train], [600, null, null], 'a mark never set stays unset');
  assert.deepEqual(heldJourneyed(marked, -5), marked, 'no minutes, no move');
});

test('held clock: only a whole clock with marks within it is one', () => {
  const h = heldNight(heldTicked(newHeld(), 50));
  assert.deepEqual(heldOf(h), h);
  assert.notEqual(heldOf(h), h, 'a fresh copy');
  assert.deepEqual(heldOf({ minutes: 3, seconds: 9 }), { minutes: 3, seconds: 9, raise: null, train: null, night: null });
  for (const bad of [
    null,
    7,
    [1, 2],
    { minutes: -1, seconds: 0 },
    { minutes: 1.5, seconds: 0 },
    { minutes: 1, seconds: '9' },
    { minutes: 10, seconds: 50, raise: 11 },
    { minutes: 10, seconds: 50, train: -1 },
    { minutes: 10, seconds: 50, night: 51 },
  ])
    assert.equal(heldOf(bad), null, JSON.stringify(bad));
});
