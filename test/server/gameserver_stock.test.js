// The places' stock at the judge's door (game-server/src/actJudge.js, stock.js): a list is rolled once on a judge's
// own thread and kept, a piece leaves it once, and only the judge's key opens the path.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { STOCK_PATH, stockAskOf } from '../../src/net/realm/stockBook.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { createActJudge } from '../../game-server/src/actJudge.js';
import { createStock } from '../../game-server/src/stock.js';

const KEY = '7c'.repeat(32);
const SEAT = 'interior:m99.3';
const SHELF = { k: 'shelf', i: 2, bt: BUILDING_TYPES.Armorer, ql: 9 };

test('stock door: a list is rolled on a judge\'s thread, shown the same to each asker, and gives a piece up once; the key alone opens it', async () => {
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, log: () => {} });
  try {
    await judge.ready;
    const ask = async (/** @type {any} */ body, key = KEY) => {
      const res = await fetch(`http://127.0.0.1:${judge.port}${STOCK_PATH}`, { method: 'POST', headers: { [JUDGE_KEY_HEADER]: key }, body: JSON.stringify(body) });
      return { status: res.status, body: await res.json().catch(() => null) };
    };
    assert.equal((await ask({ seat: SEAT, lv: 5, g: 'male', asks: [SHELF] }, 'x'.repeat(64))).status, 404);
    const first = await ask({ seat: SEAT, lv: 5, g: 'male', asks: [SHELF] });
    const again = await ask({ seat: SEAT, lv: 30, g: 'female', asks: [SHELF] });
    assert.equal(first.body.ok, true);
    assert.ok(first.body.lists[0].length > 3);
    assert.deepEqual(again.body.lists, first.body.lists, 'the list is the first asker\'s for everyone, until the day ends');
    const piece = first.body.lists[0].find((/** @type {any} */ it) => !stacks(it));
    assert.deepEqual((await ask({ seat: SEAT, take: [stockAskOf(piece), stockAskOf(piece)] })).body.got, [true, false]);
    assert.equal((await ask({ seat: SEAT, lv: 5, g: 'male', asks: [SHELF] })).body.lists[0].length, first.body.lists[0].length - 1);
    // a shape the stock does not read, and a seat that is no building
    assert.equal((await ask({ seat: SEAT, asks: [{ ...SHELF, ql: 99 }] })).status, 400);
    assert.equal((await ask({ seat: 'dungeon:m99', asks: [SHELF] })).status, 400);
  } finally {
    await judge.close();
  }
});

test('stock: a list is rolled once though two ask at once, a new day stocks anew, and a roll that fails is asked again', async () => {
  let now = Date.UTC(2026, 10, 10);
  let runs = 0;
  let fail = true;
  const item = { group: 'Weapons', templateIndex: 113, material: 0, stackCount: 1 };
  const stock = createStock({
    clock: () => now,
    run: async () => {
      runs += 1;
      return fail ? { status: 500, body: { ok: false } } : { status: 200, body: { ok: true, items: [item], endless: [false] } };
    },
  });
  const asks = { seat: SEAT, lv: 1, g: 'male', asks: [SHELF] };
  assert.deepEqual((await stock.ask(asks)).body.lists, [null]);
  fail = false;
  const both = await Promise.all([stock.ask(asks), stock.ask(asks)]);
  assert.deepEqual([both[0].body.lists, both[1].body.lists, runs], [[[item]], [[item]], 2]);
  assert.deepEqual((await stock.ask({ seat: SEAT, take: [stockAskOf(item)] })).body.got, [true]);
  assert.deepEqual((await stock.ask(asks)).body.lists, [[]]);
  // the sky's next day: the shelf is stocked anew
  now += 2 * 86_400_000;
  assert.deepEqual([(await stock.ask(asks)).body.lists, runs], [[[item]], 3]);
  assert.deepEqual(stock.size(), { seats: 1, lists: 1 });
});
