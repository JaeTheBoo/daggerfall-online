// What one character puts down for another (server/src/characterHome.js `_pack`, `_give`, `_gain`): the giver's page
// says what it put down as it does it, and the taker's home asks the giver's home, which gives it up once and at
// once. And gold a page pays out, taken off the home's count as it goes. Over the real vault and account service,
// with two homes on one realm.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stacks, stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const single = (/** @type {any} */ save) => save.items.find((it) => !stacks(it) && it.group === 'Weapons');
const K = stackKeyOf(arrows(1));

/** A room both stand in, as the relay seats each: a hand-over stands in a place (handPlace.js). */
const ROOM = 'interior:m4326545.66833';
/** Two characters on one realm: the giver holds a sword, forty arrows and 500 gold; the taker holds ten gold. */
async function two(claims = 'on') {
  const A = await standHome(claims, { items: [sword(), arrows(40)], goldPieces: 500 });
  const B = await standHome(claims, { items: [], goldPieces: 10 }, { beside: A, name: 'Brenna' });
  await A.home._seat(ROOM, true);
  await B.home._seat(ROOM, true);
  return { A, B, his: single(A.kept()) };
}

test('home handover: what one puts down the other takes at once, with no save between, and the giver has it no more', async () => {
  const { A, B, his } = await two();
  await A.send({ t: 'pack', q: 1, of: [{ uid: his.uid }, { key: K, n: 30 }, { g: 300 }] });
  assert.equal(A.ws.last('packed').ok, true);
  assert.equal(A.home._goldHeld(A.home.held), 200, 'the coin put down is off his count at once');
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: his }, { i: U(2), k: 'pile', from: A.a.character, it: arrows(1), n: 30 }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(1), uid: his.uid }, { i: U(2), most: 30 }]);
  await B.send({ t: 'gain', q: 2, cs: [{ i: U(3), k: 'pile', key: A.a.character, c: 300 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(3), c: 300 }]);
  const got = await B.checkpoint({ ...B.kept(), items: [his, arrows(30)], goldPieces: 310 }, B.home.held.owned.tn);
  assert.deepEqual([got.items.map((it) => it.uid ?? it.stackCount), got.goldPieces, B.home.held.flags ?? null], [[his.uid, 30], 310, null]);
  // nobody takes it twice, and the giver cannot take it back
  await B.send({ t: 'gain', q: 3, cs: [{ i: U(3), k: 'pile', key: A.a.character, c: 300 }, { i: U(6), k: 'pile', key: A.a.character, c: 300 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(3), c: 0, again: true, was: 300 }, { i: U(6), c: 0, why: 'wait' }]);
  await A.send({ t: 'pack', q: 2, as: [{ i: U(4), k: 'pile', from: A.a.character, it: his }, { i: U(5), k: 'pile', from: A.a.character, it: arrows(1), n: 40 }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(4), no: 'wait' }, { i: U(5), most: 10, no: 'wait' }]);
  // a giver whose page still shows it all is held to what he has left
  const kept = await A.checkpoint({ ...A.kept(), items: [his, arrows(40)], goldPieces: 500 });
  assert.deepEqual([kept.items.map((it) => it.uid ?? it.stackCount), kept.goldPieces], [[10], 200]);
});

test('home handover: only what was put down for others is given: not a piece he holds, sold or stored, nor gold he spent', async () => {
  const { A, B, his } = await two();
  // he holds it
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: his }, { i: U(2), k: 'pile', from: 'nobody', it: sword({ uid: U(77) }) }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(1), no: 'wait' }, { i: U(2), no: 'wait' }]);
  // he sold it and spent the arrows and a hundred gold: his home holds them as away, and gives none of it
  await A.send({ t: 'gain', q: 1, cs: [], sp: 100 });
  await A.checkpoint({ ...A.kept(), items: [arrows(10)], goldPieces: 400 });
  assert.equal(heldOf(A.home.held.heldClock).cb.rf, 100);
  await B.send({ t: 'pack', q: 2, as: [{ i: U(3), k: 'pile', from: A.a.character, it: his }, { i: U(4), k: 'pile', from: A.a.character, it: arrows(1), n: 30 }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(3), no: 'wait' }, { i: U(4), most: 0, no: 'wait' }]);
  await B.send({ t: 'gain', q: 3, cs: [{ i: U(5), k: 'pile', key: A.a.character, c: 100 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(5), c: 0, why: 'wait' }]);
  // and nobody offers what he does not hold
  await B.send({ t: 'pack', q: 4, of: [{ uid: his.uid }, { key: K, n: 5 }, { g: 5000 }] });
  assert.equal(B.home._goldHeld(B.home.held), 0, 'gold offered is no more than he holds');
  assert.equal(B.home._pieceBook(B.home.held), null, 'and no piece or stack he does not hold is on offer');
});

