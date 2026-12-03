// What a level's points may buy (src/systems/statSpread.js): the attribute spinners every level-up screen presses, and
// the spread a level-up act sends, which the server's judge checks against the same rules the screens keep.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import {
  MAX_STAT_VALUE, statUp, statDown, allStatsMax, spreadOf, addSpread, lowestSpread, spreadRefusal,
} from '../../src/systems/statSpread.js';

/** Eight attributes at `v`, with `over` written on top. */
const statsAt = (v, over = {}) => ({ ...Object.fromEntries(STAT_KEYS_ORDER.map((k) => [k, v])), ...over });

test('the spinners: up stops at 100 and at an empty pool; down stops at the rolled value and gives the point back', () => {
  assert.equal(MAX_STAT_VALUE, 100);
  assert.deepEqual(statUp(50, 3), { working: 51, pool: 2 });
  assert.deepEqual(statUp(100, 3), { working: 100, pool: 3 });
  assert.deepEqual(statUp(50, 0), { working: 50, pool: 0 });
  assert.deepEqual(statDown(51, 50, 2), { working: 50, pool: 3 });
  assert.deepEqual(statDown(50, 50, 2), { working: 50, pool: 2 });
  assert.deepEqual(statDown(0, -5, 2), { working: 0, pool: 2 }, 'never below 0');
});

test('IsAllMax: all eight at 100, and a missing attribute is not at 100', () => {
  assert.equal(allStatsMax(statsAt(100)), true);
  assert.equal(allStatsMax(statsAt(100, { luck: 99 })), false);
  const seven = statsAt(100);
  delete seven.luck;
  assert.equal(allStatsMax(seven), false);
  assert.equal(allStatsMax(null), false);
});

test('a spread is working less base in the attributes\' order, and adding it back gives the working stats', () => {
  const base = statsAt(40);
  const working = statsAt(40, { strength: 42, luck: 43 });
  const s = spreadOf(base, working);
  assert.deepEqual(s, [2, 0, 0, 0, 0, 0, 0, 3]);
  assert.deepEqual(addSpread({ ...base }, s), working);
});

test('the headless spread: each point to the lowest attribute, the first of a tie, never past 100, the rest unspent', () => {
  assert.deepEqual(lowestSpread(statsAt(50, { willpower: 40 }), 5), [0, 0, 5, 0, 0, 0, 0, 0]);
  assert.deepEqual(lowestSpread(statsAt(50), 3), [1, 1, 1, 0, 0, 0, 0, 0]);
  assert.deepEqual(lowestSpread(statsAt(100, { agility: 98 }), 5), [0, 0, 0, 2, 0, 0, 0, 0], 'two to place, three left');
  assert.equal(spreadRefusal(statsAt(100, { agility: 98 }), lowestSpread(statsAt(100, { agility: 98 }), 5), 5), null);
});

test('a spread the screens could not have made is refused, each with its reason (mutants: the pool plus one, the 100 dropped)', () => {
  const stats = statsAt(50, { strength: 99 });
  assert.equal(spreadRefusal(stats, [0, 5, 0, 0, 0, 0, 0, 0], 5), null);
  assert.equal(spreadRefusal(stats, [0, 2, 0, 0, 0, 0, 0, 3], 5), null);
  assert.equal(spreadRefusal(stats, [0, 6, 0, 0, 0, 0, 0, 0], 5), 'You have 5 points to spend.');
  assert.equal(spreadRefusal(stats, [0, 3, 3, 0, 0, 0, 0, 0], 5), 'You have 5 points to spend.');
  assert.equal(spreadRefusal(stats, [2, 3, 0, 0, 0, 0, 0, 0], 5), 'No attribute can go past 100.');
  assert.equal(spreadRefusal(stats, [1, 4, 0, 0, 0, 0, 0, 0], 5), null, 'up to 100 is fine');
  assert.equal(spreadRefusal(stats, [0, 4, 0, 0, 0, 0, 0, 0], 5), 'Spend all your points first.');
  for (const bad of [null, 'x', [5], [0, 5, 0, 0, 0, 0, 0], [0, 5, 0, 0, 0, 0, 0, 0, 0], [0, 6, -1, 0, 0, 0, 0, 0], [0, 4.5, 0.5, 0, 0, 0, 0, 0], [0, '5', 0, 0, 0, 0, 0, 0]]) {
    assert.equal(spreadRefusal(stats, bad, 5), 'Those points do not add up.', JSON.stringify(bad));
  }
});

test('with every attribute at 100 after the spread, the points left are dropped, as the screens drop them', () => {
  assert.equal(spreadRefusal(statsAt(100), [0, 0, 0, 0, 0, 0, 0, 0], 5), null);
  assert.equal(spreadRefusal(statsAt(100, { luck: 97 }), [0, 0, 0, 0, 0, 0, 0, 3], 5), null);
  assert.equal(spreadRefusal(statsAt(100, { luck: 97 }), [0, 0, 0, 0, 0, 0, 0, 2], 5), 'Spend all your points first.');
  assert.equal(spreadRefusal(statsAt(100), [0, 0, 0, 0, 0, 0, 0, 1], 5), 'No attribute can go past 100.');
});
