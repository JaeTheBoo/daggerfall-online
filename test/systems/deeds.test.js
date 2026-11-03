// @ts-check
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { accountDeedRows, deedsSections, playedText } from '../../src/systems/deeds.js';

test('playedText matches the account card’s precision', () => {
  assert.equal(playedText(0), '0m');
  assert.match(playedText(3660), /1h/);
});

test('accountDeedRows is empty without an account', () => {
  assert.deepEqual(accountDeedRows(null), []);
  assert.deepEqual(deedsSections({}), []);
});

test('accountDeedRows lists server Record facts', () => {
  const rows = accountDeedRows({
    playedS: 3660,
    duels: { wins: 2, losses: 1 },
    gates: { closed: 3 },
    marks: 50,
  });
  assert.ok(rows.some(([k, v]) => k === 'Time played' && /h/.test(v)));
  assert.ok(rows.some(([k]) => k === 'Duels'));
  assert.ok(rows.some(([k, v]) => k === 'Breaches closed' && v === '3'));
  assert.ok(rows.some(([k]) => k === 'Silver'));
  assert.equal(deedsSections({ account: { playedS: 60 } }).length, 1);
});
