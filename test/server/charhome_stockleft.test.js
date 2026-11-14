// A piece bought off a shelf just before the door is taken off the shelf of the building it was bought in, though
// the pack's word reaches the home after the relay told the leave (server/src/homeLeftRooms.js, characterHome.js).
// Only a building the character sat in and left a moment ago. Through the real home, the real stock and the real roll.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { STOCK_LEFT_MS, STOCK_LEFT_MAX, roomsLeft, leftSeatsOf, askLeftRooms } from '../../server/src/homeLeftRooms.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4343.9';
const OTHER = 'interior:m4343.10';
const TOWN = 'town:m4343';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };

/** A home in the shop over the real stock, and a page's roll and buy of its shelf. */
async function stood() {
  const A = await standHome('on', { items: [], goldPieces: 100_000 });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  await A.home._seat(SHOP, true);
  let q = 0;
  const shelf = async () => {
    await A.send({ t: 'roll', q: ++q, s: [SHELF] });
    const r = A.ws.last('rolled');
    assert.equal(r.ok, true, JSON.stringify(r));
    return r.ls[0];
  };
  const buy = async (/** @type {any} */ it) => {
    const i = ++q;
    await A.send({ t: 'pack', q: i, as: [{ i: U(i), k: 'find', it: { ...it, counterBought: true, counterPaid: 50 }, at: 'shelf:1', pay: 50 }] });
    return A.ws.last('packed').rs[0];
  };
  /** Out of the shop's door into the town's streets, as the relay tells it. */
  const out = async () => {
    await A.home._seat(TOWN, true);
    await A.home._seat(SHOP, false);
  };
  return { A, shelf, buy, out };
}

test('stock left: a piece bought just before the door is the buyer\'s, paid for, and off the shelf of the shop it was bought in', async () => {
  const { A, shelf, buy, out } = await stood();
  const seen = await shelf();
  const piece = seen.find((/** @type {any} */ it) => !stacks(it));
  assert.ok(piece, "an armorer's shelf holds a single piece");
  await out();
  const r = await buy(piece);
  assert.match(r.uid, /^[0-9a-f]{16}$/, JSON.stringify(r));
  assert.ok(r.cost > 0, 'paid for');
  assert.deepEqual(A.home.held.flags ?? {}, {});
  // back inside, the shelf holds it no more
  await A.home._seat(SHOP, true);
  assert.deepEqual(await shelf(), seen.filter((/** @type {any} */ it) => it !== piece));
});

test('stock left: a shop left past the window, another shop, or none left gives nothing up', async () => {
  const { A, shelf, buy, out } = await stood();
  const seen = await shelf();
  const pieces = seen.filter((/** @type {any} */ it) => !stacks(it));
  assert.ok(pieces.length >= 2, 'two single pieces');
  await out();
  A.home.leftRooms.set(SHOP, Date.now() - STOCK_LEFT_MS - 1000);
  assert.equal((await buy(pieces[0])).no, 'source', 'left too long ago');
  // another shop left a moment ago is asked, and it never showed the piece: the piece is refused
  A.home.leftRooms.clear();
  A.home.leftRooms.set(OTHER, Date.now());
  assert.equal((await buy(pieces[1])).no, 'source', 'another shop');
  // and the shop the character never left is never asked
  A.home.leftRooms.clear();
  assert.equal((await buy(pieces[1])).no, 'source', 'no shop left');
});

test('stock left: the buildings kept are the newest few left, a building sat in again is let go, and a search is never asked again', async () => {
  let left = new Map();
  for (let n = 0; n < STOCK_LEFT_MAX + 2; n++) left = roomsLeft(left, `interior:m1.${n}`, false, 1000 + n);
  assert.equal(left.size, STOCK_LEFT_MAX);
  assert.deepEqual(leftSeatsOf(left, null, 1000 + STOCK_LEFT_MAX + 1).slice(0, 2), [`interior:m1.${STOCK_LEFT_MAX + 1}`, `interior:m1.${STOCK_LEFT_MAX}`], 'the newest first');
  left = roomsLeft(left, `interior:m1.${STOCK_LEFT_MAX + 1}`, true, 2000);
  assert.equal(left.has(`interior:m1.${STOCK_LEFT_MAX + 1}`), false, 'sat in again');
  assert.equal(roomsLeft(new Map(), TOWN, false, 1).size, 0, 'a town is no building');
  assert.deepEqual(leftSeatsOf(new Map([[SHOP, 0]]), SHOP, 1), [], 'the seat it is asked at already');
  assert.deepEqual(leftSeatsOf(new Map([[SHOP, 0]]), null, STOCK_LEFT_MS + 1), [], 'past the window');
  /** @type {any[]} */
  const asked = [];
  const wants = [
    { ask: { p: 'a', at: 'shelf:1' }, got: /** @type {boolean | null} */ (false), cost: 0 },
    { ask: { p: 'b', at: 'search:3' }, got: /** @type {boolean | null} */ (false), cost: 0 },
    { ask: { p: 'c', at: 'shelf:0' }, got: /** @type {boolean | null} */ (false), cost: 70 },
    { ask: { p: 'd' }, got: /** @type {boolean | null} */ (true), cost: 30 },
    { ask: { p: 'e', at: 'house:2' }, got: /** @type {boolean | null} */ (null), cost: 0 },
  ];
  await askLeftRooms(wants, [SHOP], async (seat, take, gold) => (asked.push({ seat, take: take.map((t) => t.p), gold }), { ok: true, got: [true], cost: [40] }), 100);
  assert.deepEqual(asked, [{ seat: SHOP, take: ['a'], gold: 70 }], "a shelf's piece alone, with the gold the frame's takes left");
  assert.deepEqual([wants[0].got, wants[0].cost], [true, 40]);
});
