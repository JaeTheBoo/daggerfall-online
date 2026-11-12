// What a search turns up, through the homes (server/src/characterHome.js `_roll`, `_pack`; game-server/src/stock.js
// kind `search`): a character seated in a dungeon is rolled its own find of a crate, the piece it takes is proved by
// the stock where the rules are held, and nobody else takes it. Over the real vault and account service, the real
// stock and the real roll.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { stockReady } from '../../game-server/src/lootRolls.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const DUNGEON = 'dungeon:m187853213';
const CRATES = Array.from({ length: 24 }, (_, i) => ({ k: 'search', i, sk: 'crate' }));
await stockReady({ arena2: process.env.ARENA2_PATH ?? null });

/** Two characters whose homes ask one stock, each seated where `seats` says. */
async function searchers(claims = 'on') {
  const A = await standHome(claims, { items: [] });
  const B = await standHome(claims, { items: [] }, { beside: A, name: 'Brenna' });
  const stock = createStock({ run: async (bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8'))) });
  A.env.GS_JUDGE_KEY = 'k'.repeat(32);
  A.env.JUDGE = {
    fetch: async (/** @type {Request} */ req) => {
      if (!req.url.endsWith(STOCK_PATH)) return new Response('{}', { status: 503 });
      const a = await stock.ask(await req.json());
      return new Response(JSON.stringify(a.body), { status: a.status });
    },
  };
  const rolled = async (/** @type {any} */ X, /** @type {any[]} */ s, q = 1) => {
    await X.send({ t: 'roll', q, s });
    return X.ws.last('rolled');
  };
  /** The first crate of `r` with a find, and a piece of it that is no coin. */
  const findOf = (/** @type {any} */ r) => {
    for (const [n, list] of r.ls.entries()) {
      const piece = (list ?? []).find((/** @type {any} */ it) => it.group !== 'Currency');
      if (r.os[n] === 'loot' && piece) return { n, piece, list };
    }
    throw new Error('no find among the crates');
  };
  return { A, B, rolled, findOf };
}

test('home search: a search is asked where the character sits, and each character is rolled its own find with what the search came to', async () => {
  const { A, B, rolled } = await searchers();
  assert.deepEqual([(await rolled(A, CRATES)).ok, A.ws.last('rolled').why], [false, 'seat'], 'no seat told yet: the page asks again');
  for (const X of [A, B]) await X.home._seat(DUNGEON, true);
  const a = await rolled(A, CRATES, 2);
  assert.deepEqual([a.ok, a.seat, a.ls.length, a.os.length], [true, DUNGEON, 24, 24]);
  assert.deepEqual(new Set(a.os), new Set(['foe', 'loot', 'nothing']), 'every outcome among two dozen crates (guard)');
  assert.deepEqual(await rolled(A, CRATES, 3), { ...a, q: 3 }, 'asked again: the same');
  const b = await rolled(B, CRATES, 4);
  assert.notDeepEqual(b.os, a.os, 'her searches come to something else');
  // a search and a shelf in one frame read different seats: refused whole
  await A.send({ t: 'roll', q: 5, s: [CRATES[0], { k: 'shelf', i: 0, bt: 5 }] });
  assert.deepEqual([A.ws.last('rolled').ok, A.ws.last('rolled').why], [false, 'shape']);
});

test('home search: where the rules are held, the searcher\'s take is proved by the stock once, and another\'s is refused', async () => {
  const { A, B, rolled, findOf } = await searchers('on');
  for (const X of [A, B]) await X.home._seat(DUNGEON, true);
  const { n, piece } = findOf(await rolled(A, CRATES));
  const arrival = (/** @type {number} */ i) => ({ i: U(i), k: 'find', it: { ...piece }, at: `search:${n}`, ...(stacks(piece) ? { n: piece.stackCount ?? 1 } : {}) });
  // she never searched that crate to that find: the stock gives her nothing, and after the wait it is refused
  await B.send({ t: 'pack', q: 1, as: [arrival(1)] });
  assert.equal(B.ws.last('packed').rs[0].no, 'source');
  // his own find: proved, with no rule's word
  await A.send({ t: 'pack', q: 2, as: [arrival(2)] });
  const got = A.ws.last('packed').rs[0];
  assert.ok(stacks(piece) ? got.most === (piece.stackCount ?? 1) && !got.no : /^[0-9a-f]{16}$/.test(got.uid), JSON.stringify(got));
  assert.equal(A.home.held.flags ?? null, null, 'nothing counted, nothing refused');
  // the crate shows the find without it
  const after = await rolled(A, [CRATES[n]], 3);
  assert.equal(after.ls[0].some((/** @type {any} */ it) => JSON.stringify(it) === JSON.stringify(piece)), false, 'taken once');
  // a piece of another find whose list the page lost (a stack split in the window): still asked where he searched, and proved
  const other = findOf({ ls: (await rolled(A, CRATES, 5)).ls.map((l, j) => (j === n ? [] : l)), os: (await rolled(A, CRATES, 6)).os });
  await A.send({ t: 'pack', q: 7, as: [{ i: U(7), k: 'find', it: { ...other.piece }, ...(stacks(other.piece) ? { n: other.piece.stackCount ?? 1 } : {}) }] });
  const lost = A.ws.last('packed').rs[0];
  assert.ok(!lost.no && (lost.uid || lost.most), `with no list named: ${JSON.stringify(lost)}`);
  // a copy his page still holds is no second piece
  if (!stacks(piece)) {
    await A.send({ t: 'pack', q: 4, as: [arrival(4)] });
    assert.equal(A.ws.last('packed').rs[0].no, 'source', 'the find gives it up once');
  }
});

test('home search: taken on the road as in a dungeon, and where the home only watches a find is the stock\'s, not counted', async () => {
  const { A, rolled, findOf } = await searchers('log');
  const CELL = 'world:12,13';
  await A.home._seat(CELL, true);
  const graves = Array.from({ length: 60 }, (_, i) => ({ k: 'search', i, sk: 'tombstone', gy: 1 }));
  const first = await rolled(A, graves.slice(0, 24));
  const more = await rolled(A, graves.slice(24, 48), 2);
  const all = { ls: [...first.ls, ...more.ls], os: [...first.os, ...more.os] };
  assert.equal(first.seat, CELL);
  const { n, piece } = findOf(all);
  await A.send({ t: 'pack', q: 3, as: [{ i: U(1), k: 'find', it: { ...piece }, at: `search:${n}`, ...(stacks(piece) ? { n: piece.stackCount ?? 1 } : {}) }] });
  const got = A.ws.last('packed').rs[0];
  assert.ok(!got.no && (got.uid || got.most), JSON.stringify(got));
  assert.equal(A.home.held.flags ?? null, null, 'proved by the stock: no log-item-find');
});
