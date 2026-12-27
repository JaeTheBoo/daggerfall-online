// The page's half of a put-in the home signs for (src/systems/takeWords.js): goods gained since the last save taken are
// saved before they are put in, the home's voucher goes with the request, and goods the account service counted cost no
// save more. The first test runs the real book, account service and home together; the home's socket is faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import '../../src/systems/professions/profTemplates.js';
import { accountProf, SESSION_KEY } from '../../src/net/accountClient.js';
import { createProfBook } from '../../src/net/profBook.js';
import { bagTakesOf, giveCarried, heldOf, mintCarried, roomFor, takeCarried } from '../../src/systems/materialsBag.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { createHomeSession } from '../../src/systems/realmHome.js';
import { homeHeldOf, setTakeHome, takeWordOf } from '../../src/systems/takeWords.js';
import { sessionStorageOf } from '../accountDb.mjs';
import { standHome } from '../homeHarness.mjs';

const RUBY = 'gem:ruby';
const IRON = 'metal:iron';
const goods = (/** @type {string} */ key, /** @type {number} */ units) => ({ ...mintMaterialItem(key), stackCount: units });
const memory = () => {
  const kept = new Map();
  return { getItem: (/** @type {string} */ k) => kept.get(k) ?? null, setItem: (/** @type {string} */ k, /** @type {string} */ v) => kept.set(k, v), removeItem: (/** @type {string} */ k) => kept.delete(k) };
};
/** The world's hands on `entity` (scenes/world.js carryHands), `flush` its checkpoint. */
const handsOn = (/** @type {any} */ entity, /** @type {() => Promise<boolean>} */ flush) => ({
  held: (/** @type {string} */ key) => heldOf(entity, key, { counter: false }),
  heldAll: (/** @type {string} */ key) => heldOf(entity, key),
  saved: homeHeldOf,
  word: takeWordOf,
  room: (/** @type {string} */ key) => roomFor(entity, key),
  mint: (/** @type {string} */ key, /** @type {number} */ n) => mintCarried(entity, key, n),
  give: (/** @type {string} */ key, /** @type {number} */ n) => giveCarried(entity, key, n),
  take: (/** @type {string} */ key, /** @type {number} */ n, /** @type {any} */ id, /** @type {any} */ order, counter = false) => takeCarried(entity, key, n, id, order, { counter }),
  stamped: (/** @type {string} */ id) => Object.hasOwn(bagTakesOf(entity), id),
  unstamp: (/** @type {string} */ id) => { delete entity.bagTakes?.[id]; },
  stamps: () => Object.entries(bagTakesOf(entity)).map(([id, take]) => ({ id, .../** @type {any} */ (take) })),
  flush,
});
test.afterEach(() => setTakeHome(null));

test('a looted stack picked up since the last save goes in: saved, taken, saved and signed for', async () => {
  const s = await standHome('log', { items: [goods(RUBY, 1)] });
  s.S.env.PROFESSIONS_OPEN = 'on';
  const entity = { stats: { strength: 100 }, ...s.kept() };
  /** @type {any} */
  const session = { landedText: null };
  setTakeHome(session);
  let saves = 0;
  const flush = async () => {
    saves++;
    const text = JSON.stringify(entity);
    await s.checkpoint(JSON.parse(text));
    session.landedText = text;
    session.onTakes(s.ws.last('ckd').tk ?? {});
    return true;
  };
  const door = accountProf({ fetch: (/** @type {string} */ url, /** @type {any} */ init) => s.S.fetch(url, init), storage: /** @type {any} */ (sessionStorageOf(SESSION_KEY, s.a)) });
  const book = createProfBook({ door, storage: /** @type {any} */ (memory()), character: () => s.a.character, sleep: () => Promise.resolve(), carry: /** @type {any} */ (handsOn(entity, flush)) });
  await flush();
  entity.items = [...entity.items, goods(RUBY, 3)];
  await s.send({ t: 'pack', q: 1, as: [{ i: '00000000000000a1', k: 'find', it: goods(RUBY, 4), n: 4 }] });
  saves = 0;
  const [first] = await book.depositMany([{ material: RUBY, qty: 4, order: 'work', counter: true }]);
  assert.deepEqual([first.ok, first.data?.loose, saves], [true, 4, 2], JSON.stringify(first));
  assert.deepEqual([heldOf(entity, RUBY), book.pendingDeposits], [0, 0]);
  // goods only the page ever heard of are given back, and nothing goes in
  entity.items.push(goods(RUBY, 5));
  session.landedText = JSON.stringify(entity);
  const [forged] = await book.depositMany([{ material: RUBY, qty: 5, order: 'work' }]);
  assert.deepEqual([forged.ok, forged.error, heldOf(entity, RUBY)], [false, 'deposit-unsaved', 5]);
});

