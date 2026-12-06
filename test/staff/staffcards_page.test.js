// The staff page's parts every tab shares, their pure part: a card's fold kept by its title in this browser
// (staff/app/folds.js), where a button's hint stands (staff/app/hints.js), and what the Metrics tab says when the
// service keeps no metrics (staff/app/metricsOff.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { FOLDED_KEY, FOLDED_MOST, foldKeyOf, keptFolds, keepFolds } from '../../staff/app/folds.js';
import { hintPlace } from '../../staff/app/hints.js';
import { metricsOffWords } from '../../staff/app/metricsOff.js';

/** A browser's storage as a map, or one that refuses every write. */
const storageOf = (refuse = false) => {
  const kept = new Map();
  return {
    kept,
    getItem: (key) => (kept.has(key) ? kept.get(key) : null),
    setItem: (key, value) => {
      if (refuse) throw new Error('quota');
      kept.set(key, String(value));
    },
  };
};

test("a card's fold key is its title without its counts, so a count that changes keeps the card folded", () => {
  assert.equal(foldKeyOf('Items (12)'), 'items');
  assert.equal(foldKeyOf('Items (3)'), foldKeyOf('Items (12)'));
  assert.equal(foldKeyOf('  World   chat '), 'world chat');
  assert.equal(foldKeyOf('Struck 1,204'), 'struck');
  assert.equal(foldKeyOf(null), '');
});

test('the folded cards are kept in this browser, the latest few hundred, and a broken or refused store unfolds them', () => {
  const storage = storageOf();
  assert.deepEqual([...keptFolds(storage)], []);
  keepFolds(storage, new Set(['world chat', 'items']));
  assert.deepEqual([...keptFolds(storage)], ['world chat', 'items']);
  keepFolds(storage, new Set(Array.from({ length: FOLDED_MOST + 5 }, (_, index) => `card ${index}`)));
  const kept = keptFolds(storage);
  assert.equal(kept.size, FOLDED_MOST);
  assert.ok(kept.has(`card ${FOLDED_MOST + 4}`) && !kept.has('card 0'), 'the latest are kept');
  storage.kept.set(FOLDED_KEY, '{not json');
  assert.deepEqual([...keptFolds(storage)], []);
  storage.kept.set(FOLDED_KEY, JSON.stringify(['items', 7, '', null]));
  assert.deepEqual([...keptFolds(storage)], ['items']);
  assert.doesNotThrow(() => keepFolds(storageOf(true), new Set(['items'])));
  assert.deepEqual([...keptFolds(null)], []);
});

test("a hint stands under its button, over it where the window ends, and never past the window's edge", () => {
  const view = { width: 800, height: 600 };
  const size = { width: 200, height: 40 };
  assert.deepEqual(hintPlace({ left: 300, top: 100, bottom: 130, width: 100 }, size, view), { left: 250, top: 136 });
  assert.deepEqual(hintPlace({ left: 300, top: 540, bottom: 570, width: 100 }, size, view), { left: 250, top: 494 }, 'over a button near the foot');
  assert.equal(hintPlace({ left: 0, top: 100, bottom: 130, width: 20 }, size, view).left, 4, 'kept off the left edge');
  assert.equal(hintPlace({ left: 780, top: 100, bottom: 130, width: 20 }, size, view).left, 596, 'kept off the right edge');
  assert.equal(hintPlace({ left: 300, top: 10, bottom: 590, width: 100 }, size, view).top, 4, 'a tall button: never above the window');
});

test('the Metrics tab says why it is empty, and where STAFF_METRICS is turned on only to a member who can turn it on', () => {
  const member = metricsOffWords(false);
  const admin = metricsOffWords(true);
  assert.equal(member.why, admin.why);
  assert.match(member.why, /STAFF_METRICS setting is off/);
  assert.match(admin.how, /Settings, under Needs a restart/);
  assert.doesNotMatch(member.how, /Needs a restart/);
});
