// @ts-check
// The least a purchase costs (server/src/homeCounterFloor.js). A page that marks a counter's piece as bought for
// nothing is charged the least any counter could ask for it, in the mode where the home only watches too, or is refused
// the piece where the purse is short. An honest price, at any counter's terms, is never touched. Over a real home.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { counterFloors, COUNTER_LEAST_SHARE, YARD_LEAST_SHARE, COUNTER_FLOOR_FLAG } from '../../server/src/homeCounterFloor.js';
import { stacks, stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { placeChange, countGold } from '../../src/net/realm/homeChange.js';
import { realmLetterOfCredit } from '../../src/net/realm/realmGoldLaw.js';
import { counterPriceOf } from '../../src/systems/counterPrice.js';
import { markCounterBought, tradeCost, getTradePrice } from '../../src/systems/tradeModes.js';
import { HOLIDAYS } from '../../src/systems/holidayTables.js';
import { TOWN_FACTOR_FLOOR } from '../../src/net/townEconLaw.js';
import { yardStock, YARD_QUALITY, YARD_PRICE_INDEX } from '../../src/systems/merchantYards.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { seededRolls } from '../../src/systems/seededRolls.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** A cell of the Bay's open country and one far past the Bay's own map, where a town's yards stand alike. */
const CELLS = ['world:20,9', 'world:160,40'];
/** The least a region's price index falls to (shopStock.js priceWalkStep). */
const INDEX_LEAST = 250;
const BEST = { mercantile: 100, personality: 100 };

const bought = (/** @type {any} */ item, /** @type {number} */ paid, value = item.value) => ({ ...item, counterBought: true, counterPaid: paid, counterValue: value });
const longsword = (/** @type {number} */ value) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 0, value, currentCondition: 100, maxCondition: 100, stackCount: 1 });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, value: 1, stackCount: n });
const yardOf = (/** @type {string} */ kind) => asOnlinePage(() => yardStock(kind, { mapId: 4242, day: 100, online: true, priced: true }));
const cartOf = () => yardOf('transport').find((/** @type {any} */ it) => !stacks(it) && it.value > 1000);

/** A home that asks a real shop stock what it holds, holding `gold`. @param {string} mode @param {number} gold */
async function homeWithStock(mode, gold) {
  const A = await standHome(mode, { items: [], goldPieces: gold });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const answer = await stock.ask(await req.json());
      return new Response(JSON.stringify(answer.body), { status: answer.status });
    },
  };
  return A;
}

/** The arrivals and asks a page's purchase of `items` makes of a home that holds none of them. */
function frameOf(/** @type {any[]} */ items) {
  const arrivals = items.map((it, i) => {
    const n = it.stackCount ?? 1;
    const pay = (it.counterPaid ?? 0) * n;
    return { i: U(i + 1), k: 'find', it: { ...it, stackCount: 1 }, ...(stacks(it) ? { n } : {}), ...(pay > 0 ? { pay } : {}) };
  });
  const asks = arrivals.map((a) => ({ i: a.i, ask: stacks(a.it) ? { s: stackKeyOf(a.it), n: a.n } : { p: 'x' } }));
  return { arrivals, asks };
}
const chargesOf = (/** @type {any[]} */ items, gold = 1e9) => {
  const { arrivals, asks } = frameOf(items);
  return counterFloors(arrivals, asks, [], gold);
};

test('the least shares stand under every price a counter can ask, a stack\'s and a yard\'s too (mutants: either share raised)', () => {
  const index = Math.round(INDEX_LEAST * TOWN_FACTOR_FLOOR);
  for (let value = 1; value < 60_000; value = value < 1500 ? value + 1 : Math.ceil(value * 1.03))
    for (const n of [1, 3, 20, 100]) {
      const asked = counterPriceOf('Buy', { ...longsword(value), stackCount: n }, { quality: 1, priceAdjustment: index, holidayId: HOLIDAYS.Merchants_Festival, ...BEST });
      assert.ok(Math.max(n, Math.floor(value * n * COUNTER_LEAST_SHARE)) <= asked, `${n} of value ${value} at ${asked}`);
      if (n > 1) continue;
      const yard = counterPriceOf('Buy', longsword(value), { quality: YARD_QUALITY, priceAdjustment: YARD_PRICE_INDEX, holidayId: HOLIDAYS.Merchants_Festival, ...BEST });
      assert.ok(Math.floor(value * YARD_LEAST_SHARE) <= yard, `a yard's of value ${value} at ${yard}`);
    }
});

