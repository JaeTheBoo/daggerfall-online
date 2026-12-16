// The hand-over gate (src/net/realm/handOverLaw.js): what a home took in on the page's word alone, where it only
// watches, never reaches another player. Two characters on one realm, over the real homes, the real vault and the
// real account service's trade: the honest one hands on what it earned; the one whose page forged a sword, forty
// arrows and five thousand gold hands on none of it, by a trade or by a pile.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stacks, stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { handOverGate } from '../../src/net/realm/handOverLaw.js';
import { HOME_LAW_V } from '../../src/net/realm/charHome.js';
import { standHome, skew } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const sword = (more = {}) => ({ group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, ...more });
const arrows = (/** @type {number} */ n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n });
const K = stackKeyOf(arrows(1));
const none = { items: [], gold: 0 };

/** Two characters on one realm under claims `claims` and the gate `gate`: he holds a sword and 100 gold, she 10. */
/** A room both stand in, as the relay seats each: a hand-over stands in a place (handPlace.js). */
const ROOM = 'interior:m4326545.66833';
async function two(claims, gate = 'on') {
  const A = await standHome(claims, { items: [sword()], goldPieces: 100 });
  const B = await standHome(claims, { items: [], goldPieces: 10 }, { beside: A, name: 'Brenna' });
  await A.home._seat(ROOM, true);
  await B.home._seat(ROOM, true);
  A.env.HANDOVER = gate;
  A.S.env.HANDOVER = gate;
  const his = A.kept().items.find((/** @type {any} */ it) => !stacks(it));
  return { A, B, his };
}

/** His page forges: a sword nothing made, forty arrows from nowhere, and a purse written 5,000 higher. */
async function forged(A, his) {
  const fake = sword({ uid: U(0xf0), material: 7 });
  await A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: fake }, { i: U(2), k: 'find', it: arrows(1), n: 40 }] });
  const save = await A.checkpoint({ ...A.kept(), items: [his, fake, arrows(40)], goldPieces: 5_100 });
  return { fake, save };
}

/** The lease lent for an act, as the page asks it. */
async function lent(H, n) {
  await H.home.webSocketMessage(H.ws, JSON.stringify({ t: 'lend', n }));
  const l = H.ws.last('lent');
  assert.ok(l, JSON.stringify(H.ws.frames.at(-1)));
  return { id: H.a.character, lease: l.lease, seq: l.seq };
}
const half = (H, at, sid, give, get, pick) => H.S.call('/v1/realm/trade', { ...at, sid, give, get, pick }, H.a.secret).then((r) => r.body);
const offer = (/** @type {any} */ it) => JSON.parse(JSON.stringify(it));

test('hand-over: where the home only watches, what his page forged is marked, and a trade hands on none of it', async () => {
  const { A, B, his } = await two('log');
  const { fake, save } = await forged(A, his);
  // marked as the home let it in: the piece, the count of its kind, and the gold past the home's count
  const held = /** @type {any} */ (heldOf(A.home.held.heldClock));
  assert.deepEqual([held.pb.un, held.pb.uc, held.cb.ov], [[fake.uid], { [K]: 40 }, 5_000]);
  const a = await lent(A, 1);
  const b = await lent(B, 1);
  const at = (/** @type {any} */ it) => save.items.findIndex((/** @type {any} */ x) => x.uid === it.uid);
  // the forged gold, the forged sword and the forged arrows: refused, and nothing moves
  const tries = [
    ['goldtrade1', { items: [], gold: 5_000 }, [], 'gold-unproved'],
    ['faketrade1', { items: [offer(fake)], gold: 0 }, [at(fake)], 'piece-unproved'],
    ['arrowtrade1', { items: [arrows(10)], gold: 0 }, [save.items.findIndex((/** @type {any} */ x) => stacks(x))], 'piece-unproved'],
  ];
  for (const [sid, give, pick, why] of tries) {
    assert.deepEqual(await half(B, b, sid, none, give, []), { state: 'waiting' });
    assert.deepEqual(await half(A, a, sid, give, none, pick), { state: 'refused', why }, String(sid));
  }
  // what he earned goes: the sword his first save held, and gold the forged gold leaves standing
  const honest = { items: [offer(his)], gold: 50 };
  assert.deepEqual(await half(B, b, 'honesttrade1', none, honest, []), { state: 'waiting' });
  assert.equal((await half(A, a, 'honesttrade1', honest, none, [at(his)])).state, 'done');
});

