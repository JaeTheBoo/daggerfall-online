// A place's stock through the homes (server/src/characterHome.js `_roll`, `_pack`; game-server/src/stock.js): two
// characters in one shop are shown the same list, rolled by the game server's own code, and each buys from a copy
// of its own. Over the real vault and account service, the real stock and the real roll.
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
import { yardStock } from '../../src/systems/merchantYards.js';
import { horseCareRules } from '../../src/systems/upkeep/upkeepSwitch.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4242.7';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };
const COUNTER = { k: 'shelf', i: 0, bt: BUILDING_TYPES.GeneralStore };

/** Two characters seated in one shop, their homes asking one stock. `down` makes the stock unreachable. */
async function shop(claims = 'on', items = /** @type {any[]} */ ([])) {
  const A = await standHome(claims, { items, goldPieces: 100_000 });
  const B = await standHome(claims, { items: [], goldPieces: 100_000 }, { beside: A, name: 'Brenna' });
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

test('home stock: two characters are shown one list, and each buys a piece of it from a copy of its own', async () => {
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
  // his shelf is whole, he buys the piece too, and his shelf holds it no more
  assert.deepEqual((await rolled(A, [SHELF], 3)).ls, a.ls);
  await A.send({ t: 'pack', q: 4, as: [{ i: U(2), k: 'find', it: piece }] });
  assert.match(A.ws.last('packed').rs[0].uid, /^[0-9a-f]{16}$/);
  assert.notEqual(A.ws.last('packed').rs[0].uid, got.uid);
  await A.send({ t: 'pack', q: 5, as: [{ i: U(5), k: 'find', it: piece }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(5), no: 'source' }]);
  // a page that names her piece's id on a shelf's piece of its own is given an id of the home's making
  const other = (await rolled(A, [SHELF], 6)).ls[0].find((/** @type {any} */ it) => !stacks(it));
  await A.send({ t: 'pack', q: 7, as: [{ i: U(6), k: 'find', it: { ...other, uid: got.uid } }] });
  const named = A.ws.last('packed').rs[0];
  assert.match(named.uid, /^[0-9a-f]{16}$/);
  assert.notEqual(named.uid, got.uid, 'never the id the piece of another character holds');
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
  assert.deepEqual([A.ws.last('packed').rs[0].most, A.ws.last('packed').rs[0].cost > 0], [total, true]);
  await A.send({ t: 'pack', q: 3, as: [{ i: U(2), k: 'find', it: { ...bread, stackCount: 1 }, n: total + 1 }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(2), most: total, no: 'source' }]);
  // her counter is her own: whole, though he bought all of its bread
  assert.deepEqual((await rolled(B, [COUNTER])).ls[0], list);
  await B.send({ t: 'pack', q: 2, as: [{ i: U(2), k: 'find', it: { ...bread, stackCount: 1 }, n: 1 }] });
  assert.equal(B.ws.last('packed').rs[0].most, 1);
  // rations never sell out: both take a full stack
  for (const X of [A, B]) {
    await X.send({ t: 'pack', q: 3, as: [{ i: U(3), k: 'find', it: { ...rations, stackCount: 1 }, n: rations.stackCount }] });
    assert.equal(X.ws.last('packed').rs[0].most, rations.stackCount);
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

test('home stock: a shelf\'s piece is paid for with gold the home takes from its own count - the most of the stock\'s floor and what the page paid - and it never sells for more than that', async () => {
  const { A, B, rolled } = await shop();
  const held = (/** @type {any} */ X) => X.home._goldHeld(X.home.held);
  const singles = (await rolled(A, [SHELF])).ls[0].filter((/** @type {any} */ it) => !stacks(it));
  const dear = singles.reduce((/** @type {any} */ a, /** @type {any} */ b) => (b.value > a.value ? b : a));
  // the page names no price: the home takes the stock's floor, which is some of the piece's worth and never none
  await A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: dear, at: 'shelf:1' }] });
  const floor = A.ws.last('packed').rs[0].cost;
  assert.ok(floor > 0 && floor < dear.value, String(floor));
  assert.equal(held(A), 100_000 - floor);
  // the page paid more than the floor: the home takes what the page paid
  const other = singles.find((/** @type {any} */ it) => it !== dear);
  await A.send({ t: 'pack', q: 3, as: [{ i: U(2), k: 'find', it: other, at: 'shelf:1', pay: 5000 }] });
  const got = A.ws.last('packed').rs[0];
  assert.deepEqual([got.cost, held(A)], [5000, 100_000 - floor - 5000]);
  // sold again, the dear piece's sale has no more room than the home took for it, whatever it is worth
  await A.send({ t: 'pack', q: 4, of: [{ uid: A.ws.all('packed').at(-2).rs[0].uid, sold: 1 }] });
  assert.equal(heldOf(A.home.held.heldClock).cb.sr[0], Math.min(floor, itemWorth(dear)));
  // a character who does not hold the gold gets no piece: it stays on the shelf, and nothing is taken
  const C = await standHome('on', { items: [], goldPieces: 0 }, { beside: A, name: 'Corvin' });
  await C.home._seat(SHOP, true);
  const left = (await rolled(C, [SHELF])).ls[0].filter((/** @type {any} */ it) => !stacks(it));
  await C.send({ t: 'pack', q: 2, as: [{ i: U(3), k: 'find', it: left[0], at: 'shelf:1' }] });
  assert.deepEqual([C.ws.last('packed').rs, Object.keys(C.home.held.flags ?? {})], [[{ i: U(3), no: 'gold' }], ['item-gold']]);
  assert.equal((await rolled(B, [SHELF], 9)).ls[0].length, singles.length + (await rolled(B, [SHELF], 10)).ls[0].filter(stacks).length, 'what he bought is off his shelf alone');
  // a stranger's cupboard costs nothing
  const cupboard = (await rolled(B, [{ k: 'house', i: 0, bt: BUILDING_TYPES.House1 }], 11)).ls[0];
  if (cupboard.length) {
    await B.send({ t: 'pack', q: 12, as: [{ i: U(4), k: 'find', it: cupboard[0], ...(stacks(cupboard[0]) ? { n: cupboard[0].stackCount ?? 1 } : {}), at: 'house:0' }] });
    assert.deepEqual([B.ws.last('packed').rs[0].cost, held(B)], [undefined, 100_000]);
  }
});

test("home stock: a cart bought at a town's wagon yard is the home's to accept and to charge for, in the street, with no list ever shown", async () => {
  const { A, at } = await shop();
  await A.home._seat(SHOP, false);
  await A.home._seat('town:m4242', true);
  const day = Math.floor((await import('../../src/net/skyLaw.js')).skyClassicMinutes(Date.now()) / 1440);
  const cart = asOnlinePage(() => yardStock('transport', { mapId: 4242, day, online: true, priced: !!horseCareRules() }))[0];
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: { ...cart, counterBought: true, counterPaid: 400 }, pay: 400 }] });
  const got = A.ws.last('packed').rs[0];
  assert.match(got.uid, /^[0-9a-f]{16}$/);
  assert.deepEqual([got.cost >= 400, A.home._goldHeld(A.home.held), A.home.held.flags ?? null, at.asks > 0], [true, 100_000 - got.cost, null, true]);
  // a cart no yard sells is nobody's
  await A.send({ t: 'pack', q: 2, as: [{ i: U(2), k: 'find', it: { ...cart, material: 9, maxCondition: 99999 } }] });
  assert.equal(A.ws.last('packed').rs[0].uid, undefined);
});
