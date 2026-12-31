// A double click counted by hand (ui/clickPairs.js): what makes a pair, and what never does.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { DOUBLE_CLICK_MS, createClickPairs } from '../../src/ui/clickPairs.js';

/** A click as the browser tells it: when, and the how-many-eth of a run on one spot. */
const click = (timeStamp, detail = 1) => ({ timeStamp, detail });

test('two clicks on one thing within the span are a pair, and what the first stood for comes back; a third begins anew (mutants: the span unread; the pair kept)', () => {
  const clicks = createClickPairs();
  assert.equal(clicks.second('anvil', 'smithing', click(1000)), null);
  assert.equal(
    clicks.second('anvil', 'smithing', click(1000 + DOUBLE_CLICK_MS, 2)),
    'smithing',
    'the last moment counts',
  );
  assert.equal(clicks.second('anvil', 'smithing', click(1100 + DOUBLE_CLICK_MS, 3)), null);
});

test('no pair: a slow second, another thing, a click the browser counts as a first, and a press with no pointer (mutants: the key unread; the detail unread)', () => {
  const pairs = {
    slow: [
      ['a', click(0)],
      ['a', click(DOUBLE_CLICK_MS + 1, 2)],
    ],
    another: [
      ['a', click(0)],
      ['b', click(100, 2)],
    ],
    'the browser counts a first': [
      ['a', click(0)],
      ['a', click(100, 1)],
    ],
    'a key': [
      ['a', click(0)],
      ['a', click(100, 0)],
    ],
    'no time told': [
      ['a', click(0)],
      ['a', { detail: 2 }],
    ],
    'no event': [
      ['a', click(0)],
      ['a', undefined],
    ],
  };
  for (const [name, both] of Object.entries(pairs)) {
    const clicks = createClickPairs();
    const answers = both.map(([key, event]) => clicks.second(key, key, event));
    assert.deepEqual(answers, [null, null], name);
  }
});

test('the first click can be asked for by itself, once, while it waits, and forgotten (mutants: it stays; it waits for ever)', () => {
  const clicks = createClickPairs();
  clicks.second('a', 'sword', click(0));
  assert.equal(clicks.takeFirst(click(100, 2)), 'sword');
  assert.equal(clicks.takeFirst(click(110, 3)), null);
  clicks.second('a', 'sword', click(1000));
  assert.equal(clicks.takeFirst(click(1001 + DOUBLE_CLICK_MS, 2)), null);
  clicks.second('a', 'sword', click(3000));
  clicks.clear();
  assert.equal(clicks.second('a', 'sword', click(3100, 2)), null);
});
