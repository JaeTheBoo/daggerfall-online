// The page's side of a place's stock (src/systems/stockLists.js) against the real home, the real stock and the real
// roll: a shop's shelf holds the server's list, a piece bought is the buyer's by the home's word, what another took
// leaves the shelf at the next open, and a piece two bought is the first one's, the other's gold given back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks, printOf } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { setPackHome, packRead } from '../../src/systems/packWatch.js';
import { setStockHome, stockEnter, stockMount, isServerStock, stockPending, stockServed } from '../../src/systems/stockLists.js';
import { stockShopShelf, stockHouseContainer, needsRestock, dayShelf, guildSource } from '../../src/systems/shopStock.js';
import { raiseContainerLootSpawned } from '../../src/systems/containerLoot.js';
import { mintInteriorShared, interiorLootRoll, interiorLootAside } from '../../src/world/interior/interiorShared.js';
import { standHome, skew } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4242.7';
const ARMORER = { buildingType: BUILDING_TYPES.Armorer, quality: 12 };
const TODAY = 405_123;
// The stock's own day is the fixture's: the day's dice choose the pieces, and on a day whose only unlike piece costs
// more than she holds the server rightly refuses her.
const STOCK_AT = 1_794_268_800_000;
const settle = async () => {
  for (let n = 0; n < 12; n++) await new Promise((r) => setImmediate(r));
};

/** A page in a shop over its real home, another character's home beside it, and one stock both homes ask. */
async function stood(claims = 'on') {
  const A = await standHome(claims, { items: [], goldPieces: 500 });
  const B = await standHome(claims, { items: [] }, { beside: A, name: 'Brenna' });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))), clock: () => STOCK_AT + skew.ms });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  const entity = { items: [], wagonItems: [], bagItems: [], goldPieces: 500, gender: 'male' };
  let q = 0;
  const answered = async (/** @type {any} */ frame, /** @type {string} */ t) => {
    const n = ++q;
    await A.send({ ...frame, q: n });
    return A.ws.frames.find((g) => g.t === t && g.q === n);
  };
  const session = {
    pack: async (/** @type {any} */ asks) => {
      const f = await answered({ t: 'pack', ...asks }, 'packed');
      return f?.ok ? { ok: true, rs: f.rs ?? [], us: f.us ?? [] } : { ok: false, why: f?.why ?? 'timeout' };
    },
    roll: async (/** @type {any[]} */ s, /** @type {string} */ g) => {
      const f = await answered({ t: 'roll', s, g }, 'rolled');
      return f?.ok ? { ok: true, seat: f.seat, ls: f.ls } : { ok: false, why: f?.why ?? 'timeout' };
    },
  };
  /** @type {(() => void)[]} */
  const timers = [];
  setPackHome(session, entity, { later: () => {} });
  setStockHome(session, entity, { later: (fn) => timers.push(fn) });
  return { A, B, entity, timers };
}

/** The interior host's shelf arm (scenes/worldModes.js openShelf): the day's restock, as it writes it. */
function openShelf(/** @type {any} */ shelf, /** @type {number} */ i, /** @type {any} */ entity) {
  const fresh = needsRestock(shelf, TODAY);
  if (fresh) {
    shelf.stockedDate = TODAY;
    shelf.items = raiseContainerLootSpawned({ containerType: 4, items: stockShopShelf(ARMORER, entity, { shelfIndex: i }), ...ARMORER, luck: 50 });
  }
  return fresh;
}

test('stock lists: a shelf holds the server\'s list; a piece bought is the buyer\'s; what another took leaves the shelf, and a piece two bought is the first one\'s', async () => {
  const { A, B, entity } = await stood();
  for (const X of [A, B]) await X.home._seat(SHOP, true);
  const ctx = { shelves: [{}, {}], containers: [] };
  const bag = mintInteriorShared(SHOP, {}, ARMORER);
  interiorLootAside(ctx, bag);
  await settle();
  const shelf = ctx.shelves[1];
  assert.equal(openShelf(shelf, 1, entity), true);
  assert.equal(isServerStock(shelf.items) && !stockPending(shelf.items), true);
  await B.send({ t: 'roll', q: 1, s: [{ k: 'shelf', i: 1, bt: ARMORER.buildingType }] });
  assert.deepEqual(JSON.parse(JSON.stringify(shelf.items)), B.ws.last('rolled').ls[0], 'the list the other character is shown');
  const singles = shelf.items.filter((/** @type {any} */ it) => !stacks(it));
  // he buys one: off the shelf, marked by the counter, into his pack, and his home gives it an id
  const bought = singles[0];
  shelf.items.splice(shelf.items.indexOf(bought), 1);
  Object.assign(bought, { counterBought: true, counterPaid: 40 });
  entity.goldPieces -= 40;
  entity.items.push(bought);
  assert.equal(await packRead(), 1);
  assert.match(bought.uid, /^[0-9a-f]{16}$/);
  // she takes another: at his next open but one the shelf holds it no more (the open between asks the server)
  // one no other piece of the shop is like: two shelves of one shop hold pieces alike
  await B.send({ t: 'roll', q: 3, s: [{ k: 'shelf', i: 0, bt: ARMORER.buildingType }] });
  const others = [...B.ws.last('rolled').ls[0], ...singles].map(printOf);
  const hers = singles.find((/** @type {any} */ it) => it !== bought && others.filter((p) => p === printOf(it)).length === 1);
  await B.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: JSON.parse(JSON.stringify(hers)), at: 'shelf:1' }] });
  assert.match(B.ws.last('packed').rs[0].uid, /^[0-9a-f]{16}$/);
  skew.ms += 5000;
  const before = shelf.items.length;
  assert.equal(openShelf(shelf, 1, entity), false);
  assert.equal(shelf.items.length, before);
  await settle();
  assert.equal(openShelf(shelf, 1, entity), false, 'no whole restock: what he sold or moved on it stays');
  assert.deepEqual([shelf.items.length, shelf.items.includes(hers)], [before - 1, false]);
  // a copy of her piece he bought off a stale shelf is hers, not his: out of his pack, and his gold back
  const stale = { ...JSON.parse(JSON.stringify(hers)), counterBought: true, counterPaid: 55 };
  entity.goldPieces -= 55;
  entity.items.push(stale);
  await packRead();
  assert.deepEqual([entity.items.includes(stale), entity.goldPieces], [false, A.home._goldHeld(A.home.held)], 'his purse is the home\'s count: what the first piece cost, and nothing for the one refused');
  assert.ok(entity.goldPieces <= 460 && entity.goldPieces > 0);
  assert.deepEqual(Object.keys(A.home.held.flags ?? {}), ['item-source']);
});

