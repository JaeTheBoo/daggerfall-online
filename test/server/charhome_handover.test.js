// What one character puts down for another (server/src/characterHome.js `_give`, `_pack`, `_gain`): the taker's home
// asks the giver's home, which gives it up once. And gold a page pays out, taken off the home's count at once. Over
// the real vault and account service, with two homes on one realm.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stacks } from '../../src/net/realm/pieceBook.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const single = (/** @type {any} */ save) => save.items.find((it) => !stacks(it) && it.group === 'Weapons');
const purse = (/** @type {any} */ home) => JSON.parse(home.held.save).goldPieces;

/** Two characters on one realm: the giver holds a sword, forty arrows and 500 gold; the taker holds nothing. */
async function two(claims = 'on') {
  const A = await standHome(claims, { items: [sword(), arrows(40)], goldPieces: 500 });
  const B = await standHome(claims, { items: [], goldPieces: 10 }, { beside: A, name: 'Brenna' });
  return { A, B, his: single(A.kept()) };
}

test('home handover: a piece, a stack and gold put down for another are taken once, and the giver no longer has them', async () => {
  const { A, B, his } = await two();
  // the giver's save without them: they are away, and his home holds the room they left
  await A.checkpoint({ ...A.kept(), items: [arrows(10)], goldPieces: 200 });
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: his }, { i: U(2), k: 'pile', from: A.a.character, it: arrows(1), n: 30 }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(1), uid: his.uid }, { i: U(2), most: 30 }]);
  await B.send({ t: 'gain', q: 2, cs: [{ i: U(3), k: 'pile', key: A.a.character, c: 300 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(3), c: 300 }]);
  const got = await B.checkpoint({ ...B.kept(), items: [his, arrows(30)], goldPieces: 310 }, B.home.held.owned.tn);
  assert.deepEqual([got.items.map((it) => it.uid ?? it.stackCount), got.goldPieces, B.home.held.flags ?? null], [[his.uid, 30], 310, null]);
  // the giver cannot take any of it back, and nobody can take it twice
  await A.send({ t: 'pack', q: 3, as: [{ i: U(4), k: 'back', it: his }, { i: U(5), k: 'find', it: arrows(1), n: 40 }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(4), no: 'source' }, { i: U(5), most: 10, no: 'source' }]);
  const kept = await A.checkpoint({ ...A.kept(), items: [his, arrows(40)], goldPieces: 500 });
  assert.deepEqual([kept.items.map((it) => it.uid ?? it.stackCount), kept.goldPieces], [[10], 200], 'his save is held to what he has left');
  await B.send({ t: 'gain', q: 4, cs: [{ i: U(3), k: 'pile', key: A.a.character, c: 300 }, { i: U(6), k: 'pile', key: A.a.character, c: 300 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(3), c: 0, again: true, was: 300 }, { i: U(6), c: 0, why: 'wait' }]);
});

test('home handover: a piece its giver still holds is not given, and the taker is told to wait; a name proves nothing', async () => {
  const { A, B, his } = await two();
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: his }, { i: U(2), k: 'pile', from: 'nobody', it: sword({ uid: U(77) }) }, { i: U(3), k: 'pile', from: A.a.character, it: arrows(1), n: 5 }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(1), no: 'wait' }, { i: U(2), no: 'wait' }, { i: U(3), most: 0, no: 'wait' }]);
  assert.deepEqual(B.home.held.flags, { 'item-wait': 3 });
  await B.send({ t: 'gain', q: 2, cs: [{ i: U(4), k: 'pile', key: A.a.character, c: 50 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(4), c: 0, why: 'wait' }], 'his gold has not left his purse');
  assert.equal(single(A.kept()).uid, his.uid, 'the giver keeps it');
});

test('home spends: gold a page pays out comes off the home\'s count at once, in one small write, and may come back', async () => {
  const { home, ws, send, state, checkpoint } = await standHome('on', { goldPieces: 500 });
  const text = home.held.save;
  const before = state.writes.put;
  await send({ t: 'gain', q: 1, cs: [], sp: 120 });
  assert.equal(ws.last('gained').ok, true);
  assert.equal(state.writes.put - before, 1);
  assert.equal(home.held.save, text, 'the save is not rewritten');
  assert.equal(home._goldHeld(home.held), 380, 'the home\'s count is the purse now');
  assert.equal(JSON.parse(home._spent(home.held, home.held.save)).goldPieces, 380, 'and what the game server reads');
  assert.equal(heldOf(home.held.heldClock).cb.rf, 120, 'with room for it to come back');
  // the page's save agrees, so nothing is said; the payment undone comes back with no word
  assert.equal((await checkpoint({ ...JSON.parse(text), goldPieces: 380 })).goldPieces, 380);
  assert.equal((await checkpoint({ ...JSON.parse(home.held.save), goldPieces: 500 })).goldPieces, 500);
  assert.equal(home.held.flags ?? null, null);
  // more than he holds is no more than he holds
  await send({ t: 'gain', q: 2, cs: [], sp: 9_999 });
  assert.equal(home._goldHeld(home.held), 0);
  // a commit carries it
  skew(home);
});

/** The home's commit, run now: its save in the vault holds the gold paid out. @param {any} home */
function skew(home) {
  home._debit(home.held);
  assert.equal(JSON.parse(home.held.save).goldPieces, 0, 'a fold writes it into the save');
}