test('a lot bought at any counter\'s honest price is never charged, however it is mixed (mutants: each piece weighed alone; the value read off the piece as it is now; only what the page paid read)', () => {
  const dice = seededRolls('counter floor');
  const whole = (/** @type {number} */ least, /** @type {number} */ most) => least + Math.floor(dice() * (most - least + 1));
  let cheapBesideDear = 0;
  for (let round = 0; round < 3000; round++) {
    const lot = Array.from({ length: whole(1, 4) }, () => (dice() < 0.4 ? arrows(whole(1, 2000)) : longsword(whole(1, 4000))));
    const quality = whole(1, 20);
    const price = asOnlinePage(() => {
      const asked = tradeCost('Buy', lot, { quality, priceAdjustment: whole(INDEX_LEAST, 2000), online: true });
      const paid = getTradePrice('Buy', asked.cost, quality, { mercantile: whole(0, 100), personality: whole(0, 100) }, asked.pieces);
      markCounterBought(lot, { online: true, price: paid });
      return paid;
    });
    // the marks round each share down, so a lot told whole may read a few gold under what it cost
    const told = lot.reduce((sum, it) => sum + /** @type {any} */ (it).counterPaid * it.stackCount, 0);
    assert.ok(told <= price);
    if (lot.length > 1 && lot.some((it) => /** @type {any} */ (it).counterPaid === 1 && it.value > 100)) cheapBesideDear++;
    // one kind of arrow is one arrival, as a pack holds one stack of it
    const quivers = lot.filter(stacks);
    if (quivers.length > 1) continue;
    const { charges, short } = chargesOf(lot, price);
    assert.deepEqual([[...charges], [...short]], [[], []], JSON.stringify({ lot, quality, price }));
  }
  assert.ok(cheapBesideDear > 0, 'a dear piece marked at one gold beside a quiver was among them (guard)');
  // a stack the home counts fewer of than the page does: the page pays for the pieces new to it, and owes no more
  const { arrivals, asks } = frameOf([bought(arrows(40), 1)]);
  assert.equal(counterFloors([{ ...arrivals[0], pay: 20 }], asks, [], 1e9).charges.size, 0);
  // work put into a piece since it was bought is no part of what a counter asked; a caravan names no price paid
  assert.equal(chargesOf([bought(longsword(20_000), 60, 100)]).charges.size, 0);
  const caravans = { ...longsword(500), counterBought: true, counterValue: 500 };
  assert.equal(chargesOf([caravans]).charges.size, 0);
  assert.equal(chargesOf([longsword(500)]).charges.size, 0, 'a found piece is no purchase');
});

test('a purchase marked at no price costs the least a counter asks: by its value, a yard\'s by the yard\'s, a gold a piece at the least', () => {
  const horse = yardOf('stable').find((/** @type {any} */ it) => !stacks(it));
  const cart = cartOf();
  const one = (/** @type {any} */ item) => [...chargesOf([item]).charges.values()][0];
  assert.equal(one(bought(cart, 0)).cost, Math.floor(cart.value * YARD_LEAST_SHARE));
  assert.equal(one(bought(horse, 0)).cost, Math.floor(horse.value * YARD_LEAST_SHARE));
  assert.equal(one(bought(longsword(4000), 0)).cost, 4000 * COUNTER_LEAST_SHARE);
  // what the page did pay is no part of what it owes
  assert.deepEqual([one(bought(longsword(4000), 100)).cost, one(bought(longsword(4000), 100)).owed], [140, 40]);
  assert.deepEqual(one(bought(arrows(300), 0)), { cost: 300, owed: 300, each: 1, key: stackKeyOf(arrows(1)), n: 300 });
  // the stock's own price stands where it is higher, and the gold is spent once
  const { arrivals, asks } = frameOf([bought(longsword(4000), 0), bought(longsword(2000), 0)]);
  const priced = counterFloors(arrivals, asks, [{ i: U(1), got: true, cost: 900 }], 950);
  assert.deepEqual([priced.charges.get(U(1))?.cost, [...priced.short]], [900, [U(2)]]);
});

