// Goods put into the Stores that the account service never counted (server/src/packTakes.js, server-account/src/
// takeProof.js): the character's home counts what a put-in took out of the saved pack and signs it, and the service
// takes no more. Over the real vault, account service and home, with the home's object state and socket faked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { heldOf as heldClockOf } from '../../src/net/realm/heldClock.js';
import { heldOf } from '../../src/systems/materialsBag.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { takesCounted, takesOpened, takesUnproved } from '../../server/src/packTakes.js';
import { standHome } from '../homeHarness.mjs';

const RUBY = 'gem:ruby';
const DIAMOND = 'gem:diamond';
const APPLE = 'food:apple';
const OWN_ROOM = 'OnlineHome [MapID=77, BuildingKey=5]';
const ID = (/** @type {number} */ n) => `put-in-${String(n).padStart(4, '0')}`;
const UID = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const goods = (/** @type {string} */ key, /** @type {number} */ units) => ({ ...mintMaterialItem(key), stackCount: units });
const stamp = (/** @type {number} */ qty, material = RUBY, order = 'work') => ({ material, qty, order });

/** A home whose character's first save holds `save`, its Stores open, with a put-in asked of the service. */
async function stood(/** @type {Record<string, unknown>} */ save, claims = /** @type {string | null} */ ('on')) {
  const at = await standHome(claims, save);
  at.S.env.PROFESSIONS_OPEN = 'on';
  /** The page's save with `units` of `material` in the pack and the put-ins `bagTakes` marked. */
  const page = (/** @type {any[]} */ items, /** @type {Record<string, any>} */ bagTakes) =>
    at.checkpoint({ ...at.kept(), items, bagTakes });
  const words = () => at.ws.last('ckd').tk ?? {};
  const put = (/** @type {Record<string, unknown>} */ body, who = at.a) =>
    at.S.call('/v1/stores/deposit', { character: who.character, material: RUBY, order: 'work', ...body }, who.secret);
  const stores = (material = RUBY) =>
    Object.fromEntries(at.S.env.DB._raw.prepare('SELECT origin, qty FROM prof_stores WHERE char_id = ? AND material = ? AND qty > 0')
      .all(at.a.character, material).map((/** @type {any} */ row) => [row.origin, Number(row.qty)]));
  const clock = () => heldClockOf(at.home.held.heldClock);
  return { ...at, page, words, put, stores, clock };
}

for (const claims of ['on', 'log', null])
  test(`looted goods the pack gave up go in on the home's voucher, once (claims ${claims})`, async () => {
    const s = await stood({ items: [goods(RUBY, 10)] }, claims);
    await s.page([goods(RUBY, 6)], { [ID(1)]: stamp(4) });
    const v = s.words()[ID(1)];
    assert.match(v, /^4\.[0-9a-f]{64}$/);
    const ask = { qty: 4, held: 10, rid: ID(1), v };
    const made = await s.put(ask);
    assert.deepEqual([made.status, made.body.loose], [200, 4], JSON.stringify(made.body));
    assert.equal((await s.put(ask)).body.repeat, true, 'asked again, answered and not made again');
    assert.deepEqual(s.stores(), { loose: 4 });
    // the stamp taken off, the count is let go
    await s.page([goods(RUBY, 6)], {});
    assert.deepEqual([s.words(), s.clock()?.tk], [{}, undefined]);
  });

test('a put-in the pack gave nothing up for is refused, whatever the page says it held', async () => {
  const s = await stood({ items: [goods(RUBY, 3)] });
  await s.page([goods(RUBY, 3)], { [ID(1)]: stamp(200) });
  assert.deepEqual(s.words(), {}, 'nothing left the pack');
  const forged = await s.put({ qty: 200, held: 200, rid: ID(1), v: '' });
  assert.deepEqual([forged.status, forged.body.error], [409, 'deposit-unsaved']);
  // a page from before the vouchers sends none
  const old = await s.put({ qty: 200, held: 200, rid: ID(2) });
  assert.deepEqual([old.status, old.body.error], [409, 'reload']);
  // a voucher for fewer covers fewer
  await s.page([], { [ID(3)]: stamp(200) });
  const few = s.words()[ID(3)];
  assert.match(few, /^3\./);
  assert.equal((await s.put({ qty: 200, held: 203, rid: ID(3), v: few })).body.error, 'deposit-unsaved');
  assert.deepEqual(s.stores(), {});
  // and one put-in's voucher is no other's, nor another account's
  assert.equal((await s.put({ qty: 3, held: 3, rid: ID(4), v: few })).body.error, 'deposit-unsaved');
  const other = await s.S.registered('Berend');
  other.character = s.a.character;
  assert.equal((await s.put({ qty: 3, held: 3, rid: ID(3), v: few }, other)).body.error, 'deposit-unsaved');
  assert.equal((await s.put({ qty: 3, held: 3, rid: ID(3), v: few })).status, 200, 'its own is');
});