test('the save before the take is asked only for goods the service never counted, gained since the last one taken', async () => {
  /** @type {any[]} */
  const said = [];
  const entity = { stats: { strength: 100 }, items: [goods(RUBY, 6), goods(IRON, 6)], bagItems: [], bagTakes: {} };
  /** @type {any} */
  const session = { landedText: JSON.stringify({ items: [goods(RUBY, 6), goods(IRON, 2)] }) };
  setTakeHome(session);
  let lands = true;
  const flush = async () => {
    said.push(['save', Object.keys(entity.bagTakes).length]);
    if (lands) session.landedText = JSON.stringify(entity);
    return lands;
  };
  const door = {
    account: () => 'a',
    state: async () => ({ ok: true, data: { carried: [{ material: IRON, own: 4, bought: 0 }] } }),
    deposit: async (/** @type {any[]} */ ...ask) => { said.push(['ask', ask[1], ask[2], ask[7]]); return { ok: true, data: {} }; },
  };
  const book = createProfBook({ door: /** @type {any} */ (door), storage: /** @type {any} */ (memory()), character: () => 'c', carry: /** @type {any} */ (handsOn(entity, flush)) });
  await book.refresh({ force: true });
  const put = (/** @type {string} */ material, /** @type {number} */ qty, order = 'work') => book.depositMany([{ material, qty, order }]);
  await put(RUBY, 1);
  assert.deepEqual(said.splice(0), [['save', 1], ['ask', RUBY, 1, '']], 'the last save held them all');
  session.landedText = JSON.stringify({ items: [goods(IRON, 2)] });
  await put(IRON, 4);
  await put(IRON, 1, 'all');
  assert.deepEqual(said.splice(0).map(([what]) => what), ['save', 'ask', 'save', 'ask'], 'counted goods need no voucher');
  session.landedText = JSON.stringify({ items: [] });
  await put(RUBY, 2);
  assert.deepEqual(said.splice(0).map(([what, n]) => (what === 'save' ? n : what)), [0, 1, 'ask'], 'saved whole, then taken and saved');
  session.landedText = JSON.stringify({ items: [] });
  lands = false;
  assert.equal((await put(RUBY, 2))[0].error, 'deposit-unsaved');
  assert.deepEqual([said.splice(0).length, heldOf(entity, RUBY)], [1, 3], 'a save refused: nothing taken');
});

test('with no home the page saves no more than it did and sends no voucher', () => {
  setTakeHome(null);
  assert.deepEqual([homeHeldOf(RUBY), takeWordOf('put-in-0001')], [null, '']);
  /** @type {any} */
  const session = { landedText: null };
  setTakeHome(session);
  assert.equal(homeHeldOf(RUBY), 0, 'no save taken yet: one is made first');
  session.onTakes({ 'put-in-0001': '3.sig', 'put-in-0002': 7 });
  assert.deepEqual([takeWordOf('put-in-0001'), takeWordOf('put-in-0002')], ['3.sig', '']);
  session.onTakes({});
  assert.equal(takeWordOf('put-in-0001'), '', 'the next answer leaves out what is done');
  const late = session.onTakes;
  setTakeHome({ landedText: null });
  late({ 'put-in-0001': '3.sig' });
  assert.equal(takeWordOf('put-in-0001'), '', 'a session that ended says nothing');
});

test('the home\'s session hands on the put-ins each checkpoint\'s answer signs, and none as none', () => {
  /** @type {(frame: any) => void} */
  let hear = () => {};
  const link = { listen: (/** @type {any} */ onFrame) => { hear = onFrame; }, send: () => {}, close: () => {} };
  const session = createHomeSession(/** @type {any} */ ({ io: null, id: 'r0', url: 'wss://home.invalid', link, seq: 1, mark: 'm', token: async () => null, watchHidden: () => {}, hidden: () => false }));
  /** @type {any[]} */
  const told = [];
  session.onTakes = (/** @type {any} */ words) => { told.push(words); };
  hear({ t: 'ckd', n: 1, tk: { a: '1.sig' } });
  hear({ t: 'ckd', n: 2 });
  hear({ t: 'did', n: 3, ok: true, tk: { b: '1.sig' } });
  assert.deepEqual(told, [{ a: '1.sig' }, {}]);
});
