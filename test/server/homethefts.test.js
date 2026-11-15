// A theft the server judges under `ownMode` `skills:server` (server/src/homeTheft.js, game-server/src/stockTheft.js):
// the stock rolls a counter's shoplift and a stranger's cupboard on the character's own copies, the home gives
// Pickpocket as DaggerfallTradeWindow.DoSteal and AttemptPrivatePropertyTheft tally it, and a counter's stolen piece
// arrives for nothing, once. A piece no copy holds earns nothing. Under `page` the home judges no theft.
// Over the real vault, account service and the game server's stock; the home's state and sockets are fakes.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { SKILLS } from '../../src/systems/skills.js';
import { holdAllSkills } from '../../src/net/realm/saveOwners.js';
import { BUILDING_TYPES } from '../../src/world/buildingNames.js';
import { stacks, printOf } from '../../src/net/realm/pieceBook.js';
import { STOCK_PATH, stockAskOf } from '../../src/net/realm/stockBook.js';
import { createStock } from '../../game-server/src/stock.js';
import { stockRolledBody } from '../../game-server/src/stockRolls.js';
import { standHome } from '../homeHarness.mjs';
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const PP = SKILLS.Pickpocket;
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const SHOP = 'interior:m4242.7';
const SHELF = { k: 'shelf', i: 1, bt: BUILDING_TYPES.Armorer };
const told = (/** @type {any} */ X) => X.ws.all('own').reduce((n, /** @type {any} */ f) => n + (f.u?.[PP] ?? 0), 0);

/** A home under `mode`, its character seated in a shop whose stock the game server's own code rolls. */
async function homeIn(/** @type {string | undefined} */ mode) {
  const A = await standHome('on', { items: [], goldPieces: 100_000 });
  if (mode) A.env.OWN_MODE = mode;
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
  return A;
}
const listOf = async (/** @type {any} */ X, /** @type {any} */ s, /** @type {number} */ q) => {
  await X.send({ t: 'roll', q, s: [s] });
  return X.ws.last('rolled').ls[0];
};
/** A theft sent with the stock's dice at `roll`: 0.99 is never seen, 0 always. */
const steal = async (/** @type {any} */ X, /** @type {number} */ q, /** @type {string} */ k, /** @type {any[]} */ ps, roll = 0.99) => {
  const was = Math.random;
  Math.random = () => roll;
  try {
    await X.send({ t: 'steal', q, k, ps });
  } finally {
    Math.random = was;
  }
  return X.ws.last('stole');
};

test('skills:server: a counter theft the stock rolls gives Pickpocket caught or not, its piece arrives free once, and a made-up piece earns nothing (mutants: the theft unheard; a caught theft unearned; the piece charged)', async (t) => {
  t.after(() => holdAllSkills(false));
  const A = await homeIn('skills:server');
  const shelf = await listOf(A, SHELF, 1);
  const piece = shelf.find((/** @type {any} */ it) => !stacks(it));
  assert.ok(piece, 'an armorer\'s shelf holds a single piece');
  // caught: the use is earned all the same, and the piece stays on the shelf
  const seen = await steal(A, 2, 'shop', [{ ...stockAskOf(piece), at: 'shelf:1' }], 0);
  assert.deepEqual([seen.ok, seen.caught, told(A)], [true, true, 1]);
  assert.ok((await listOf(A, SHELF, 3)).some((/** @type {any} */ it) => printOf(it) === printOf(piece)), 'a caught thief takes nothing');
  // not caught: the use again, and the piece is the character's for nothing
  const away = await steal(A, 4, 'shop', [{ ...stockAskOf(piece), at: 'shelf:1' }]);
  assert.deepEqual([away.ok, away.caught, told(A)], [true, false, 2]);
  assert.ok(!(await listOf(A, SHELF, 5)).some((/** @type {any} */ it) => printOf(it) === printOf(piece)), 'off the shelf');
  const gold = A.home._goldHeld(A.home.held);
  await A.send({ t: 'pack', q: 6, as: [{ i: U(6), k: 'find', it: { ...piece, stolen: true }, at: 'shelf:1' }] });
  const got = A.ws.last('packed').rs[0];
  assert.match(got.uid ?? '', /^[0-9a-f]{16}$/, JSON.stringify(got));
  assert.deepEqual([got.cost, A.home._goldHeld(A.home.held)], [undefined, gold], 'a stolen piece costs nothing');
  // once: the same piece again is no theft, and a piece no shelf holds earns nothing
  assert.equal((await steal(A, 7, 'shop', [{ ...stockAskOf(piece), at: 'shelf:1' }])).why, 'untaken');
  assert.equal((await steal(A, 8, 'shop', [{ p: printOf({ ...piece, maxCondition: 99_999 }), at: 'shelf:1' }])).why, 'untaken');
  await A.send({ t: 'pack', q: 9, as: [{ i: U(9), k: 'find', it: { ...piece, stolen: true }, at: 'shelf:1' }] });
  assert.equal(A.ws.last('packed').rs[0].uid, undefined, 'one theft brings one piece in');
  assert.equal(told(A), 2);
  // a counter's theft names a counter's list, and pays nothing
  assert.equal((await steal(A, 10, 'shop', [{ ...stockAskOf(piece), at: 'house:0' }])).why, 'shape');
  assert.equal((await steal(A, 11, 'shop', [{ ...stockAskOf(piece), pay: 5 }])).why, 'shape');
});