test('goods the service counted need no voucher, and lend none to the rest', async () => {
  const s = await stood({ items: [goods(RUBY, 8)] });
  s.S.env.DB._raw.prepare("INSERT INTO prof_carried (player, char_id, material, origin, qty) VALUES (?, ?, ?, 'own', 5)").run(s.a.id, s.a.character, RUBY);
  const counted = await s.put({ qty: 2, held: 8, rid: ID(1), v: '' });
  assert.deepEqual([counted.status, counted.body.own, counted.body.loose], [200, 2, undefined]);
  // three counted and three signed are three in all: the counted units are part of what left the pack
  await s.page([goods(RUBY, 5)], { [ID(2)]: stamp(6) });
  assert.match(s.words()[ID(2)], /^3\./);
  assert.equal((await s.put({ qty: 6, held: 11, rid: ID(2), v: s.words()[ID(2)] })).body.error, 'deposit-unsaved');
  await s.page([goods(RUBY, 1)], { [ID(3)]: stamp(4) });
  const both = await s.put({ qty: 4, held: 5, rid: ID(3), v: s.words()[ID(3)] });
  assert.deepEqual([both.body.own, both.body.loose], [3, 1], JSON.stringify(both.body));
});

test('one save of many put-ins: each unit gone counts for one of them', async () => {
  const s = await stood({ items: [goods(RUBY, 7), goods(DIAMOND, 2)], bagItems: [goods(RUBY, 5)] });
  await s.page([goods(RUBY, 1)], { [ID(1)]: stamp(5), [ID(2)]: stamp(9), [ID(3)]: stamp(4), [ID(4)]: stamp(2, DIAMOND) });
  // the wagon and the bag are the pack's own: 12 rubies held, 6 of them left
  const units = Object.fromEntries(Object.entries(s.words()).map(([id, word]) => [id, Number(String(word).split('.')[0])]));
  assert.deepEqual(units, { [ID(1)]: 5, [ID(2)]: 1, [ID(4)]: 2 });
});

test('goods moved to a chest of the character\'s own, or put down for others, are no put-in', async () => {
  const scene = (/** @type {any[]} */ items) => ({ scenes: [{ sceneName: OWN_ROOM, lootContainers: [{ items }] }] });
  const s = await stood({ items: [goods(RUBY, 10)], sceneCache: scene([]) });
  await s.checkpoint({ ...s.kept(), items: [], sceneCache: scene([goods(RUBY, 10)]), bagTakes: { [ID(1)]: stamp(10) } });
  assert.deepEqual(s.words(), {}, 'in the chest still');
  const s2 = await stood({ items: [goods(RUBY, 10)] });
  await s2.send({ t: 'pack', q: 1, of: [{ key: stackKeyOf(goods(RUBY, 1)), n: 6 }] });
  await s2.page([], { [ID(1)]: stamp(10) });
  assert.match(s2.words()[ID(1)], /^4\./, 'six lie down for others');
});

test('what went into the Stores is no more to hand to another character', async () => {
  const s = await stood({ items: [goods(RUBY, 10)] });
  const kind = stackKeyOf(goods(RUBY, 1));
  await s.page([goods(RUBY, 1)], { [ID(1)]: stamp(6) });
  // nine left the pack and six went in: three are gone with no word, as before
  assert.deepEqual(s.clock()?.pb?.uk, { [kind]: 3 });
  await s.send({ t: 'pack', q: 1, of: [{ key: kind, n: 9, it: goods(RUBY, 1) }] });
  assert.equal(s.clock()?.pb?.os, undefined, 'the six are not there to put down');
});

test('a put-in stands until its save marks it no more: signed with each answer, and after the home starts again', async () => {
  const s = await stood({ items: [goods(RUBY, 4)] });
  await s.page([], { [ID(1)]: stamp(4) });
  const v = s.words()[ID(1)];
  await s.page([], { [ID(1)]: stamp(4) });
  assert.equal(s.words()[ID(1)], v, 'the next save tells the same word');
  const again = await s.restart();
  await s.checkpoint({ ...s.kept(), items: [], bagTakes: { [ID(1)]: stamp(4) } }, undefined, again.ws, again.home);
  assert.equal(again.ws.last('ckd').tk[ID(1)], v, 'and the home started again');
  // a stamp turned to another material is no count of the first
  await s.checkpoint({ ...s.kept(), items: [], bagTakes: { [ID(1)]: stamp(4, DIAMOND) } }, undefined, again.ws, again.home);
  assert.equal(again.ws.last('ckd').tk, undefined);
});

test('foods, which stand one by one, are counted by the piece, and a page\'s bad marks are nothing', async () => {
  const apples = [1, 2, 3].map((n) => ({ ...mintMaterialItem(APPLE), uid: UID(n) }));
  const s = await stood({ items: apples });
  assert.equal(heldOf(s.kept(), APPLE), 3);
  await s.page(s.kept().items.slice(2), { [ID(1)]: stamp(2, APPLE) });
  assert.match(s.words()[ID(1)], /^2\./);
  assert.deepEqual(s.clock()?.pb?.aw, undefined, 'the two are not away: they are in the Stores');
  for (const marks of [[1], 'marks', { short: stamp(1) }, { [ID(2)]: { material: 'gem:nothing', qty: 1 } }, { [ID(3)]: { material: APPLE, qty: 0 } }]) {
    await s.page(s.kept().items, /** @type {any} */ (marks));
    assert.deepEqual(s.words(), {}, JSON.stringify(marks));
  }
});