test('hand-over: once the home holds the rules, a pile gives only what it did not take in unproved', async () => {
  const { A, B, his } = await two('log');
  const { fake } = await forged(A, his);
  // the realm goes to claims on and both pages boot again under it: what the watching let in stays marked
  A.env.CLAIMS = 'on';
  skew.ms += 1000;
  for (const side of [A, B]) await side.sendOnce({ t: 'hello', hv: HOME_LAW_V, tok: await side.mint() });
  await A.send({ t: 'pack', q: 2, of: [{ uid: fake.uid }, { uid: his.uid }, { key: K, n: 10 }, { g: 50 }] });
  await B.send({ t: 'pack', q: 1, as: [{ i: U(3), k: 'pile', from: A.a.character, it: fake }, { i: U(4), k: 'pile', from: A.a.character, it: his }, { i: U(5), k: 'pile', from: A.a.character, it: arrows(1), n: 10 }] });
  assert.deepEqual(B.ws.last('packed').rs.map((r) => r.uid ?? r.no), ['wait', his.uid, 'wait']);
  // fifty of his gold is his own; five thousand more is the forged gold
  await B.send({ t: 'gain', q: 2, cs: [{ i: U(6), k: 'pile', key: A.a.character, c: 50 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(6), c: 50 }]);
  await A.send({ t: 'pack', q: 3, of: [{ g: 5_000 }] });
  await B.send({ t: 'gain', q: 3, cs: [{ i: U(7), k: 'pile', key: A.a.character, c: 5_000 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(7), c: 0, why: 'wait' }]);
  assert.equal(B.home._goldHeld(B.home.held), 60);
});

test('hand-over: with the gate off, a forged piece is handed on as it was; under claims on, nothing forged is let in', async () => {
  const off = await two('log', 'off');
  const { fake, save } = await forged(off.A, off.his);
  const a = await lent(off.A, 1);
  const b = await lent(off.B, 1);
  const give = { items: [offer(fake)], gold: 0 };
  assert.deepEqual(await half(off.B, b, 'offgate1', none, give, []), { state: 'waiting' });
  assert.equal((await half(off.A, a, 'offgate1', give, none, [save.items.findIndex((/** @type {any} */ x) => x.uid === fake.uid)])).state, 'done');
  // under claims on the forged sword never reaches the save, so there is nothing to hand on, and his own sword trades
  const on = await two('on');
  // asked where no stock stands to answer, the find is the page's word alone
  await on.A.home._seat(ROOM, false);
  await on.A.send({ t: 'pack', q: 1, as: [{ i: U(1), k: 'find', it: sword({ uid: U(0xf1), material: 7 }) }] });
  assert.equal(on.A.ws.last('packed').rs[0].no, 'source');
  assert.equal(heldOf(on.A.home.held.heldClock).pb?.un, undefined);
  const a2 = await lent(on.A, 1);
  const b2 = await lent(on.B, 1);
  const honest = { items: [offer(on.his)], gold: 0 };
  assert.deepEqual(await half(on.B, b2, 'ongate1', none, honest, []), { state: 'waiting' });
  assert.equal((await half(on.A, a2, 'ongate1', honest, none, [0])).state, 'done');
});

test('hand-over: the gate keeps a marked kind\'s marked count and the marked gold, and lets the rest go', () => {
  const save = { goldPieces: 300, items: [arrows(50)], bankAccounts: [{ accountGold: 200 }], held: { minutes: 0, seconds: 0, pb: { uc: { [K]: 30 } }, cb: { ov: 400 } } };
  const gate = handOverGate(save);
  assert.equal(gate({ ...save, items: [arrows(30)] }), null, 'twenty of fifty go, thirty marked stay');
  assert.equal(gate({ ...save, items: [arrows(29)] }), 'piece-unproved');
  assert.equal(gate({ ...save, goldPieces: 200 }), null, 'gold to 400 left of 500');
  assert.equal(gate({ ...save, goldPieces: 199 }), 'gold-unproved');
  assert.equal(handOverGate({ ...save, held: { minutes: 0, seconds: 0 } }), null, 'a save with no mark is not gated');
});
