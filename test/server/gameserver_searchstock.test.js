// What a search turns up is the stock's (game-server/src/stock.js, stockRolls.js; src/net/realm/stockBook.js kind
// `search`): rolled by the server with the game's own search, each character's own, new once the searched thing has
// rested, taken for nothing, and asked wherever the character sits. Driven through the real stock with its rolls made
// in the process.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { skyClassicMinutes } from '../../src/net/skyLaw.js';
import { SEARCH_COOLDOWN_MINUTES, SEARCH_KINDS, SEARCH_LOOT_MAX } from '../../src/systems/searchables.js';
import { SEARCH_PERIOD_MINUTES, STOCK_KINDS, STOCK_AT_RE, stockAskOf, stockFrameOk, stockSourceOk } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { stockReady } from '../../game-server/src/lootRolls.js';

const DUNGEON = 'dungeon:m187853213';
const CELL = 'world:12,13';
const crate = (i, more = {}) => ({ k: 'search', i, sk: 'crate', ...more });
await stockReady({ arena2: process.env.ARENA2_PATH ?? null });

/** A stock whose rolls are made here, on a clock the test turns. */
function standStock() {
  const clock = { ms: 1_760_000_000_000 };
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))), clock: () => clock.ms });
  /** The clock turned on until the search's period is the next. */
  const rest = () => {
    const was = Math.floor(skyClassicMinutes(clock.ms) / SEARCH_PERIOD_MINUTES);
    while (Math.floor(skyClassicMinutes(clock.ms) / SEARCH_PERIOD_MINUTES) === was) clock.ms += 30_000;
  };
  return { stock, clock, rest };
}
const asked = async (stock, id, seat, asks, more = {}) => (await stock.ask({ id, seat, lv: 5, g: 'male', asks, ...more })).body;

test('search stock: the law - a search names a thing the game searches and no building, stands a crate\'s rest, and is asked alone', () => {
  assert.equal(SEARCH_PERIOD_MINUTES, SEARCH_COOLDOWN_MINUTES, 'a find stands as long as the thing rests');
  assert.deepEqual([STOCK_KINDS.search.own, STOCK_KINDS.search.free, STOCK_KINDS.search.wide], [true, true, true]);
  assert.equal(stockSourceOk(crate(0)), true);
  assert.equal(stockSourceOk(crate(999, { gy: 1 })), true);
  for (const bad of [crate(1000), crate(-1), crate(1, { sk: 'a b' }), crate(1, { sk: 7 }), crate(1, { gy: 0 }), crate(1, { bt: 3 }), { k: 'search', i: 1 }]) {
    assert.equal(stockSourceOk(bad), false, JSON.stringify(bad));
  }
  const frame = (s) => ({ t: 'roll', q: 1, s });
  assert.equal(stockFrameOk(frame([crate(1), crate(2)])), true);
  assert.equal(stockFrameOk(frame([crate(1), { k: 'shelf', i: 0, bt: 5 }])), false, 'a search and a shelf read different seats');
  assert.deepEqual(['search:0', 'search:999', 'shelf:23'].map((at) => STOCK_AT_RE.test(at)), [true, true, true]);
  assert.deepEqual(['search:1000', 'search:01', 'shelf:100', 'search:'].map((at) => STOCK_AT_RE.test(at)), [false, false, false, false]);
});

test('search stock: each character has its own find of a crate, the same each time it asks, with what the search came to', async () => {
  const { stock } = standStock();
  // enough crates that each outcome comes up: a foe, a find, nothing
  const all = Array.from({ length: 24 }, (_, i) => crate(i));
  const mine = await asked(stock, 'ra', DUNGEON, all);
  assert.equal(mine.ok, true);
  assert.equal(mine.lists.length, 24);
  assert.deepEqual(new Set(mine.outs), new Set(['foe', 'loot', 'nothing']), 'every outcome among two dozen crates (guard)');
  for (const [n, list] of mine.lists.entries()) {
    assert.equal(list.length > 0, mine.outs[n] === 'loot', `crate ${n}: pieces on a find alone`);
    assert.ok(list.length <= SEARCH_LOOT_MAX);
  }
  assert.deepEqual(await asked(stock, 'ra', DUNGEON, all), mine, 'asked again: the same finds');
  const hers = await asked(stock, 'rb', DUNGEON, all);
  assert.notDeepEqual(hers.outs, mine.outs, 'another character\'s searches come to something else');
  // the same crate in another dungeon, and a grave, are their own rolls
  const elsewhere = await asked(stock, 'ra', 'dungeon:m131233', all);
  assert.notDeepEqual(elsewhere.outs, mine.outs);
  const graves = await asked(stock, 'ra', CELL, Array.from({ length: 24 }, (_, i) => ({ k: 'search', i, sk: 'tombstone', gy: 1 })));
  assert.ok(graves.outs.filter((o) => o === 'nothing').length >= 8, 'a graveyard\'s stones mostly give nothing');
});

test('search stock: a find gives a piece up once, to its searcher alone, for nothing; and a rested crate holds a new one', async () => {
  const { stock, rest } = standStock();
  const all = Array.from({ length: 24 }, (_, i) => crate(i));
  const mine = await asked(stock, 'ra', DUNGEON, all);
  const at = mine.outs.indexOf('loot');
  const piece = mine.lists[at][0];
  const take = (id, n = at) => stock.ask({ id, seat: DUNGEON, gold: 0, wide: true, take: [{ ...stockAskOf(piece), at: `search:${n}` }] });
  assert.deepEqual((await take('rb')).body.got, [false], 'another character holds no such find');
  const got = (await take('ra')).body;
  assert.deepEqual([got.got, got.cost], [[true], [0]], 'the searcher takes it, with no gold');
  assert.deepEqual((await take('ra')).body.got, [false], 'once');
  const left = (await asked(stock, 'ra', DUNGEON, [crate(at)])).lists[0];
  assert.equal(left.length, mine.lists[at].length - 1, 'and it shows no more');
  // the crate has rested: its find is another, and what was taken is not held against it
  rest();
  const later = await asked(stock, 'ra', DUNGEON, all);
  assert.notDeepEqual(later.outs, mine.outs, 'a new period, new searches');
});

test('search stock: a kind the game does not search is no list, a search is asked at any seat and a shelf at a building alone', async () => {
  const { stock } = standStock();
  assert.ok(!Object.hasOwn(SEARCH_KINDS, 'vault'));
  const bad = await asked(stock, 'ra', DUNGEON, [crate(0, { sk: 'vault' }), crate(1)]);
  assert.deepEqual([bad.lists[0], Array.isArray(bad.lists[1])], [null, true], 'the roll fails for the one, and the other stands');
  assert.equal((await asked(stock, 'ra', CELL, [crate(0)])).ok, true, 'on the road');
  assert.equal((await asked(stock, 'ra', 'interior:m12.3', [crate(0)])).ok, true, 'in a building');
  assert.equal((await stock.ask({ id: 'ra', seat: DUNGEON, lv: 5, g: 'male', asks: [{ k: 'shelf', i: 0, bt: 5 }] })).status, 400, 'no shelf stands in a dungeon');
  assert.equal((await stock.ask({ id: 'ra', seat: 'chat:x', lv: 5, g: 'male', asks: [crate(0)] })).status, 400);
});
