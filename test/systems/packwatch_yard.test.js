// A piece bought at a town's yard is told to the home with the yard and its town (src/systems/packWatch.js,
// stockOrigin.js yardCounterNow): the counter that is open names them, for a piece a counter was paid for that came
// off no list of the server's own. A piece off a shelf keeps its shelf's name, and a piece nobody paid a counter for
// names no yard. The server's side is test/server/yard_bought.test.js.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { yardCounterSet, yardCounterNow, stockOriginSet } from '../../src/systems/stockOrigin.js';

const HORSE = 94;
const piece = (/** @type {any} */ more) => ({ group: 'Transportation', templateIndex: HORSE, stackCount: 1, name: 'Horse', ...more });

test('a yard\'s piece: told with the open yard and its town when a counter was paid for it and no list of the server\'s names it (mutants: the yard not named; named for a piece nobody paid for)', async () => {
  /** @type {any[]} */
  const frames = [];
  const session = { pack: async (/** @type {any} */ f) => (frames.push(structuredClone(f)), { ok: true, rs: [], us: [], ws: [] }) };
  /** @type {any} */
  const entity = { items: [], wagonItems: [], bagItems: [], goldPieces: 5000 };
  setPackHome(session, entity, { later: () => {} });
  try {
    yardCounterSet(0, 4646);
    assert.deepEqual(yardCounterNow(), { at: 'yard:0', tn: 4646 });
    const bought = piece({ horseSeed: 11, counterBought: true, counterPaid: 900 });
    const shelf = piece({ horseSeed: 12, counterBought: true, counterPaid: 40 });
    stockOriginSet(shelf, 'shelf:1');
    const found = piece({ horseSeed: 13 });
    entity.items.push(bought, shelf, found);
    await packRead();
    const as = frames.flatMap((f) => f.as ?? []);
    const of = (/** @type {number} */ seed) => as.find((a) => a.it.horseSeed === seed);
    assert.deepEqual([of(11).at, of(11).tn, of(11).pay], ['yard:0', 4646, 900]);
    assert.deepEqual([of(12).at, of(12).tn, of(12).pay], ['shelf:1', undefined, 40], 'a shelf\'s piece keeps its shelf');
    assert.deepEqual([of(13).at, of(13).tn, of(13).pay], [undefined, undefined, undefined], 'nobody paid a counter for it: no yard');
    // the wagon yard, and no yard at all
    yardCounterSet(1, 77);
    assert.deepEqual(yardCounterNow(), { at: 'yard:1', tn: 77 });
    for (const [i, town] of [[2, 77], [-1, 77], [0, -1], [0, 2 ** 32], [0, 1.5]]) {
      yardCounterSet(i, town);
      assert.equal(yardCounterNow(), null, `${i} ${town}`);
    }
  } finally {
    setPackHome(null);
    yardCounterSet(-1, 0);
  }
});
