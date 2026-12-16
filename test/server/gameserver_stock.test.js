// The places' stock at the judge's door (game-server/src/actJudge.js, stock.js): a list is rolled once on a judge's
// own thread and kept, a piece leaves a character's copy once, and only the judge's key opens the path.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { JUDGE_KEY_HEADER } from '../../src/net/realm/actKinds.js';
import { STOCK_PATH, stockAskOf } from '../../src/net/realm/stockBook.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { createActJudge } from '../../game-server/src/actJudge.js';
import { createStock } from '../../game-server/src/stock.js';
import { yardStock } from '../../src/systems/merchantYards.js';
import { horseCareRules } from '../../src/systems/upkeep/upkeepSwitch.js';
import { asOnlinePage } from '../../game-server/src/lootRolls.js';
import { stockRolledBody, shopQuality, cupboardRecord, CUPBOARD_RECORDS, STOCK_QUALITY_MID, STOCK_QUALITY_SPREAD } from '../../game-server/src/stockRolls.js';

const KEY = '7c'.repeat(32);
const SEAT = 'interior:m99.3';
const SHELF = { k: 'shelf', i: 2, bt: BUILDING_TYPES.Armorer };

test('stock door: a list is rolled on a judge\'s thread, each character\'s copy at its own level, and a piece leaves a copy once; the key alone opens it', async () => {
  /** @type {string[]} */
  const lines = [];
  const judge = await createActJudge({ key: KEY, port: 0, workers: 1, log: (/** @type {string} */ line) => lines.push(line) });
  try {
    await judge.ready;
    const ask = async (/** @type {any} */ body, key = KEY) => {
      const res = await fetch(`http://127.0.0.1:${judge.port}${STOCK_PATH}`, { method: 'POST', headers: { [JUDGE_KEY_HEADER]: key }, body: JSON.stringify(body) });
      return { status: res.status, body: await res.json().catch(() => null) };
    };
    assert.equal((await ask({ id: 'a', seat: SEAT, lv: 5, g: 'male', asks: [SHELF] }, 'x'.repeat(64))).status, 404);
    const first = await ask({ id: 'a', seat: SEAT, lv: 5, g: 'male', asks: [SHELF] });
    const alike = await ask({ id: 'b', seat: SEAT, lv: 5, g: 'male', asks: [SHELF] });
    assert.equal(first.body.ok, true);
    assert.ok(first.body.lists[0].length > 3);
    assert.deepEqual(alike.body.lists, first.body.lists, 'the place\'s roll: alike for characters alike, whoever asks it');
    const piece = first.body.lists[0].find((/** @type {any} */ it) => !stacks(it));
    assert.deepEqual((await ask({ id: 'a', seat: SEAT, take: [stockAskOf(piece), stockAskOf(piece)] })).body.got, [true, false]);
    assert.equal((await ask({ id: 'a', seat: SEAT, lv: 5, g: 'male', asks: [SHELF] })).body.lists[0].length, first.body.lists[0].length - 1);
    assert.deepEqual((await ask({ id: 'b', seat: SEAT, lv: 5, g: 'male', asks: [SHELF] })).body.lists, first.body.lists, 'her copy is whole');
    // a shape the stock does not read, and a seat that is no building
    assert.equal((await ask({ seat: SEAT, asks: [{ ...SHELF, ql: 20 }] })).status, 400, 'a page names no quality');
    assert.equal((await ask({ seat: 'dungeon:m99', asks: [SHELF] })).status, 400);
    // each ask turned away is a line of the judge's log, as a refused act is
    assert.deepEqual(lines.filter((line) => line.startsWith('stock: ask')), ['stock: ask for -: shape', 'stock: ask for -: shape']);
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
  assert.deepEqual(stock.size(), { seats: 1, lists: 2 }, 'the day\'s roll and the one character\'s copy of it');
});

test('stock: a list that stands nowhere is one log line with both types, and each roll that fails is one with why', async () => {
  /** @type {string[]} */
  const lines = [];
  const nowhere = { status: 200, body: { ok: true, items: [], endless: [], floors: [], no: 'shop', ft: BUILDING_TYPES.House1 } };
  /** @type {Record<string, () => any>} the thread's answer by the list's name */
  const answers = {
    'shelf:2': () => nowhere,
    'shelf:0': () => ({ status: 500, body: { ok: false, why: 'error' }, note: 'TypeError' }),
    'shelf:1': () => {
      throw new Error('the pool is closed');
    },
  };
  const stock = createStock({
    clock: () => Date.UTC(2026, 10, 10),
    log: (line) => lines.push(line),
    run: async (bytes) => {
      const roll = JSON.parse(Buffer.from(bytes).toString('utf8'));
      return answers[`${roll.s.k}:${roll.s.i}`]();
    },
  });
  const shelves = [{ ...SHELF, i: 0 }, { ...SHELF, i: 1 }, SHELF];
  assert.deepEqual((await stock.ask({ id: 'a', seat: SEAT, lv: 5, g: 'male', asks: shelves })).body.lists, [null, null, []]);
  const shelfSaid = (/** @type {number} */ index) => `stock: shelf:${index} at ${SEAT} for a`;
  assert.deepEqual([...lines].sort(), [
    `${shelfSaid(0)}: not rolled, error (TypeError)`,
    `${shelfSaid(1)}: not rolled, the pool is closed`,
    `${shelfSaid(2)}: nowhere, shop (page type ${BUILDING_TYPES.Armorer}, files ${BUILDING_TYPES.House1})`,
  ]);
  // the empty list is kept all day: another character's ask reads it, and is no new line
  lines.length = 0;
  assert.deepEqual((await stock.ask({ id: 'b', seat: SEAT, lv: 5, g: 'male', asks: [SHELF] })).body.lists, [[]]);
  assert.deepEqual(lines, []);
});

test('stock: a shop\'s quality is the stock\'s own - the middle on most days, now and then a better or a poorer day, the same for every shelf', () => {
  const seen = new Map();
  for (let shop = 0; shop < 200; shop++)
    for (let day = 0; day < 20; day++) {
      const q = shopQuality(`interior:m${shop}.1`, day);
      assert.equal(q, shopQuality(`interior:m${shop}.1`, day), 'one day, one quality');
      assert.ok(q >= STOCK_QUALITY_MID - STOCK_QUALITY_SPREAD && q <= STOCK_QUALITY_MID + STOCK_QUALITY_SPREAD);
      seen.set(q, (seen.get(q) ?? 0) + 1);
    }
  const middle = seen.get(STOCK_QUALITY_MID) / 4000;
  assert.ok(middle > 0.7 && middle < 0.85, `most days are middle days: ${middle}`);
  assert.equal(seen.size, 2 * STOCK_QUALITY_SPREAD + 1, 'and every step either side is met');
  // a cupboard's loot table is the stock's pick too: one of the five, the same one every time it is asked
  const tables = new Set();
  for (let i = 0; i < 96; i++) {
    assert.equal(cupboardRecord(SEAT, i), cupboardRecord(SEAT, i));
    tables.add(cupboardRecord(SEAT, i));
  }
  assert.deepEqual([...tables].sort((a, b) => a - b), [...CUPBOARD_RECORDS]);
});

test('stock: a town\'s yards are rolled when a piece of theirs is first asked for and never sell out; a guild\'s shelf is each character\'s own', async () => {
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  const TOWN = 'town:m4242';
  // the page mints a yard's stock itself, by the town and the day: the same pieces the stock rolls
  const day = (await stock.ask({ id: 'a', seat: SEAT, lv: 1, g: 'male', asks: [SHELF] })).body.day;
  const cart = asOnlinePage(() => yardStock('transport', { mapId: 4242, day, online: true, priced: !!horseCareRules() }))[0];
  const first = await stock.ask({ id: 'a', seat: TOWN, gold: 1_000_000, take: [{ ...stockAskOf(cart), pay: 7 }] });
  assert.deepEqual([first.body.got, first.body.cost[0] > 7], [[true], true], 'bought at its floor at least, though the page paid less');
  const again = await stock.ask({ id: 'b', seat: TOWN, gold: 1_000_000, take: [{ ...stockAskOf(cart), pay: 900_000 }] });
  assert.deepEqual([again.body.got, again.body.cost], [[true], [900_000]], 'a yard never sells out, and takes what the page paid past the floor');
  assert.deepEqual((await stock.ask({ id: 'b', seat: TOWN, gold: 3, take: [stockAskOf(cart)] })).body.got, [false], 'not without the gold');
  // a guild's potions: two characters each have the day's shelf, and one's purchase leaves the other's whole
  const POTIONS = { k: 'guild', i: 1, bt: BUILDING_TYPES.GuildHall };
  const mine = (await stock.ask({ id: 'a', seat: SEAT, lv: 4, g: 'male', asks: [POTIONS] })).body.lists[0];
  const hers = (await stock.ask({ id: 'b', seat: SEAT, lv: 4, g: 'female', asks: [POTIONS] })).body.lists[0];
  assert.deepEqual([mine.length > 0, hers], [true, mine]);
  const all = mine.reduce((/** @type {number} */ n, /** @type {any} */ it) => n + (it.stackCount ?? 1), 0);
  const kinds = new Map();
  for (const it of mine) kinds.set(stockAskOf(it, 1).s ?? stockAskOf(it).p, it);
  for (const it of kinds.values()) {
    const n = mine.filter((/** @type {any} */ o) => JSON.stringify(stockAskOf(o, 1)) === JSON.stringify(stockAskOf(it, 1))).reduce((/** @type {number} */ c, /** @type {any} */ o) => c + (o.stackCount ?? 1), 0);
    assert.deepEqual((await stock.ask({ id: 'a', seat: SEAT, gold: 1e9, take: [stockAskOf(it, n)] })).body.got, [true]);
  }
  assert.deepEqual([(await stock.ask({ id: 'a', seat: SEAT, lv: 4, g: 'male', asks: [POTIONS] })).body.lists[0].length, (await stock.ask({ id: 'b', seat: SEAT, lv: 4, g: 'female', asks: [POTIONS] })).body.lists[0].length], [0, hers.length]);
  assert.ok(all > 0);
});
