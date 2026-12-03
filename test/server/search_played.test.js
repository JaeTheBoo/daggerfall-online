// A search played through: the page's own search modules (scenes/searchRoom.js, systems/stockLists.js,
// systems/searchables.js), a real home and the real stock. The press asks the home what the search turns up, the
// game acts out the server's outcome and shows the server's pieces, and the piece taken is proved by the stock where
// the rules are held. Each character's find is its own, and the room hears nothing of it.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createSearchRoom, SEARCH_AWAY_TEXT } from '../../src/scenes/searchRoom.js';
import { setStockHome, stockLeft, stockOriginOf, searchAsks, searchToldOf, SEARCH_ASK_TRIES } from '../../src/systems/stockLists.js';
import { rollSearchOutcome, mintSearchFind, searchKey, markSearched, SEARCH_LOOT_MAX } from '../../src/systems/searchables.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { midScreenText } from '../../src/ui/midScreenText.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { stockReady } from '../../game-server/src/lootRolls.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const DUNGEON = 'dungeon:m187853213';
const LOC = 'd187853213';
const settle = async () => {
  for (let n = 0; n < 30; n++) await new Promise((r) => setImmediate(r));
};
await stockReady({ arena2: process.env.ARENA2_PATH ?? null });

/** A character seated in a dungeon, its home asking a real stock, and the page's session to that home. */
async function seated(claims = 'on') {
  const H = await standHome(claims, { items: [] });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  H.env.GS_JUDGE_KEY = 'k'.repeat(32);
  H.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  await H.home._seat(DUNGEON, true);
  let q = 0;
  const asked = [];
  const session = {
    roll: async (/** @type {any[]} */ s, /** @type {string} */ g) => {
      asked.push(s);
      await H.send({ t: 'roll', q: ++q, s, g });
      return H.ws.last('rolled');
    },
  };
  return { H, session, asked };
}
/** One press of searchable `i`, as the dungeon's host makes it: answers what the press came to, or null while it waits. */
function press(room, i, sb, now, again) {
  if (room.waits(i, sb, 'grab', again, LOC, now)) return null;
  markSearched(searchKey(LOC, sb.key), now);
  const outcome = rollSearchOutcome(room.outcomeOf(sb, LOC));
  const find = outcome === 'loot' ? mintSearchFind(sb.kind, { level: 5 }, room.findOf()) : [];
  return { outcome, find, own: room.own() };
}

test('a search played through: the press waits for the server\'s word, acts out its outcome with its pieces, and the take is proved', async () => {
  const { H, session, asked } = await seated('on');
  setStockHome(session, { gender: 'male' }, { later: (fn) => fn() });
  const room = createSearchRoom({});
  try {
    const seen = new Set();
    let proved = 0;
    for (let i = 0; i < 40 && (seen.size < 3 || !proved); i++) {
      const sb = { key: `crate${i}`, kind: 'crate', lock: 0, items: [] };
      const again = [];
      assert.equal(press(room, i, sb, 1000, (...a) => again.push(a)), null, `crate ${i}: the first press waits`);
      assert.equal(press(room, i, sb, 1000, () => {}), null, 'and a second press inside the wait asks nothing more');
      await settle();
      assert.deepEqual(again, [[i, 'grab']], 'the word came: the press is made again');
      assert.deepEqual(asked.at(-1), [{ k: 'search', i, sk: 'crate' }], 'one ask, naming the thing searched and no more');
      const told = H.ws.last('rolled');
      const did = press(room, i, sb, 1000, () => {});
      assert.equal(did.outcome, told.os[0], 'the outcome acted out is the server\'s');
      assert.equal(did.own, true, 'and the room hears nothing of it');
      assert.deepEqual(did.find.map((it) => JSON.stringify(it)), did.outcome === 'loot' ? told.ls[0].map((it) => JSON.stringify(it)) : [], 'the pieces shown are the server\'s');
      assert.ok(did.find.length <= SEARCH_LOOT_MAX);
      seen.add(did.outcome);
      const piece = did.find.find((it) => it.group !== 'Currency');
      if (!piece || proved) continue;
      // taken into the pack: the watch tells the home the list it came off, and the stock gives it up
      assert.equal(stockOriginOf(piece), `search:${i}`);
      await H.send({ t: 'pack', q: 100 + i, as: [{ i: U(i + 1), k: 'find', it: { ...piece }, at: stockOriginOf(piece), ...(stacks(piece) ? { n: piece.stackCount ?? 1 } : {}) }] });
      const got = H.ws.last('packed').rs[0];
      assert.ok(!got.no && (got.uid || got.most), JSON.stringify(got));
      assert.equal(H.home.held.flags ?? null, null, 'no rule spoke');
      proved++;
    }
    assert.deepEqual(seen, new Set(['foe', 'loot', 'nothing']), 'every outcome acted out (guard)');
    assert.equal(proved, 1, 'a find\'s piece taken and proved (guard)');
  } finally {
    stockLeft(session);
  }
});