for (const mode of ['log', 'on'])
  for (const cell of CELLS)
    test(`home, claims ${mode}, at ${cell}: arrows no list proves, told at no price, ${mode === 'log' ? 'cost a gold each, once' : 'are refused and cost nothing'}`, async () => {
      const quiver = arrows(20);
      const A = await homeWithStock(mode, 1000);
      await A.home._seat(cell, true);
      const frame = { t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: { ...bought(quiver, 0), stackCount: 1 }, n: 20 }] };
      await A.send(frame);
      const answer = A.ws.last('packed').rs[0];
      if (mode === 'on') {
        // nothing proves them, so they are refused and nothing is charged
        assert.deepEqual([answer.no, A.home._goldHeld(A.home.held)], ['source', 1000]);
        return;
      }
      assert.deepEqual([answer.most, answer.paid, answer.cost], [20, 1, undefined]);
      assert.equal(A.home._goldHeld(A.home.held), 980);
      assert.deepEqual(A.ws.last('own'), { t: 'own', n: A.home.held.owned.tn, c: -20 });
      assert.ok(A.home.held.flags[COUNTER_FLOOR_FLAG]);
      // asked again, as a page does whose answer was lost, it owes nothing more
      await A.send({ ...frame, q: 2 });
      assert.equal(A.home._goldHeld(A.home.held), 980);
    });

test('home, where it only watches: a cart told at no price is charged the yard\'s least, and no save brings the gold back (mutants: the watched home charges nothing; the change not told)', async () => {
  const cart = cartOf();
  const least = Math.floor(cart.value * YARD_LEAST_SHARE);
  const A = await standHome('log', { items: [], goldPieces: 30_000 });
  await A.home._seat(CELLS[0], true);
  const before = A.home.held.owned.tn;
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: bought(cart, 0) }] });
  const { uid, paid, cost } = A.ws.last('packed').rs[0];
  assert.match(uid, /^[0-9a-f]{16}$/, 'the piece is the character\'s');
  assert.deepEqual([paid, cost], [least, undefined]);
  // a save taken before the page heard the change still shows the gold: the home takes it off
  const page = { ...A.kept(), items: [{ ...bought(cart, 0), uid }], goldPieces: 30_000 };
  assert.equal((await A.checkpoint(page, before)).goldPieces, 30_000 - least);
  // the page's own save after it applied the change agrees, and is charged nothing more
  const own = A.ws.last('own');
  placeChange(page, own);
  assert.equal((await A.checkpoint(page)).goldPieces, 30_000 - least);
  assert.equal(A.ws.all('own').filter((/** @type {any} */ f) => f.c < 0).length, 1, 'charged once');
  // and the home that stands up after a restart holds it too
  const back = await A.restart();
  assert.equal(JSON.parse(back.home.held.save).goldPieces, 30_000 - least);
});

