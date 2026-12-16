// The purse where the home holds the rules (claims on): the home's count is the purse. An honest character sells a
// sword at a counter and keeps every coin of it, through the checkpoint and a restart. A page that writes its purse
// higher, mints a letter of credit, or claims gold from a source nobody named (the console's and the probes' door)
// keeps none of it, and its own honest gold stands.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { letterOfCredit } from '../../src/systems/inventory.js';
import { itemWorth } from '../../src/systems/item/itemLaw.js';
import { countGold } from '../../src/net/realm/homeChange.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { SALE_ROOM_S } from '../../src/net/realm/claimBook.js';
import { standHome, skew } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = () => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1 });
const gold = (/** @type {any} */ save) => countGold(save).c + countGold(save).p;

/** He sells his sword at a counter for its worth, honestly: the home holds it sold, pays the sale, and his save says so. */
async function sold(A) {
  const his = A.kept().items.find((/** @type {any} */ it) => it.uid);
  const worth = itemWorth(his);
  await A.send({ t: 'pack', q: 1, of: [{ uid: his.uid, sold: 1 }] });
  await A.send({ t: 'gain', q: 2, cs: [{ i: U(1), k: 'sale', c: worth }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(1), c: worth }]);
  const save = await A.checkpoint({ ...A.kept(), items: [], goldPieces: 100 + worth });
  return { his, worth, save };
}

test('purse, claims on: an honest sale is kept whole, through the checkpoint and a restart', async () => {
  const A = await standHome('on', { items: [sword()], goldPieces: 100 });
  const { worth, save } = await sold(A);
  assert.ok(worth > 0);
  assert.deepEqual([save.goldPieces, save.items.length, A.home.held.flags ?? null], [100 + worth, 0, null]);
  const back = await A.restart();
  assert.equal(JSON.parse(back.home.held.save).goldPieces, 100 + worth, 'the vault holds it');
});

/** Longer than a sale's room lasts, in milliseconds. */
const PAST_A_ROOM_MS = (SALE_ROOM_S + 30) * 1000;

test('purse, claims on: a sale long after the last checkpoint is paid, its room counted from the sale (mutants: the clock as it was last kept)', async () => {
  const A = await standHome('on', { items: [sword()], goldPieces: 100 });
  skew.ms += PAST_A_ROOM_MS;
  const { worth, save } = await sold(A);
  assert.deepEqual([save.goldPieces, save.items.length, A.home.held.flags ?? null], [100 + worth, 0, null]);
});

test('purse, claims on: the room of a sale nobody claimed is gone at the next sale, not added to it (mutants: lapsed room kept)', async () => {
  const A = await standHome('on', { items: [sword(), sword()], goldPieces: 100 });
  const [first, second] = A.kept().items.filter((/** @type {any} */ it) => it.uid);
  const worth = itemWorth(second);
  await A.send({ t: 'pack', q: 1, of: [{ uid: first.uid, sold: 1 }] });
  skew.ms += PAST_A_ROOM_MS;
  await A.send({ t: 'pack', q: 2, of: [{ uid: second.uid, sold: 1 }] });
  await A.send({ t: 'gain', q: 3, cs: [{ i: U(1), k: 'sale', c: itemWorth(first) + worth }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(1), c: 0, why: 'wait' }], 'the two together are past the room');
  await A.send({ t: 'gain', q: 4, cs: [{ i: U(2), k: 'sale', c: worth }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(2), c: worth }], 'the second is paid whole');
});

test('purse, claims on: gold written into the save, a forged letter, an unnamed source and a sale twice are not kept', async () => {
  const A = await standHome('on', { items: [sword()], goldPieces: 100 });
  const { worth, save } = await sold(A);
  const honest = 100 + worth;
  // the purse written 5,000 higher at a checkpoint: cut back to the home's count, and counted
  const written = await A.checkpoint({ ...save, goldPieces: honest + 5_000 });
  assert.equal(gold(written), honest);
  assert.equal(A.home.held.flags?.purse, 1);
  // a letter of credit the page minted itself: paper is gold, and none of it is kept
  const lettered = await A.checkpoint({ ...save, items: [letterOfCredit(5_000)] });
  assert.equal(gold(lettered), honest);
  // the probes' and the console's door names no source: paid nothing, and the same gold written in is cut
  await A.send({ t: 'gain', q: 3, cs: [{ i: U(2), k: 'misc', c: 30 }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(2), c: 0, why: 'cap' }]);
  assert.equal(gold(await A.checkpoint({ ...save, goldPieces: honest + 30 })), honest);
  // the sale asked again, by its id and by a new one: nothing more
  await A.send({ t: 'gain', q: 4, cs: [{ i: U(1), k: 'sale', c: worth }, { i: U(3), k: 'sale', c: worth }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(1), c: 0, again: true, was: worth }, { i: U(3), c: 0, why: 'wait' }]);
  assert.equal(gold(await A.checkpoint({ ...save, goldPieces: honest + worth })), honest);
  // his honest gold stands, and nothing he forged is marked as his to hand on
  assert.equal(gold(A.kept()), honest);
  assert.equal(heldOf(A.home.held.heldClock).cb?.ov, undefined);
});

test('purse, where the home only watches: the forged gold stands, and is marked past the home\'s count', async () => {
  const A = await standHome('log', { items: [sword()], goldPieces: 100 });
  const { worth, save } = await sold(A);
  await A.send({ t: 'gain', q: 3, cs: [{ i: U(2), k: 'misc', c: 30 }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(2), c: 30, why: 'cap' }]);
  const written = await A.checkpoint({ ...save, goldPieces: 100 + worth + 30 + 5_000 });
  assert.equal(gold(written), 100 + worth + 30 + 5_000);
  assert.equal(heldOf(A.home.held.heldClock).cb?.ov, 5_030);
  assert.deepEqual(Object.keys(A.home.held.flags ?? {}).sort(), ['log-cap', 'log-purse']);
});
