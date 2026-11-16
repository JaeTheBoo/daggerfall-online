// The hour's ceiling, where the homes hold the rules (claims on): it bounds only the claim kinds still the page's
// word. A kind paid only out of a record the server holds (a take's gold, a receipt's roll, a sale's room) is paid
// whole, past the hour, and spends none of it. Over the real home, its claim book, its quest book and its spoils.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { hourCeiling, claimsWorked, CLAIM_KINDS, saleRoomed } from '../../src/net/realm/claimBook.js';
import { questBookOf, questTaken, questKeyOf } from '../../src/net/realm/questBook.js';
import { spoilTaken, spoilSlotsOf, spoilIdOf, spoilGoldKey } from '../../src/net/realm/spoilBook.js';
import { spoilBookSet } from '../../server/src/homeSpoils.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { standHome } from '../homeHarness.mjs';

const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const ceiling = hourCeiling(1);

test('hour, claims on: the kinds a server record pays are held, and every other kind is still the hour\'s', () => {
  const held = Object.entries(CLAIM_KINDS).filter(([, r]) => r.held).map(([k]) => k).sort();
  assert.deepEqual(held, ['bounty', 'contract', 'deed', 'quest', 'sale', 'spoil']);
  const soft = Object.entries(CLAIM_KINDS).filter(([, r]) => !r.held).map(([k]) => k).sort();
  assert.deepEqual(soft, ['cache', 'misc', 'pick', 'prize', 'sea', 'start', 'take', 'trade', 'wager']);
});

test('hour, claims on: a quest reward past the hour is paid whole; a trade asked after it is still the hour\'s', () => {
  const big = ceiling * 3;
  const qb = questTaken(questBookOf({ sd: '0'.repeat(16), n: 0 }), { s: 'S0000001', n: 0, at: 0, gold: { _gold_: Math.min(big, 1_000_000) } });
  const held = { seconds: 100, qb };
  const quest = { i: U(1), k: 'quest', key: questKeyOf('S0000001', 0, '_gold_'), c: Math.min(big, 1_000_000) };
  const w = claimsWorked(held, null, [quest], { level: 1 });
  assert.deepEqual(w.rs, [{ i: U(1), c: Math.min(big, 1_000_000) }], 'paid whole');
  // the hour was not spent by it: a page-word kind after it has the whole hour, and no more
  const t = claimsWorked(w.held, w.flags, [{ i: U(2), k: 'trade', c: 100_000 }, { i: U(3), k: 'trade', c: 100_000 }], { level: 1 });
  assert.deepEqual(t.rs, [{ i: U(2), c: 100_000 }, { i: U(3), c: ceiling - 100_000, why: 'hour' }], 'the trade, still the page\'s word, is cut');
  const again = claimsWorked(t.held, t.flags, [{ i: U(4), k: 'trade', c: 10 }], { level: 1 });
  assert.deepEqual(again.rs, [{ i: U(4), c: 0, why: 'hour' }]);
});

test('hour, claims on: a sale past the hour is paid out of its room, whole; one past its room still waits', () => {
  const room = ceiling * 4;
  const held = { seconds: 100, cb: saleRoomed(null, room, 100) };
  const w = claimsWorked(held, null, [{ i: U(1), k: 'sale', c: room }], { level: 1 });
  assert.deepEqual(w.rs, [{ i: U(1), c: room }]);
  const more = claimsWorked(w.held, w.flags, [{ i: U(2), k: 'sale', c: 1 }], { level: 1 });
  assert.deepEqual(more.rs, [{ i: U(2), c: 0, why: 'wait' }], 'no room is no sale');
});

test('hour, claims on: a receipt\'s gold past the hour is paid whole at the home; gold no roll holds pays nothing', async () => {
  const A = await standHome('on', { items: [], goldPieces: 0 });
  const gold = ceiling * 2;
  const list = [{ kind: 'gold', gold }];
  const id = spoilIdOf('raid', 'a.b.c');
  const nowS = Math.floor(Date.now() / 1000);
  spoilBookSet(A.home.held, spoilTaken(null, { id, until: nowS + 3600, level: 1, slots: spoilSlotsOf(list) }, nowS));
  await A.send({ t: 'gain', q: 1, cs: [{ i: U(1), k: 'spoil', key: spoilGoldKey(id, 0), c: gold }, { i: U(2), k: 'bounty', key: spoilGoldKey(id, 0), c: gold }] });
  assert.deepEqual(A.ws.last('gained').rs.map((/** @type {any} */ r) => r.c), [gold, 0], 'the slot once, whole; a second claim on it nothing');
  // and the hour stands for the page's own words after it
  await A.send({ t: 'gain', q: 2, cs: [{ i: U(3), k: 'take', c: ceiling * 3 }] });
  const take = A.ws.last('gained').rs[0];
  assert.ok(take.c <= ceiling, JSON.stringify(take));
  assert.equal(/** @type {any} */ (heldOf(A.home.held.heldClock)).cb?.g?.[0] <= ceiling * 1000, true);
});
