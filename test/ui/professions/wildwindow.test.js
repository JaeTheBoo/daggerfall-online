// The window of a gem that rolled Wild (src/ui/professions/gemCraft/wildWindow.js): three affixes of which one is kept,
// one window a Wild gem, no way out but a choice, and a window that closes itself before the service would refuse.
import { keydown } from '../../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { affixLabel } from '../../../src/systems/loot/lootRarity.js';
import { element } from '../../../src/ui/domElement.js';
import { chooseWild } from '../../../src/ui/professions/gemCraft/wildWindow.js';
import { SETTLE_MS, stationWindowOpen } from '../../../src/ui/professions/stationWindow.js';

const body = globalThis.document.body;
const OFFERS = [
  { id: 'damage', value: 9 },
  { id: 'stat', param: 'strength', value: 8 },
  { id: 'critical', value: 5 },
];
const OTHERS = [
  { id: 'stat', param: 'speed', value: 7 },
  { id: 'damage', value: 8 },
  { id: 'resist', param: 'fire', value: 11 },
];
const answerOf = (...wild) => ({ gems: { wild: wild.map((offers) => ({ offers })), wildLeftS: 600 } });
const windowOf = () => body.children.find((node) => node.classList?.contains('wild')) ?? null;
const offersOf = () => [...windowOf().querySelectorAll('.wild-offer')];
const titleOf = () => windowOf().querySelector('.made-title').textContent;

/** A page in the body, and a clock and timers moved by hand. @param {import('node:test').TestContext} t */
function standPage(t) {
  let now = 0;
  t.mock.method(globalThis.performance, 'now', () => now);
  t.mock.timers.enable({ apis: ['setTimeout'] });
  const page = element('div');
  body.append(page);
  t.after(() => page.remove());
  return {
    page,
    pass(ms) {
      now += ms;
      t.mock.timers.tick(ms);
    },
  };
}

test('one window a Wild gem, each with its three affixes, and the picks are the places kept', async (t) => {
  const { page, pass } = standPage(t);
  const asked = chooseWild(answerOf(OFFERS, OTHERS), page);
  assert.deepEqual(
    offersOf().map((button) => button.textContent),
    OFFERS.map(affixLabel),
  );
  assert.match(titleOf(), /1 of 2/);
  pass(SETTLE_MS);
  offersOf()[2].onclick();
  await null;
  await null;
  assert.match(titleOf(), /2 of 2/);
  assert.deepEqual(
    offersOf().map((button) => button.textContent),
    OTHERS.map(affixLabel),
  );
  pass(SETTLE_MS);
  offersOf()[0].onclick();
  assert.deepEqual(await asked, [2, 0]);
  assert.equal(stationWindowOpen(), false);
});

test('the last strike of a small game picks nothing, and neither Escape nor a press beside the card closes the window', async (t) => {
  const { page, pass } = standPage(t);
  const asked = chooseWild(answerOf(OFFERS), page);
  assert.doesNotMatch(titleOf(), / of /, 'one gem is not counted');
  offersOf()[1].onclick();
  assert.ok(windowOf(), 'too soon to be meant');
  pass(SETTLE_MS);
  keydown('Escape', undefined, { stopImmediatePropagation() {} });
  const box = windowOf();
  assert.ok(box, 'Escape');
  box.dispatch('pointerdown', { target: box, stopPropagation() {} });
  box.dispatch('click', { target: box, stopPropagation() {} });
  assert.ok(windowOf(), 'a press beside it');
  offersOf()[1].onclick();
  assert.deepEqual(await asked, [1]);
});

test('a window nobody answers closes before the service stops waiting, and says that nothing was chosen', async (t) => {
  const { page, pass } = standPage(t);
  const asked = chooseWild(answerOf(OFFERS, OTHERS), page);
  pass(594_000);
  assert.ok(windowOf(), 'still open with six seconds left');
  pass(1_000);
  assert.equal(windowOf(), null);
  assert.equal(await asked, null, 'and the second gem is not asked for');
  assert.equal(stationWindowOpen(), false);
});
