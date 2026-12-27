// A body's pace is read off its sheet again only when the sheet changes or the reading grows old.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { sheetPaceMemo } from '../../game-server/src/sheetPaceMemo.js';
import { PACE_ASK_MS } from '../../src/net/realm/stepLaw.js';

/** A memo over a reading that counts its calls and answers the sheet's `pace`. */
function countedMemo() {
  let reads = 0;
  const paceOf = sheetPaceMemo((sheet) => {
    reads += 1;
    return sheet?.pace ?? 0;
  });
  return { paceOf, reads: () => reads };
}

test('sheet pace memo: the same sheet is read once while its reading is fresh', () => {
  const { paceOf, reads } = countedMemo();
  const sheet = { pace: 12 };
  assert.equal(paceOf(sheet, 0), 12);
  assert.equal(paceOf(sheet, PACE_ASK_MS - 1), 12);
  assert.equal(reads(), 1);
});

test('sheet pace memo: a reading PACE_ASK_MS old is taken again, so a buff on the same sheet reaches it', () => {
  const { paceOf, reads } = countedMemo();
  const sheet = { pace: 12 };
  paceOf(sheet, 0);
  sheet.pace = 20;
  assert.equal(paceOf(sheet, PACE_ASK_MS), 20);
  assert.equal(reads(), 2);
});

test('sheet pace memo: another sheet is read at once', () => {
  const { paceOf, reads } = countedMemo();
  paceOf({ pace: 12 }, 0);
  assert.equal(paceOf({ pace: 30 }, 1), 30);
  assert.equal(paceOf(null, 2), 0);
  assert.equal(reads(), 3);
});
