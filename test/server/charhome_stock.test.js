// A place's stock through the homes (server/src/characterHome.js `_roll`, `_pack`; game-server/src/stock.js): two
// characters in one shop are shown the same list, rolled by the game server's own code, and a piece of it is one
// character's alone. Over the real vault and account service, the real stock and the real roll.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { isEndlessStock } from '../../src/systems/shopStock.js';
import { stacks, stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { itemWorth } from '../../src/systems/item/itemLaw.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4242.7';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };
const COUNTER = { k: 'shelf', i: 0, bt: BUILDING_TYPES.GeneralStore };

/** Two characters seated in one shop, their homes asking one stock. `down` makes the stock unreachable. */
async function shop(claims = 'on', items = /** @type {any[]} */ ([])) {
  const A = await standHome(claims, { items });
  const B = await standHome(claims, { items: [] }, { beside: A, name: 'Brenna' });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  const at = { down: false, asks: 0 };
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      at.asks += 1;
      if (at.down || !req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  for (const X of [A, B]) await X.home._seat(SHOP, true);
  const rolled = async (/** @type {any} */ X, /** @type {any[]} */ s, q = 1) => {
    await X.send({ t: 'roll', q, s });
    return X.ws.last('rolled');
  };
  return { A, B, at, rolled };
}

test('home stock: two characters are shown one list, and a piece of it is the first taker\'s alone', async () => {
  const { A, B, rolled } = await shop();
  const a = await rolled(A, [SHELF]);
  const b = await rolled(B, [SHELF]);
  assert.deepEqual([a.ok, a.seat, a.ls.length], [true, SHOP, 1]);
  assert.ok(a.ls[0].length > 3, 'an armorer\'s shelf holds pieces');
  assert.deepEqual(b.ls, a.ls, 'the same list for both');
  const piece = a.ls[0].find((/** @type {any} */ it) => !stacks(it));
  // she buys it: it arrives in her pack with her own marks, and her home gives it an id
  await B.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: { ...piece, counterBought: true, counterPaid: 55 } }] });
  const got = B.ws.last('packed').rs[0];
  assert.match(got.uid, /^[0-9a-f]{16}$/);
  assert.equal(B.home.held.flags ?? null, null);
  // he is shown the shelf without it, and the copy his page still holds is refused
  assert.equal((await rolled(A, [SHELF], 3)).ls[0].length, a.ls[0].length - 1);
  await A.send({ t: 'pack', q: 4, as: [{ i: U(2), k: 'find', it: piece }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(2), no: 'source' }]);
  // nor is a piece no list holds anybody's
  await B.send({ t: 'pack', q: 5, as: [{ i: U(3), k: 'find', it: { ...piece, material: 9, enchantments: [{ type: 1 }] } }] });
  assert.equal(B.ws.last('packed').rs[0].no !== undefined, true);
  const kept = await B.checkpoint({ ...B.kept(), items: [{ ...piece, uid: got.uid }] });
  assert.deepEqual(kept.items.map((/** @type {any} */ it) => it.uid), [got.uid], 'hers at the save');
});

test('home stock: a stack is taken by its count, what never sells out is always there, and no seat is no list', async () => {
  const { A, B, rolled } = await shop();
  const list = (await rolled(A, [COUNTER])).ls[0];
  const rations = list.find((/** @type {any} */ it) => (it.stackCount ?? 1) > 50);
  const bread = list.find((/** @type {any} */ it) => stacks(it) && !isEndlessStock(it) && !(it.group === 'Weapons' && it.templateIndex === ARROW_TEMPLATE));
  const total = list.filter((/** @type {any} */ it) => stackKeyOf(it) === stackKeyOf(bread)).reduce((/** @type {number} */ n, /** @type {any} */ it) => n + (it.stackCount ?? 1), 0);
  // every piece of one kind on the shelf, and not one more
  await A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: { ...bread, stackCount: 1 }, n: total }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(1), most: total }]);
  await B.send({ t: 'pack', q: 2, as: [{ i: U(2), k: 'find', it: { ...bread, stackCount: 1 }, n: 1 }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(2), most: 0, no: 'source' }]);
  // rations never sell out: both take a full stack
  for (const X of [A, B]) {
    await X.send({ t: 'pack', q: 3, as: [{ i: U(3), k: 'find', it: { ...rations, stackCount: 1 }, n: rations.stackCount }] });
    assert.deepEqual(X.ws.last('packed').rs, [{ i: U(3), most: rations.stackCount }]);
  }
  // out of the shop there is no list to ask for, and nothing a list explains
  await A.home._seat(SHOP, false);
  assert.deepEqual([(await rolled(A, [COUNTER], 4)).ok, A.ws.last('rolled').why], [false, 'seat']);
});

