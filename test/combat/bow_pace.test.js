// The bow's pace: what the crosshair reads of BOW-FAST (bowFastPace), and how a server counts a shot's stacks on its
// own clock with a seat's slack (bowFastHeard).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  BOW_FAST,
  BOW_KINDS,
  bowFastHeard,
  bowFastPace,
  bowFastShot,
  bowFastStacks,
  _resetBowBloomForTests,
} from '../../src/combat/bowBloom.js';
import { SHOT_CLOCK_SLACK_MS } from '../../game-server/src/shots.js';

const SHORT_BOW = BOW_KINDS[129];
const LONG_BOW = BOW_KINDS[130];
const FRESH_CLOCK = Object.freeze({ stacks: 0, lastMs: -Infinity, earlyMs: 0 });

/** A repeatable stream of numbers in [0, 1) for the long runs below. */
function numberStream(seed) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 2 ** 32;
  };
}

/** The stacks each shot heard at `times` carries, counted from a fresh clock with `slackMs`. */
function stacksHeard(times, kind, slackMs) {
  let clock = { ...FRESH_CLOCK };
  return times.map((nowMs) => (clock = bowFastHeard(clock, nowMs, kind, slackMs)).stacks);
}

test('bowFastPace: whole before any shot; after one, the next would carry a stack until its bow\'s window has passed, and the ring fills over it', () => {
  _resetBowBloomForTests();
  assert.deepEqual(bowFastPace(100), { stacks: 0, filled: 1 }, 'no shot yet: whole');
  bowFastShot(10, SHORT_BOW);
  assert.deepEqual(bowFastPace(10), { stacks: 1, filled: 0 });
  const part = bowFastPace(10.3);
  assert.equal(part.stacks, 1);
  assert.ok(Math.abs(part.filled - 0.4) < 1e-9, 'three tenths of a second of the Short Bow\'s three quarters');
  assert.deepEqual(bowFastPace(10.75), { stacks: 0, filled: 1 }, 'whole again at the window');
  bowFastShot(20, LONG_BOW);
  assert.equal(bowFastPace(21).stacks, 1, 'a Long Bow waits longer');
  assert.deepEqual(bowFastPace(21.25), { stacks: 0, filled: 1 });
  _resetBowBloomForTests();
});

test('bowFastPace: quick shots in a row raise the stacks the next would carry, to the most', () => {
  _resetBowBloomForTests();
  const carried = [10, 10.5, 11, 11.5, 12, 12.5].map((at) => bowFastShot(at, SHORT_BOW));
  assert.deepEqual(carried, [0, 1, 2, 3, 4, 4]);
  assert.equal(bowFastPace(12.6).stacks, BOW_FAST.most, 'the next shot would lose the most');
  assert.deepEqual(bowFastPace(13.25), { stacks: 0, filled: 1 }, 'a rest of the window clears them all');
  _resetBowBloomForTests();
});

test('bowFastHeard with no slack is bowFastStacks on the server\'s gap, over a long run of either bow', () => {
  const next = numberStream(7);
  let clock = { ...FRESH_CLOCK };
  let stacks = 0;
  let lastMs = -Infinity;
  let nowMs = 0;
  for (let shot = 0; shot < 2000; shot++) {
    nowMs += Math.round(300 + next() * 1400);
    const kind = next() < 0.5 ? SHORT_BOW : LONG_BOW;
    clock = bowFastHeard(clock, nowMs, kind, 0);
    stacks = bowFastStacks(stacks, (nowMs - lastMs) / 1000, kind);
    lastMs = nowMs;
    assert.equal(clock.stacks, stacks, `shot ${shot} at ${nowMs} ms`);
  }
});

test('bowFastHeard: a paced archer whose shots the network and the room\'s tick bring early or late lands every shot whole', () => {
  const next = numberStream(11);
  const tickMs = 50;
  for (const kind of [SHORT_BOW, LONG_BOW]) {
    const windowMs = kind.within * 1000;
    const times = Array.from({ length: 400 }, (_, shot) => {
      const sentMs = 5000 + shot * windowMs;
      const jitterMs = (next() - 0.5) * 200;
      return Math.floor((sentMs + jitterMs) / tickMs) * tickMs;
    });
    assert.deepEqual(stacksHeard(times, kind, SHOT_CLOCK_SLACK_MS), Array(times.length).fill(0), `bow window ${kind.within} s`);
    assert.ok(stacksHeard(times, kind, 0).some((stacks) => stacks > 0), 'with no slack the same shots lose damage');
  }
});

test('bowFastHeard: shots kept early by the slack forgive one, then stack; how early a whole shot came is owed through a quick shot', () => {
  const early = [0, 500, 1000, 1500, 2000, 2500];
  assert.deepEqual(stacksHeard(early, SHORT_BOW, 250), [0, 0, 1, 2, 3, 4], 'a quarter second early every shot: only the first is forgiven');
  // whole and 250 ms early, a quick shot, then one a window after the quick one less 100 ms: the 250 owed makes it quick
  assert.deepEqual(stacksHeard([0, 500, 950, 1600], SHORT_BOW, 250), [0, 0, 1, 2]);
  // the same after a whole shot that came on time: nothing owed, so 100 ms early stays whole
  assert.deepEqual(stacksHeard([0, 750, 1200, 1850], SHORT_BOW, 250), [0, 0, 1, 0]);
  // what is owed clears once a whole shot comes on time
  let clock = bowFastHeard({ ...FRESH_CLOCK }, 0, SHORT_BOW, 250);
  clock = bowFastHeard(clock, 500, SHORT_BOW, 250);
  assert.equal(clock.earlyMs, 250);
  clock = bowFastHeard(clock, 1500, SHORT_BOW, 250);
  assert.deepEqual(clock, { stacks: 0, lastMs: 1500, earlyMs: 0 });
});

test('bowFastHeard: no rhythm of shots lands more with the slack than one early shot\'s worth over ten seconds', () => {
  const floorMs = 450;
  const stepMs = 50;
  const horizonMs = 10_000;
  /** The most damage, in whole shots, a rhythm from a fresh clock at 0 can land by the horizon. */
  const bestDamage = (kind, slackMs) => {
    const known = new Map();
    const most = (nowMs, clock) => {
      const key = `${nowMs}|${clock.stacks}|${clock.earlyMs}`;
      if (known.has(key)) return known.get(key);
      let best = 0;
      for (let gapMs = floorMs; gapMs <= kind.within * 1000 + slackMs && nowMs + gapMs <= horizonMs; gapMs += stepMs) {
        const heard = bowFastHeard(clock, nowMs + gapMs, kind, slackMs);
        best = Math.max(best, 1 - (BOW_FAST.cut * heard.stacks) / 100 + most(nowMs + gapMs, heard));
      }
      known.set(key, best);
      return best;
    };
    return 1 + most(0, { stacks: 0, lastMs: 0, earlyMs: 0 });
  };
  for (const kind of [SHORT_BOW, LONG_BOW]) {
    const honest = bestDamage(kind, 0);
    const slack = bestDamage(kind, SHOT_CLOCK_SLACK_MS);
    assert.ok(slack - honest <= 1 + 1e-9, `bow window ${kind.within} s: ${slack} with the slack, ${honest} without`);
  }
});