test('home handover: what is put down or sold leaves the save held at once, so no act, trade or vault reads it there', async () => {
  const { A, B, his } = await two();
  const had = () => A.kept().items.map((/** @type {any} */ it) => it.uid ?? it.stackCount);
  // put down: out of the save before anyone takes it, and before any save of the page's
  await A.send({ t: 'pack', q: 1, of: [{ uid: his.uid, it: his }, { key: K, n: 30 }] });
  assert.deepEqual([had(), A.home._pieceBook(A.home.held).on ?? null], [[10], null]);
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: his }] });
  assert.deepEqual([B.ws.last('packed').rs, had()], [[{ i: U(1), uid: his.uid }], [10]]);
  // a page that puts the given piece and the arrows back in its save is held to what is left
  const kept = await A.checkpoint({ ...A.kept(), items: [his, arrows(40)] });
  assert.deepEqual(kept.items.map((/** @type {any} */ it) => it.uid ?? it.stackCount), [10]);
  // sold at a counter: gone from the save at once too
  const C = await standHome('on', { items: [sword()], goldPieces: 0 });
  const hers = single(C.kept());
  await C.send({ t: 'pack', q: 1, of: [{ uid: hers.uid, sold: 1 }] });
  assert.deepEqual([C.kept().items.length, C.home._pieceBook(C.home.held).gv], [0, [hers.uid]]);
  // what left with no word is gone: back in a later save it is dropped, and the fall of a stack gives no room
  const D = await standHome('on', { items: [sword(), arrows(40)] });
  const lost = single(D.kept());
  await D.checkpoint({ ...D.kept(), items: [arrows(10)] });
  const back = await D.checkpoint({ ...D.kept(), items: [lost, arrows(40)] });
  assert.deepEqual([back.items.map((/** @type {any} */ it) => it.uid ?? it.stackCount), D.home.held.flags], [[10], { 'item-gone': 1, 'item-stack': 1 }]);
});

test('home handover: what nobody took is the giver\'s own again, and then it is on offer no more', async () => {
  const { A, B, his } = await two();
  await A.send({ t: 'pack', q: 1, of: [{ uid: his.uid }, { key: K, n: 30 }, { g: 300 }] });
  await A.send({ t: 'pack', q: 2, as: [{ i: U(1), k: 'pile', from: A.a.character, it: his }, { i: U(2), k: 'pile', from: A.a.character, it: arrows(1), n: 40 }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(1), has: true }, { i: U(2), most: 40 }]);
  await A.send({ t: 'gain', q: 3, cs: [{ i: U(3), k: 'pile', key: A.a.character, c: 300 }] });
  assert.deepEqual(A.ws.last('gained').rs, [{ i: U(3), c: 300 }]);
  const kept = await A.checkpoint({ ...A.kept(), items: [his, arrows(40)], goldPieces: 500 }, A.home.held.owned.tn);
  assert.deepEqual([kept.items.map((it) => it.uid ?? it.stackCount), kept.goldPieces, A.home.held.flags ?? null], [[his.uid, 40], 500, null]);
  await B.send({ t: 'pack', q: 1, as: [{ i: U(4), k: 'pile', from: A.a.character, it: his }, { i: U(5), k: 'pile', from: A.a.character, it: arrows(1), n: 30 }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(4), no: 'wait' }, { i: U(5), most: 0, no: 'wait' }]);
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
  // more than he holds is no more than he holds, and a fold writes it into the save
  await send({ t: 'gain', q: 2, cs: [], sp: 9_999 });
  assert.equal(home._goldHeld(home.held), 0);
  home._debit(home.held);
  assert.equal(JSON.parse(home.held.save).goldPieces, 0);
});

test('home handover: a piece given away comes straight back when the one who has it puts it down again', async () => {
  const { A, B, his } = await two();
  await A.send({ t: 'pack', q: 1, of: [{ uid: his.uid }] });
  await B.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'pile', from: A.a.character, it: his }] });
  assert.deepEqual(B.ws.last('packed').rs, [{ i: U(1), uid: his.uid }]);
  // she puts it down again before he has saved: his home, whose save still holds it, asks hers all the same
  await B.send({ t: 'pack', q: 2, of: [{ uid: his.uid }] });
  await A.send({ t: 'pack', q: 2, as: [{ i: U(2), k: 'pile', from: B.a.character, it: his }] });
  assert.deepEqual(A.ws.last('packed').rs, [{ i: U(2), uid: his.uid }]);
  const kept = await A.checkpoint({ ...A.kept(), items: [his, arrows(40)] });
  assert.deepEqual(kept.items.map((it) => it.uid ?? it.stackCount), [his.uid, 40], 'his again at the save');
  const hers = await B.checkpoint({ ...B.kept(), items: [his] }, B.home.held.owned.tn);
  assert.equal(hers.items.length, 0, 'and hers no more');
});