test('skills:server: a cupboard theft is what the character took off it, judged once; unseen it gives Pickpocket, seen none (mutants: a seen theft earning; judged twice)', async (t) => {
  t.after(() => holdAllSkills(false));
  const A = await homeIn('skills:server');
  // a cupboard whose roll today holds a single piece and one more: the stock rolls anew each day
  let at = -1;
  let cupboard = [];
  for (let i = 0; i < 24 && !(cupboard.length >= 2 && cupboard.some((/** @type {any} */ it) => !stacks(it))); i++) {
    cupboard = await listOf(A, { k: 'house', i, bt: BUILDING_TYPES.House1 }, 10 + i);
    at = i;
  }
  assert.ok(cupboard.length >= 2 && cupboard.some((/** @type {any} */ it) => !stacks(it)), "a stranger's cupboard holds a single piece and one more");
  const piece = cupboard.find((/** @type {any} */ it) => !stacks(it));
  const ask = { ...stockAskOf(piece), at: `house:${at}` };
  // a piece still in the cupboard is no theft yet
  assert.equal((await steal(A, 20, 'house', [ask])).why, 'untaken');
  await A.send({ t: 'pack', q: 21, as: [{ i: U(21), k: 'find', it: piece, ...(stacks(piece) ? { n: piece.stackCount ?? 1 } : {}), at: `house:${at}` }] });
  assert.equal(A.ws.last('packed').rs[0].no, undefined);
  const unseen = await steal(A, 22, 'house', [ask]);
  assert.deepEqual([unseen.ok, unseen.caught, told(A)], [true, false, 1]);
  // judged once: the same take again is no theft
  assert.equal((await steal(A, 23, 'house', [ask])).why, 'untaken');
  assert.equal(told(A), 1);
  // seen: no use
  const second = cupboard.find((/** @type {any} */ it) => it !== piece);
  await A.send({ t: 'pack', q: 24, as: [{ i: U(24), k: 'find', it: second, ...(stacks(second) ? { n: second.stackCount ?? 1 } : {}), at: `house:${at}` }] });
  const seen = await steal(A, 25, 'house', [{ ...stockAskOf(second), at: `house:${at}` }], 0);
  assert.deepEqual([seen.ok, seen.caught, told(A)], [true, true, 1]);
});

test('skills:page: the home judges no theft, and gives no Pickpocket', async (t) => {
  t.after(() => holdAllSkills(false));
  const A = await homeIn(undefined);
  const piece = (await listOf(A, SHELF, 1)).find((/** @type {any} */ it) => !stacks(it));
  assert.deepEqual([(await steal(A, 2, 'shop', [{ ...stockAskOf(piece), at: 'shelf:1' }])).why, told(A)], ['off', 0]);
});

test('a cupboard theft judged stays judged over a restart of the stock, as the piece taken stays taken (mutants: the judged marks not kept; not read back)', async () => {
  const run = async (/** @type {Uint8Array} */ bytes) => stockRolledBody(JSON.parse(Buffer.from(bytes).toString('utf8')));
  const dir = mkdtempSync(join(tmpdir(), 'gs-theft-'));
  const house = { k: 'house', i: 0, bt: BUILDING_TYPES.House1 };
  let stock = createStock({ run, keepDir: dir, log: () => {} });
  let seat = '';
  let list = [];
  for (let n = 1; n <= 60 && !list.length; n++) {
    seat = `interior:m999998.${n}`;
    list = (await stock.ask({ seat, id: 'one', lv: 5, g: 'male', asks: [house] })).body.lists[0];
  }
  assert.ok(list.length, 'a cupboard that holds something (guard)');
  const ask = { ...stockAskOf(list[0]), at: 'house:0' };
  assert.equal((await stock.ask({ seat, id: 'one', take: [ask] })).body.got[0], true);
  const theft = (/** @type {any} */ st) => st.ask({ seat, id: 'one', theft: 'house', take: [ask], pp: 50 }).then((/** @type {any} */ a) => a.body);
  assert.equal(typeof (await theft(stock)).caught, 'boolean', 'judged');
  stock.close();
  stock = createStock({ run, keepDir: dir, log: () => {} });
  assert.equal((await theft(stock)).no, 'untaken', 'and not judged again after the restart');
  stock.close();
});
