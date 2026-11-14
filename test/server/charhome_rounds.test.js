// Arrows bought at a counter are the save's at once (server/src/homeRounds.js, characterHome.js `_pack`): the record
// the game server's seat reads holds them, so they are real rounds that earn Archery and lodge (game-server/src/
// shots.js), and the home asks that seat to read the record again. The room they took is given back, so a checkpoint
// counts them once. Through the real home, the real stock and the real roll.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { STOCK_PATH } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { realRoundsOf } from '../../game-server/src/shots.js';
import { roundsLaid } from '../../server/src/homeRounds.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4545.3';
const COUNTER = { k: 'shelf', i: 0, bt: BUILDING_TYPES.GeneralStore };
const SEAT = { n: '0123456789abcdef', at: Date.now() };
const isArrow = (/** @type {any} */ it) => it?.group === 'Weapons' && it.templateIndex === ARROW_TEMPLATE;

async function counter(/** @type {any[]} */ items) {
  const A = await standHome('on', { items, goldPieces: 100_000 });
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
  await A.send({ t: 'roll', q: 1, s: [COUNTER] });
  const arrows = A.ws.last('rolled').ls[0].find(isArrow);
  assert.ok(arrows, 'a General Store\'s counter sells arrows');
  const player = A.home.held.player;
  // the seat that plays the copy reads the record: no read is asked of it now
  await A.home._record(player, null, SEAT);
  assert.equal(A.home.held.owned.read.rr, false);
  /** The rounds the record the seat reads holds. */
  const recorded = async () => realRoundsOf(JSON.parse(/** @type {string} */ ((await A.home._record(player, null)).save)).items, null);
  return { A, arrows, player, recorded };
}

test('rounds bought: arrows off a counter are in the record the seat reads, and the seat is asked to read it again', async () => {
  const { A, arrows, player, recorded } = await counter([]);
  assert.equal(await recorded(), 0);
  await A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: { ...arrows, stackCount: 1 }, n: 20, at: 'shelf:0', pay: 20 }] });
  const got = A.ws.last('packed').rs[0];
  assert.deepEqual([got.most, got.cost > 0], [20, true], JSON.stringify(got));
  assert.equal(await recorded(), 20, 'twenty real rounds the seat may spend, and each lodges');
  // the game server's next word to the home is answered with the ask to read the record again
  await A.home._events('0011223344556677', []);
  assert.equal(A.home.held.owned.read.rr, true);
  await A.home._record(player, null, SEAT);
  assert.equal(A.home.held.owned.read.rr, false, 'read');
  // the checkpoint that holds them counts them once: no room is left past the twenty
  const kept = await A.checkpoint({ ...A.kept(), items: [{ ...arrows, stackCount: 45 }] });
  assert.equal(realRoundsOf(kept.items, null), 20);
  assert.equal(await recorded(), 20);
});

test('rounds bought: a stack the pack holds already takes them, and what is no round stays as it was', async () => {
  const { A, arrows, recorded } = await counter([{ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: 10 }]);
  assert.equal(await recorded(), 10);
  // the page names the count it holds now: the ten it had and fifteen bought
  await A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'find', it: { ...arrows, stackCount: 1 }, n: 25, at: 'shelf:0', pay: 15 }] });
  assert.equal(A.ws.last('packed').rs[0].most, 25);
  assert.equal(await recorded(), 25);
  // the room a round did not take is not laid, and a piece that is no round is never laid
  const book = { sk: { x: 3 } };
  assert.equal(roundsLaid(A.home.held.save, book, [{ it: { group: 'Ingredients', templateIndex: 1, stackCount: 3 }, n: 3 }]), null);
  assert.equal(roundsLaid(A.home.held.save, null, [{ it: { ...arrows, stackCount: 1 }, n: 5 }]), null, 'no room: nothing laid');
});
