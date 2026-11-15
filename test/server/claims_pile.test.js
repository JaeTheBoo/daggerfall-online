// Gold one character puts down for another, where the homes hold the rules (claims on): the taker is paid only what
// the giver's home gave up, once. Two characters on one realm over the real homes: he puts down forty, she picks it
// up and keeps it. Her page asking again, asking for more, asking of someone who put nothing down, his page writing
// his purse back up, and his page putting down more than he holds each mint nothing: the realm holds 110 gold.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { countGold } from '../../src/net/realm/homeChange.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const gold = (/** @type {any} */ save) => countGold(save).c + countGold(save).p;

/** A room both stand in, as the relay seats each: a hand-over stands in a place (handPlace.js). */
const ROOM = 'interior:m4326545.66833';
async function two() {
  const A = await standHome('on', { items: [], goldPieces: 100 });
  const B = await standHome('on', { items: [], goldPieces: 10 }, { beside: A, name: 'Brenna' });
  await A.home._seat(ROOM, true);
  await B.home._seat(ROOM, true);
  return { A, B };
}

test('pile gold, claims on: what he put down she picks up and keeps, and both saves agree', async () => {
  const { A, B } = await two();
  await A.send({ t: 'pack', q: 1, of: [{ g: 40 }] });
  assert.equal(A.ws.last('packed').ok, true);
  assert.equal(gold(await A.checkpoint({ ...A.kept(), goldPieces: 60 })), 60);
  await B.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'pile', key: A.a.character, c: 40 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(1), c: 40 }]);
  assert.equal(gold(await B.checkpoint({ ...B.kept(), goldPieces: 50 })), 50);
  assert.deepEqual([A.home.held.flags ?? null, B.home.held.flags ?? null], [null, null]);
});

test('pile gold, claims on: asked again, asked for more, of nobody, or his purse written back, it mints nothing', async () => {
  const { A, B } = await two();
  const him = A.a.character;
  await A.send({ t: 'pack', q: 1, of: [{ g: 40 }] });
  await B.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'pile', key: him, c: 40 }] });
  // the same pile asked again, by its id and by a new one
  await B.send({ t: 'gain', q: 2, cs: [{ i: U(1), k: 'pile', key: him, c: 40 }, { i: U(2), k: 'pile', key: him, c: 40 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(1), c: 0, again: true, was: 40 }, { i: U(2), c: 0, why: 'wait' }]);
  // more than he put down, gold of a character who put nothing down, and her own gold she never put down
  await A.send({ t: 'pack', q: 2, of: [{ g: 10 }] });
  await B.send({ t: 'gain', q: 3, cs: [{ i: U(3), k: 'pile', key: him, c: 500 }, { i: U(4), k: 'pile', key: 'c'.repeat(20), c: 40 }, { i: U(5), k: 'pile', key: B.a.character, c: 40 }] });
  assert.deepEqual(B.ws.last('gained').rs.map((/** @type {any} */ r) => [r.c, r.why]), [[0, 'wait'], [0, 'wait'], [0, 'wait']]);
  // his page writes back up the gold he put down: cut to the home's count
  assert.equal(gold(await A.checkpoint({ ...A.kept(), goldPieces: 100 })), 50);
  // his page puts down more than he holds: no more is given than his home counts
  await A.send({ t: 'pack', q: 3, of: [{ g: 5_000 }] });
  await B.send({ t: 'gain', q: 4, cs: [{ i: U(6), k: 'pile', key: him, c: 5_000 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(6), c: 0, why: 'wait' }]);
  await B.send({ t: 'gain', q: 5, cs: [{ i: U(7), k: 'pile', key: him, c: 60 }] });
  assert.deepEqual(B.ws.last('gained').rs, [{ i: U(7), c: 60 }], 'the ten and the fifty he truly put down');
  // the realm holds what it held, his and hers
  const his = gold(await A.checkpoint({ ...A.kept(), goldPieces: 0 }));
  const hers = gold(await B.checkpoint({ ...B.kept(), goldPieces: 5_110 }));
  assert.deepEqual([his, hers, his + hers], [0, 110, 110]);
});

test('hand-over, claims on: it stands where it was put down: a taker elsewhere, or seated nowhere, gets nothing', async () => {
  const { A, B } = await two();
  const him = A.a.character;
  const ask = async (/** @type {number} */ n) => {
    await B.send({ t: 'gain', q: n, cs: [{ i: U(n), k: 'pile', key: him, c: 60 }] });
    return B.ws.last('gained').rs.map((/** @type {any} */ r) => [r.c, r.why]);
  };
  await A.send({ t: 'pack', q: 1, of: [{ g: 60 }] });
  // she sits in a dungeon across the map: his home gives her nothing
  await B.home._seat(ROOM, false);
  await B.home._seat('dungeon:m187853213', true);
  assert.deepEqual(await ask(1), [[0, 'wait']]);
  // no relay seated her anywhere: the same
  await B.home._seat('dungeon:m187853213', false);
  assert.deepEqual(await ask(2), [[0, 'wait']]);
  // she walks into the room he put it down in, and takes it
  await B.home._seat(ROOM, true);
  assert.deepEqual(await ask(3), [[60, undefined]]);
  assert.equal(gold(await B.checkpoint({ ...B.kept(), goldPieces: 70 })), 70);
  assert.deepEqual(Object.keys(A.home.held.flags ?? {}).sort(), ['hand-none', 'hand-place']);
});