test('a search: a resting or a locked thing asks nothing, a page no server stocks rolls its own, and a home that does not answer says so', async () => {
  const { session, asked } = await seated('on');
  const room = createSearchRoom({});
  const crate = (key, more = {}) => ({ key, kind: 'crate', lock: 0, items: [], ...more });
  // no server stocks: the page's own search, as ever
  const own = press(room, 0, crate('a'), 1000, () => {});
  assert.ok(['foe', 'loot', 'nothing'].includes(own.outcome));
  assert.equal(own.own, false, 'and its find is the room\'s to hear');
  assert.equal(asked.length, 0);
  setStockHome(session, { gender: 'male' }, { later: (fn) => fn() });
  try {
    // resting (searched within its five hours) and locked: the press goes on to the game's own words, and asks nothing
    assert.equal(room.waits(1, crate('a'), 'grab', () => {}, LOC, 1001), false, 'resting');
    assert.equal(room.waits(2, crate('b', { lock: 30 }), 'grab', () => {}, LOC, 1000), false, 'locked');
    assert.equal(room.waits(3, crate('c'), 'info', () => {}, LOC, 1000), false, 'a look asks nothing');
    assert.equal(asked.length, 0);
    // a thing past the stock's count is the page's own roll
    assert.equal(room.waits(1000, crate('d'), 'grab', () => {}, LOC, 1000), false);
    // the home does not answer: asked SEARCH_ASK_TRIES times, then the player is told, and may press again
    const silent = { roll: async () => ({ ok: false, why: 'seat' }) };
    let tries = 0;
    setStockHome({ roll: async () => (tries++, silent.roll()) }, { gender: 'male' }, { later: (fn) => fn() });
    midScreenText.text = '';
    const again = [];
    assert.equal(room.waits(4, crate('e'), 'grab', (...a) => again.push(a), LOC, 1000), true);
    await settle();
    assert.deepEqual([tries, again, midScreenText.text], [SEARCH_ASK_TRIES, [], SEARCH_AWAY_TEXT]);
    assert.equal(room.waits(4, crate('e'), 'grab', () => {}, LOC, 1000), true, 'pressed again: asked again');
    await settle();
    assert.equal(tries, SEARCH_ASK_TRIES * 2);
    // a home that keeps no rules after all: the press is made again, and the page rolls its own from then
    setStockHome({ roll: async () => ({ ok: false, why: 'off' }) }, { gender: 'male' });
    const off = [];
    assert.equal(room.waits(5, crate('f'), 'grab', (...a) => off.push(a), LOC, 1000), true);
    await settle();
    assert.deepEqual(off, [[5, 'grab']]);
    assert.equal(room.waits(5, crate('f'), 'grab', () => {}, LOC, 1000), false);
    assert.equal(press(room, 5, crate('f'), 1000, () => {}).own, false);
  } finally {
    setStockHome(null);
  }
});

test('a search: the server\'s word is taken once, and a word asked for with no server is none', async () => {
  assert.equal(searchAsks('k', { k: 'search', i: 0, sk: 'crate' }, () => {}), false, 'no home');
  assert.equal(searchToldOf('k'), null);
  let called = 0;
  setStockHome({ roll: async () => ({ ok: true, seat: DUNGEON, ls: [[{ group: 'Weapons', templateIndex: 113, name: 'Dagger' }]], os: ['loot'] }) }, { gender: 'female' });
  try {
    assert.equal(searchAsks('k', { k: 'search', i: 9, sk: 'chest' }, () => called++), true);
    await settle();
    assert.equal(called, 1);
    assert.equal(searchAsks('k', { k: 'search', i: 9, sk: 'chest' }, () => called++), false, 'the word is here: the press goes on');
    const told = searchToldOf('k');
    assert.deepEqual([told.o, told.items.length, stockOriginOf(told.items[0])], ['loot', 1, 'search:9']);
    assert.equal(searchToldOf('k'), null, 'taken once');
  } finally {
    setStockHome(null);
  }
});