test('stock lists: a list not come yet is handed empty and fills as it comes; a cupboard takes the server\'s list; with no home the page rolls', async () => {
  const { A, entity, timers } = await stood();
  const ctx = { shelves: [{}], containers: [{ modelIdNum: 41_012 }] };
  const bag = mintInteriorShared(SHOP, {}, ARMORER);
  interiorLootAside(ctx, bag);
  await settle();
  // the relay has not told the home the building yet: the shelf opens empty, and is no one's roll
  openShelf(ctx.shelves[0], 0, entity);
  const list = ctx.shelves[0].items;
  assert.deepEqual([list.length, stockPending(list), isServerStock(list)], [0, true, true]);
  const rolled = stockHouseContainer({ buildingType: BUILDING_TYPES.House1, record: 12 }, entity);
  assert.equal(interiorLootRoll(ctx, 'container:0', rolled, bag, TODAY), true, 'held: nothing is shown this press');
  assert.equal(rolled.length, 0);
  // once it has, the asks go again: the list fills where it stands
  await A.home._seat(SHOP, true);
  for (const fn of timers.splice(0)) fn();
  await settle();
  assert.equal(ctx.shelves[0].items, list);
  assert.deepEqual([list.length > 3, stockPending(list), isServerStock(list)], [true, false, true]);
  const again = [{ group: 'Weapons', templateIndex: 113 }];
  assert.equal(interiorLootRoll(ctx, 'container:0', again, bag, TODAY), false);
  assert.equal(again.some((/** @type {any} */ it) => it.templateIndex === 113 && it.group === 'Weapons' && Object.keys(it).length === 2), false, 'the page\'s roll is gone, the server\'s list stands');
  // no home: the page's own roll, as offline
  setStockHome(null);
  assert.equal(stockServed(), false);
  const own = stockShopShelf(ARMORER, entity, { shelfIndex: 0 });
  assert.deepEqual([own.length > 3, isServerStock(own)], [true, false]);
});

test('stock lists: a guild\'s shelf is the server\'s list for this character, and a shelf that is no guild service is the page\'s own', async () => {
  const { A, B, entity } = await stood();
  for (const X of [A, B]) await X.home._seat(SHOP, true);
  const hall = { buildingType: BUILDING_TYPES.GuildHall, quality: 14 };
  const bag = mintInteriorShared(SHOP, {}, hall);
  interiorLootAside({ shelves: [], containers: [] }, bag);
  await settle();
  assert.deepEqual([guildSource('BuySoulgems'), guildSource('BuyPotions'), guildSource('BuyMagicItems|1|9|0'), guildSource('Repairs')], [{ k: 'guild', i: 0 }, { k: 'guild', i: 1 }, { k: 'guild', i: 3 }, null]);
  const store = {};
  const shelf = dayShelf(store, 'BuyPotions', 1440 * 7, () => [{ group: 'Weapons', templateIndex: 113 }]);
  assert.deepEqual([isServerStock(shelf.items), shelf.items.length > 0, store.BuyPotions], [true, true, shelf]);
  await B.send({ t: 'roll', q: 1, s: [{ k: 'guild', i: 1, bt: hall.buildingType }] });
  assert.deepEqual(JSON.parse(JSON.stringify(shelf.items)), B.ws.last('rolled').ls[0], 'the day\'s potions, the same for each character');
  // he buys one: his home takes the gold, and her shelf is whole still
  const potion = shelf.items[0];
  shelf.items.splice(0, 1);
  const paid = 300;
  Object.assign(potion, { counterBought: true, counterPaid: paid });
  entity.goldPieces -= paid * (potion.stackCount ?? 1);
  entity.items.push(potion);
  assert.equal(await packRead(), 1);
  assert.equal(entity.goldPieces, A.home._goldHeld(A.home.held));
  await B.send({ t: 'roll', q: 2, s: [{ k: 'guild', i: 1, bt: hall.buildingType }] });
  assert.equal(B.ws.last('rolled').ls[0].length, shelf.items.length + 1);
  // a shelf of the page's own
  const own = dayShelf({}, 'Other', 1440 * 7, () => [{ group: 'Weapons', templateIndex: 113 }]);
  assert.equal(isServerStock(own.items), false);
});
