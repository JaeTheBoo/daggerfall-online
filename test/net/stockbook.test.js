// A place's stock (src/net/realm/stockBook.js): the shapes a page and a home may send, and a list that gives each
// piece up once.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stockSourceOk, stockFrameOk, stockKey, stockPeriodOf, stockEntry, stockShown, stockTake, stockFloorOf, stockAskOf, stockAskOk, STOCK_ASKS_MAX } from '../../src/net/realm/stockBook.js';

const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });

test('stock book: a source and a frame are held to their shape', () => {
  const shelf = { k: 'shelf', i: 0, bt: 9 };
  const house = { k: 'house', i: 3, bt: 17 };
  const cases = /** @type {[any, boolean][]} */ ([
    [shelf, true],
    [house, true],
    [{ ...shelf, ql: 12 }, false],
    [{ ...shelf, i: 24 }, false],
    [{ ...shelf, r: 2 }, false],
    [{ ...house, ql: 5 }, false],
    [{ ...house, r: 12 }, false],
    [{ ...house, i: 96 }, false],
    [{ ...shelf, k: 'pile' }, false],
    [{ ...shelf, bt: -1 }, false],
    [null, false],
    [{ k: 'rite', i: 0, n: 200001359 }, true],
    [{ k: 'rite', i: 0 }, false],
    [{ k: 'rite', i: 0, n: -1 }, false],
    [{ k: 'rite', i: 0, n: 1.5 }, false],
    [{ k: 'rite', i: 0, n: '1359' }, false],
    [{ k: 'rite', i: 0, n: 1359, bt: 0 }, false],
  ]);
  for (const [s, want] of cases) assert.equal(stockSourceOk(s), want, JSON.stringify(s));
  assert.equal(stockFrameOk({ t: 'roll', q: 1, s: [shelf, house], g: 'female' }), true);
  assert.equal(stockFrameOk({ t: 'roll', q: 1, s: [] }), false);
  assert.equal(stockFrameOk({ t: 'roll', q: 1, s: Array(STOCK_ASKS_MAX + 1).fill(shelf) }), false);
  assert.equal(stockFrameOk({ t: 'roll', q: 1, s: [shelf], g: 'other' }), false);
  assert.equal(stockKey('interior:m1.2', 77, shelf), 'shelf|interior:m1.2|0|77');
  // a rite's chest is kept a breach: its period is the breach it names, whatever the sky's day
  const minutes = 5 * 1440 + 10;
  assert.equal(stockPeriodOf(shelf, minutes), 5, 'a shelf is kept a day');
  assert.equal(stockPeriodOf({ k: 'rite', i: 0, n: 200001359 }, minutes), 200001359, 'a rite\'s chest is kept a breach');
});

test('stock book: a list gives a piece up once, a stack by its count, and a piece that never sells out always', () => {
  const blade = sword();
  const other = sword({ material: 7 });
  const e = stockEntry([blade, arrows(20), arrows(5), other, { ...arrows(40), material: 3 }], (_, i) => i === 4);
  assert.deepEqual([stockAskOk(stockAskOf(blade)), stockAskOk(stockAskOf(arrows(3), 3)), stockAskOk({ p: 'x', n: 1 }), stockAskOk({ s: 'x' })], [true, true, false, false]);
  // a single piece: once, and never one the list does not hold
  assert.deepEqual([stockTake(e, stockAskOf(blade)), stockTake(e, stockAskOf(blade)), stockTake(e, stockAskOf(sword({ material: 9 })))], [true, false, false]);
  // the page's own marks do not change which piece it is
  assert.equal(stockTake(e, stockAskOf({ ...other, counterBought: true, counterPaid: 40, stolen: true })), true);
  // a stack: over its pieces, never more than is left, and nothing taken when it does not all fit
  assert.deepEqual([stockTake(e, stockAskOf(arrows(1), 22)), stockTake(e, stockAskOf(arrows(1), 4)), stockTake(e, stockAskOf(arrows(1), 3))], [true, false, true]);
  assert.deepEqual(e.left.slice(0, 4), [0, 0, 0, 0]);
  // what never sells out is given again and again, and shown whole
  const endless = { ...arrows(1), material: 3 };
  assert.deepEqual([stockTake(e, stockAskOf(endless, 500)), stockTake(e, stockAskOf(endless, 500))], [true, true]);
  assert.deepEqual(stockShown(e), [{ ...arrows(40), material: 3 }]);
  // a stack partly taken is shown with what is left
  const f = stockEntry([arrows(20)]);
  stockTake(f, stockAskOf(arrows(1), 8));
  assert.deepEqual(stockShown(f), [arrows(12)]);
});

test('stock book: the least a piece costs is its floor, a stack\'s by its count, and a list that cannot give it up names none', () => {
  const e = stockEntry([sword(), arrows(20), arrows(5)], () => false, (_, i) => [40, 2, 3][i]);
  assert.deepEqual(
    [stockFloorOf(e, stockAskOf(sword())), stockFloorOf(e, stockAskOf(arrows(1), 10)), stockFloorOf(e, stockAskOf(arrows(1), 26)), stockFloorOf(e, stockAskOf(sword({ material: 9 })))],
    [40, 30, -1, -1],
  );
  assert.deepEqual([stockAskOk({ ...stockAskOf(sword()), pay: 12 }), stockAskOk({ ...stockAskOf(sword()), pay: 0 }), stockAskOk({ ...stockAskOf(sword()), pay: 1.5 })], [true, false, false]);
  // a list with no floors costs nothing
  assert.equal(stockFloorOf(stockEntry([sword()]), stockAskOf(sword())), 0);
});