test('home, where it only watches: a purse that cannot pay the least gets no piece, and paper pays where the coin runs out (mutants: refused for nothing; the paper left)', async () => {
  const cart = cartOf();
  const least = Math.floor(cart.value * YARD_LEAST_SHARE);
  const poor = await standHome('log', { items: [], goldPieces: 1640 });
  await poor.home._seat(CELLS[0], true);
  await poor.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: bought(cart, 0) }, { i: U(2), k: 'find', it: { ...bought(arrows(1), 0) }, n: 30 }] });
  assert.deepEqual(poor.ws.last('packed').rs.map((/** @type {any} */ r) => [r.no ?? null, r.most ?? null]), [['gold', null], [null, 30]]);
  assert.equal(poor.home._goldHeld(poor.home.held), 1610, 'the arrows alone were paid for');
  assert.equal(poor.kept().items.some((/** @type {any} */ it) => it.templateIndex === cart.templateIndex), false);
  // a stack the purse cannot pay for goes back to the count the home holds
  await poor.send({ t: 'pack', q: 2, as: [{ i: U(3), k: 'find', it: { ...bought(arrows(1), 0) }, n: 5030 }] });
  assert.deepEqual(poor.ws.last('packed').rs, [{ i: U(3), no: 'gold', most: 30 }]);
  // 100 in coin and the rest in a letter of credit
  const banked = await standHome('log', { items: [realmLetterOfCredit(20_000)], goldPieces: 100 });
  await banked.home._seat(CELLS[0], true);
  await banked.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: bought(cart, 0) }] });
  assert.deepEqual([banked.ws.last('own').c, banked.ws.last('own').p], [-100, 100 - least]);
  assert.equal(banked.home._goldHeld(banked.home.held), 20_100 - least, 'both are off the home\'s count at once');
  const page = { ...banked.kept(), goldPieces: 100, items: [realmLetterOfCredit(20_000), { ...bought(cart, 0), uid: banked.ws.last('packed').rs[0].uid }] };
  placeChange(page, banked.ws.last('own'));
  const kept = countGold(await banked.checkpoint(page));
  assert.equal(kept.c + kept.p, 20_100 - least);
});

test('home, where it only watches: an honest buyer is asked nothing, at a yard and at a shelf the stock proves', async () => {
  const cart = cartOf();
  const A = await homeWithStock('log', 100_000);
  await A.home._seat(CELLS[0], true);
  // the best haggler on a festival's day: the least a yard asks
  const asked = counterPriceOf('Buy', cart, { quality: YARD_QUALITY, priceAdjustment: YARD_PRICE_INDEX, holidayId: HOLIDAYS.Merchants_Festival, ...BEST });
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: bought(cart, asked), pay: asked }] });
  assert.equal(A.ws.last('packed').rs[0].paid, undefined);
  assert.equal(A.home.held.flags?.[COUNTER_FLOOR_FLAG], undefined);
  assert.equal(A.ws.last('own'), undefined);
  // a shelf's piece at no price costs the stock's own floor, told as the same change
  await A.home._seat('interior:m4242.7', true);
  await A.send({ t: 'roll', q: 2, s: [{ k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer }] });
  const piece = A.ws.last('rolled').ls[0].filter((/** @type {any} */ it) => !stacks(it)).sort((/** @type {any} */ a, /** @type {any} */ b) => b.value - a.value)[0];
  const held = A.home._goldHeld(A.home.held);
  await A.send({ t: 'pack', q: 3, as: [{ i: U(2), k: 'find', it: bought(piece, 0), at: 'shelf:1' }] });
  const { paid } = A.ws.last('packed').rs[0];
  assert.ok(paid > piece.value * COUNTER_LEAST_SHARE, `the stock's floor, ${paid} of ${piece.value}`);
  assert.deepEqual([A.ws.last('own').c, A.home._goldHeld(A.home.held)], [-paid, held - paid]);
});

test('home: gold paid out is taken once, over a checkpoint that holds it and a restart (mutants: the copy left with it)', async () => {
  const A = await standHome('log', { items: [], goldPieces: 1000 });
  await A.send({ t: 'gain', q: 1, cs: [], sp: 300 });
  assert.equal(A.home._goldHeld(A.home.held), 700);
  assert.equal((await A.checkpoint({ ...A.kept(), goldPieces: 700 })).goldPieces, 700);
  const back = await A.restart();
  assert.equal(back.home._goldHeld(back.home.held), 700);
});
