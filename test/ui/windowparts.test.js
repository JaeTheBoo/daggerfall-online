// The small parts that windows share: a held key presses nothing (ui/heldPresses.js), the page under a window is held
// still (ui/holdPage.js), and the kit's bar and heading (ui/enhanced/pixelParts.js).
import '../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { element } from '../../src/ui/domElement.js';
import { ignoreHeldPresses } from '../../src/ui/heldPresses.js';
import { holdPage } from '../../src/ui/holdPage.js';
import { pxDivider, pxMeter } from '../../src/ui/enhanced/pixelParts.js';

const { body } = globalThis.document;

test("a repeat of a held Enter or Space is stopped before a button hears it; the first press, another key and a field are left alone (mutants: the repeat unread; a field's Space eaten)", () => {
  const box = element('div');
  ignoreHeldPresses(box);
  const button = element('button');
  const field = element('input');
  const isStopped = (key, repeat, target) => {
    const event = {
      key,
      repeat,
      target,
      stops: 0,
      preventDefault() {
        this.stops += 1;
      },
      stopPropagation() {
        this.stops += 1;
      },
    };
    box.dispatch('keydown', event);
    return event.stops === 2;
  };
  assert.deepEqual([isStopped('Enter', true, button), isStopped(' ', true, button)], [true, true]);
  assert.deepEqual(
    [isStopped('Enter', false, button), isStopped('a', true, button), isStopped(' ', true, field)],
    [false, false, false],
  );
});

test('the page a node stands in is held until it is let go, told of when it leaves, and never freed by a second holder (mutants: the hold of another undone; the leaving unseen)', (t) => {
  const watching = new Set();
  globalThis.MutationObserver = class {
    constructor(onChange) {
      this.onChange = onChange;
    }
    observe() {
      watching.add(this);
    }
    disconnect() {
      watching.delete(this);
    }
  };
  const documentChanges = () => {
    for (const watch of watching) watch.onChange();
  };
  t.after(() => delete globalThis.MutationObserver);
  const page = element('div');
  const inside = element('div');
  page.append(inside);
  body.append(page);
  const gone = [];
  const letGo = holdPage(inside, () => gone.push('gone'));
  assert.equal(page.hasAttribute('inert'), true, 'the whole page, not the node alone');
  holdPage(inside, () => {})();
  assert.equal(page.hasAttribute('inert'), true, 'held still by the first');
  letGo();
  assert.deepEqual([page.hasAttribute('inert'), watching.size], [false, 0]);

  const letGoAgain = holdPage(inside, () => gone.push('gone'));
  documentChanges();
  assert.deepEqual(gone, [], 'another part of the document changed');
  page.remove();
  documentChanges();
  assert.deepEqual(gone, ['gone']);
  letGoAgain();
  assert.doesNotThrow(
    holdPage(null, () => {}),
    'nothing to hold',
  );
});

test('the bar fills by the share, never past its ends, and the heading stands between two gems', () => {
  const widths = [
    [1, 4],
    [9, 4],
    [-1, 4],
    [3, 0],
  ].map(([now, max]) => pxMeter(now, max).querySelector('.px-fill').style.width);
  assert.deepEqual(widths, ['25%', '100%', '0%', '0%']);
  assert.equal(pxMeter(1, 2, 'gold').querySelector('.px-fill').className, 'px-fill gold');
  assert.deepEqual(
    pxDivider('Unlocks').children.map((part) => [part.className, part.textContent]),
    [
      ['px-gem', ''],
      ['px-divword', 'Unlocks'],
      ['px-gem', ''],
    ],
  );
});