test('home stock: a stock that does not answer leaves the piece where it stands, to be asked again; where the home only watches, it is counted', async () => {
  const { A, at, rolled } = await shop();
  const piece = (await rolled(A, [SHELF])).ls[0].find((/** @type {any} */ it) => !stacks(it));
  at.down = true;
  assert.equal((await rolled(A, [SHELF], 2)).why, 'stock');
  await A.send({ t: 'pack', q: 3, as: [{ i: U(1), k: 'find', it: piece }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(1), no: 'wait' }]);
  at.down = false;
  await A.send({ t: 'pack', q: 4, as: [{ i: U(1), k: 'find', it: piece }] });
  assert.match(A.ws.last('packed').rs[0].uid, /^[0-9a-f]{16}$/);
  // log only: a piece no list holds is accepted and counted, a piece of the list is accepted with no word
  const L = await shop('log');
  const shown = (await L.rolled(L.A, [SHELF])).ls[0].filter((/** @type {any} */ it) => !stacks(it));
  await L.A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: shown[0] }] });
  assert.equal(L.A.home.held.flags ?? null, null);
  await L.A.send({ t: 'pack', q: 3, as: [{ i: U(2), k: 'find', it: { group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1 } }] });
  assert.deepEqual(Object.keys(L.A.home.held.flags ?? {}), ['log-item-find']);
});

test('home stock: a sale goes through the home - the sold piece is the seller\'s no more at once, and its worth is all the sale\'s gold is paid from', async () => {
  const sword = { group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1 };
  const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
  const A = await standHome('on', { items: [sword, arrows(40)], goldPieces: 100 });
  const B = await standHome('on', { items: [] }, { beside: A, name: 'Brenna' });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = { fetch: async (/** @type {Request} */ req) => new Response(JSON.stringify((await stock.ask(await req.json())).body)) };
  for (const X of [A, B]) await X.home._seat(SHOP, true);
  const his = A.kept().items.find((/** @type {any} */ it) => !stacks(it));
  const worth = itemWorth(his);
  const K = stackKeyOf(arrows(1));
  // a sale's gold with nothing sold waits, and gives the purse no room
  await A.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'sale', c: 50 }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(1), c: 0, why: 'wait' }]);
  // he sells the sword and thirty arrows at the counter
  await A.send({ t: 'pack', q: 2, of: [{ uid: his.uid, sold: 1 }, { key: K, n: 30, sold: 1, it: arrows(1) }] });
  assert.equal(A.ws.last('packed').ok, true);
  const room = worth + itemWorth(arrows(30));
  assert.deepEqual(heldOf(A.home.held.heldClock).cb.sr[0], room);
  // the sale's gold is paid up to their worth, and not a coin past it
  await A.send({ t: 'gain', q: 3, cs: [{ i: U(1), k: 'sale', c: 50 }, { i: U(2), k: 'sale', c: room }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(1), c: 50 }, { i: U(2), c: 0, why: 'wait' }]);
  const kept = await A.checkpoint({ ...A.kept(), items: [arrows(10)], goldPieces: 150 });
  assert.deepEqual([kept.items.map((/** @type {any} */ it) => it.uid ?? it.stackCount), kept.goldPieces, A.home.held.flags ?? null], [[10], 150, null], 'the gold stands at his save, with no word');
  // a page that still shows what it sold is held to what he has left
  const forged = await A.checkpoint({ ...A.kept(), items: [his, arrows(40)], goldPieces: 150 });
  assert.deepEqual(forged.items.map((/** @type {any} */ it) => it.uid ?? it.stackCount), [10]);
  // a sold piece goes nowhere: no shelf holds it, and nobody else has it
  await B.send({ t: 'roll', q: 1, s: [{ k: 'shelf', i: 0, bt: BUILDING_TYPES.Armorer }] });
  assert.equal(B.ws.last('rolled').ls[0].some((/** @type {any} */ it) => it.uid === his.uid), false);
  // a piece he never held gives no room
  await A.send({ t: 'pack', q: 4, of: [{ uid: U(99), sold: 1 }, { key: K, n: 500, sold: 1, it: arrows(1) }] });
  assert.equal(heldOf(A.home.held.heldClock).cb.sr[0], room - 50);
  assert.deepEqual(Object.keys(A.home.held.flags ?? {}).sort(), ['item-piece', 'item-stack'], 'the forged save alone was counted');
});
