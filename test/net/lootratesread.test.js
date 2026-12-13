// An online page's read of the loot rates (src/net/lootRatesRead.js): it installs what the account service says, keeps
// its rates through a failed read, reads again on its timer and soon after a room names rates it never held, and
// takes them away when it stops. The rates here are made up (test/lootRates.mjs).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createLootRatesRead, lootRatesOfAnswer } from '../../src/net/lootRatesRead.js';
import { installedLootRates, withLootRates } from '../../src/systems/loot/lootLevelGate.js';
import { STAND_IN_LOOT_RATES, clearLootRates } from '../lootRates.mjs';

test.afterEach(() => clearLootRates());

/** A reader over `answers` (one per read, the last repeated), with a clock and timers the test moves. */
function standRead(answers, options = {}) {
  let now = 1_000_000;
  const reads = [];
  const timers = [];
  const read = createLootRatesRead({
    read: async () => {
      reads.push(now);
      const answer = answers[Math.min(reads.length - 1, answers.length - 1)];
      if (answer instanceof Error) throw answer;
      return answer;
    },
    nowMs: () => now,
    setTimer: (fn, ms) => {
      const timer = { fn, ms };
      timers.push(timer);
      return timer;
    },
    clearTimer: (timer) => timers.splice(timers.indexOf(timer), 1),
    ...options,
  });
  const settle = () => new Promise((resolve) => setTimeout(resolve, 5));
  return { read, reads, timers, settle, pass: (ms) => (now += ms) };
}

const said = (rates) => ({ ok: true, data: { rates } });

test("an answer's rates: a whole set, null for none, and undefined for a refusal or a set the gate refuses", () => {
  assert.deepEqual(lootRatesOfAnswer(said(STAND_IN_LOOT_RATES)), STAND_IN_LOOT_RATES);
  assert.equal(lootRatesOfAnswer(said(null)), null);
  assert.equal(lootRatesOfAnswer({ ok: false, error: 'no-session' }), undefined);
  assert.equal(lootRatesOfAnswer(said({ ...STAND_IN_LOOT_RATES, droughtFrom: 0 })), undefined);
  assert.equal(lootRatesOfAnswer(null), undefined);
});

test('the reader installs the rates at start, reads again on its timer, and after a failure sooner, keeping what it holds (mutants: a failed read clears)', async () => {
  const { read, reads, timers, settle } = standRead([said(STAND_IN_LOOT_RATES), new Error('offline'), said(null)], { everyMs: 600, retryMs: 60 });
  read.start();
  await settle();
  assert.deepEqual(installedLootRates(), STAND_IN_LOOT_RATES);
  assert.deepEqual(timers.map((timer) => timer.ms), [600]);
  timers.shift().fn();
  await settle();
  assert.deepEqual(installedLootRates(), STAND_IN_LOOT_RATES, 'a failed read keeps the rates');
  assert.deepEqual(timers.map((timer) => timer.ms), [60], 'and is asked again sooner');
  timers.shift().fn();
  await settle();
  assert.equal(installedLootRates(), null, 'the service says none are set now');
  assert.equal(reads.length, 3);
  read.stop();
  assert.equal(timers.length, 0, 'stopped: no timer stands');
});

test('a room naming rates never held asks for a read, at most once a gap; a stop takes the rates away and a read landing after installs nothing (mutants: a late read installs)', async () => {
  const { read, reads, settle, pass } = standRead([said(STAND_IN_LOOT_RATES)], { gapMs: 1000 });
  read.start();
  await settle();
  assert.equal(reads.length, 1);
  withLootRates('zzz', () => {});
  await settle();
  assert.equal(reads.length, 1, 'within the gap of the last read');
  pass(1000);
  withLootRates('zzz', () => {});
  withLootRates('zzz', () => {});
  await settle();
  assert.equal(reads.length, 2, 'one read for the two');
  const late = read.ask();
  read.stop();
  await late;
  assert.equal(installedLootRates(), null, 'stopped: none installed, and the late read installs nothing');
  pass(1000);
  withLootRates('zzz', () => {});
  await settle();
  assert.equal(reads.length, 3, 'a stopped reader no longer listens');
});
