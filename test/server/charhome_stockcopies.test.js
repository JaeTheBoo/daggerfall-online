// A shop's shelf is each character's own copy, as each page once stocked its own (game-server/src/stock.js): two
// characters in one shop each buy the last of a piece, neither sees the other's purchase, a third is shown the
// shelf they were shown, and one of another level is shown the place's roll at her own level. Through the real
// homes, the real stock and the real roll, as a page asks and buys.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH, stockKey } from '../../src/net/realm/stockBook.js';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody, rollStock } from '../../game-server/src/stockRolls.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4343.9';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };
const plain = (/** @type {unknown} */ v) => JSON.parse(JSON.stringify(v));

test('shop copies: two characters each buy the last of a piece, neither sees the other\'s purchase, and a third is shown the shelf they were', async () => {
  const A = await standHome('on', { items: [], goldPieces: 100_000 });
  const B = await standHome('on', { items: [], goldPieces: 100_000 }, { beside: A, name: 'Brenna' });
  const C = await standHome('on', { items: [], goldPieces: 100_000 }, { beside: A, name: 'Corvin' });
  const D = await standHome('on', { items: [], goldPieces: 100_000, level: 30 }, { beside: A, name: 'Dagny' });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  for (const X of [A, B, C, D]) await X.home._seat(SHOP, true);
  const shelf = async (/** @type {any} */ X, q = 1) => {
    await X.send({ t: 'roll', q, s: [SHELF] });
    const r = X.ws.last('rolled');
    assert.equal(r.ok, true, JSON.stringify(r));
    return r.ls[0];
  };
  const seen = await shelf(A);
  assert.deepEqual(await shelf(B), seen, 'one roll of the place for both');
  // the shelf holds one of this piece: the last of it, for each of them
  const last = seen.find((/** @type {any} */ it) => !stacks(it));
  assert.ok(last, 'an armorer\'s shelf holds a single piece');
  const buy = async (/** @type {any} */ X, /** @type {number} */ q) => {
    await X.send({ t: 'pack', q, as: [{ i: U(q), k: 'find', it: { ...last, counterBought: true, counterPaid: 50 }, at: 'shelf:1', pay: 50 }] });
    return X.ws.last('packed').rs[0];
  };
  const his = await buy(A, 2);
  const hers = await buy(B, 3);
  assert.match(his.uid, /^[0-9a-f]{16}$/, JSON.stringify(his));
  assert.match(hers.uid, /^[0-9a-f]{16}$/, JSON.stringify(hers));
  assert.notEqual(his.uid, hers.uid, 'two pieces, each its buyer\'s');
  assert.ok(his.cost > 0 && hers.cost > 0, 'and each paid for its own');
  // each shelf holds the piece no more, and neither shows the other's purchase twice
  const without = seen.filter((/** @type {any} */ it) => it !== last);
  assert.deepEqual(await shelf(A, 4), without);
  assert.deepEqual(await shelf(B, 4), without);
  assert.equal((await buy(A, 5)).no, 'source', 'his last was his once');
  // a third, who bought nothing, is shown the shelf they were shown
  assert.deepEqual(await shelf(C), seen);
  // one of another level is shown the place's roll at her own level, on the place's own dice
  const day = Math.floor(skyClassicMinutes(Date.now()) / 1440);
  const at30 = rollStock({ key: stockKey(SHOP, day, SHELF), seat: SHOP, day, s: SHELF, lv: 30, g: 'male' });
  assert.deepEqual(await shelf(D), plain(at30.items));
});