test('the measuring door lets a put-in in on the page\'s word, and a service with no homes is as it was', async () => {
  const s = await stood({ items: [] });
  s.S.env.HOME_DOOR = 'measure';
  assert.equal((await s.put({ qty: 5, held: 5, rid: ID(1), v: '' })).body.loose, 5);
  assert.equal((await s.put({ qty: 5, held: 5, rid: ID(2) })).body.loose, 5, 'an older page too');
  delete s.S.env.HOME_DOOR;
  s.S.env.VAULT_KEY = '';
  assert.equal((await s.put({ qty: 5, held: 5, rid: ID(3) })).body.loose, 5);
  assert.deepEqual(s.stores(), { loose: 15 });
  // short by the page's own word stays short
  assert.equal((await s.put({ qty: 5, held: 4, rid: ID(4) })).body.error, 'carried-short');
});

test('a count reads the piece book as the settle does: put down and given away off, accepted arrivals on', () => {
  const kind = stackKeyOf(goods(RUBY, 1));
  const apple = (/** @type {number} */ n) => ({ ...mintMaterialItem(APPLE), uid: UID(n) });
  const held = { items: [goods(RUBY, 10), apple(1), apple(2), apple(3)] };
  const marked = { items: [], bagTakes: { [ID(1)]: stamp(50), [ID(2)]: stamp(9, APPLE) } };
  const unitsOf = (/** @type {any} */ book) => {
    const open = takesOpened(marked, () => held, book);
    return open && takesCounted(open, marked).map((take) => take.u);
  };
  assert.deepEqual(unitsOf(null), [10, 3]);
  assert.deepEqual(unitsOf({ on: { [kind]: 6 }, of: [[UID(1), 'print']], gv: [UID(2)] }), [4, 1]);
  assert.deepEqual(unitsOf({ sk: { [kind]: 5 } }), [15, 3], 'gone again before any save held them');
  assert.equal(takesOpened({ items: [] }, () => assert.fail('the home\'s save is not read for no put-in'), null), null);
});

/** The lines the home logs of unproved units while `act` runs. @param {() => Promise<unknown>} act */
async function unprovedSaid(act) {
  const said = /** @type {string[]} */ ([]);
  const log = console.log;
  console.log = (...words) => void said.push(words.join(' '));
  try {
    await act();
  } finally {
    console.log = log;
  }
  return said.filter((line) => line.startsWith('stores: ') && line.includes('unproved'));
}

test('goods the home took in unproved are named in its log as they go in, and go in all the same', async () => {
  const s = await stood({ items: [goods(RUBY, 4)] }, 'log');
  // six more than the home knows of: it only watches, so it takes them in and marks them
  await s.page([goods(RUBY, 10)], {});
  assert.deepEqual(s.clock()?.pb?.uc, { [stackKeyOf(goods(RUBY, 1))]: 6 });
  const clean = await unprovedSaid(() => s.page([goods(RUBY, 7)], { [ID(1)]: stamp(3) }));
  assert.deepEqual(clean, [], 'the units it knows of go first');
  const marked = await unprovedSaid(() => s.page([goods(RUBY, 2)], { [ID(1)]: stamp(3), [ID(2)]: stamp(5) }));
  assert.deepEqual(marked, [`stores: ${s.a.character} put in 5 ${RUBY}, 4 of them unproved`]);
  assert.match(s.words()[ID(2)], /^5\./, 'signed as any other');
  assert.equal((await s.put({ qty: 5, held: 7, rid: ID(2), v: s.words()[ID(2)] })).status, 200);
});

test('unproved units are shared over the put-ins of one save, single pieces by their marks', () => {
  const kind = stackKeyOf(goods(RUBY, 1));
  const apple = (/** @type {number} */ n) => ({ ...mintMaterialItem(APPLE), uid: UID(n) });
  const held = { items: [goods(RUBY, 10), apple(1), apple(2)] };
  const paged = { items: [goods(RUBY, 1), apple(2)], bagTakes: { [ID(1)]: stamp(4), [ID(2)]: stamp(5), [ID(3)]: stamp(1, APPLE) } };
  const unitsOf = (/** @type {any} */ was, /** @type {any} */ settled) => {
    const open = takesOpened(paged, () => held, was);
    assert.ok(open);
    return takesUnproved(open, takesCounted(open, paged), settled).map(({ take, unproved }) => [take.i, unproved]);
  };
  assert.deepEqual(unitsOf({ uc: { [kind]: 7 }, un: [UID(1), UID(2)] }, { uc: { [kind]: 1 }, un: [UID(2)] }), [[ID(1), 4], [ID(2), 2], [ID(3), 1]]);
  assert.deepEqual(unitsOf({ uc: { [kind]: 1 }, un: [UID(2)] }, { uc: { [kind]: 1 }, un: [UID(2)] }), [], 'marks that stay in the pack say nothing');
  assert.deepEqual(unitsOf(null, null), [], 'a home that keeps no piece book');
});
