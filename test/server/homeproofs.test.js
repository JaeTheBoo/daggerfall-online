// The proof door (server/src/homeProofs.js, src/net/realm/proofBook.js): a prover's word on a claim, an arrival and
// a change of power, each proof spent once by its id, the prover's own book kept on the held clock, and a home that
// only watches judging a refusal by the rules it had before.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { claimsProved, packProved, proofsWaited } from '../../server/src/homeProofs.js';
import { proofBookOf, proofSpentIn, proofValid, proofWordOf, PROOF_CHARS_MAX, PROOF_SPENT_MAX, proofSpend } from '../../src/net/realm/proofBook.js';
import { claimValid } from '../../src/net/realm/claimBook.js';
import { arrivalValid, stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';

const id = (n) => n.toString(16).padStart(16, '0');
const atOf = (kind, pv) => ({ env: {}, id: 'c1', account: 'a1', level: 3, seconds: 0, rooms: [], mode: 'on', save: () => null, book: pv?.[kind]?.b ?? null });
/** A prover that pays what its proof's text names, by the proof's own id, and counts what it was asked. */
const provers = {
  rcpt: {
    gold: (at, c) => (typeof c.pf?.r === 'string' ? { id: c.pf.r, c: c.pf.c, b: { n: (at.book?.n ?? 0) + 1 } } : c.pf ? { no: 'forged' } : null),
    piece: (_at, a) => (a.pf?.r ? { id: a.pf.r, ...(a.pf.n ? { n: a.pf.n } : {}) } : a.pf ? { no: 'forged' } : null),
    power: (_at, u, was) => (u.pf?.r && was ? { id: u.pf.r } : { no: 'forged' }),
  },
};

test('the proof door: a claim its prover proves pays the proof\'s coin once, by the proof\'s id', async () => {
  const held = newHeld();
  const claims = [
    { i: id(1), k: 'rcpt', c: 999_999, pf: { r: 'r1', c: 400 } },
    { i: id(2), k: 'rcpt', c: 400, pf: { r: 'r1', c: 400 } },
    { i: id(3), k: 'rcpt', c: 50 },
    { i: id(4), k: 'rcpt', c: 50, pf: { x: 1 } },
    { i: id(5), k: 'misc', c: 20 },
  ];
  const on = await claimsProved(held, null, claims, atOf, { log: false, provers });
  // the proof's coin, not the page's number; the same proof again under another claim pays nothing
  assert.deepEqual(on.rs, [{ i: id(1), c: 400, pv: 1 }, { i: id(2), c: 0, why: 'spent' }, { i: id(4), c: 0, why: 'forged' }]);
  assert.equal(on.c, 400);
  // a claim its prover has no word on, and a kind with no prover, are the claim book's as before
  assert.deepEqual(on.left.map((c) => c.i), [id(3), id(5)]);
  assert.deepEqual(on.flags, { spent: 1, forged: 1 });
  // the proof is spent on the held clock, which keeps it and the prover's own book through a save
  const clock = heldOf(JSON.parse(JSON.stringify(on.held)));
  assert.ok(proofSpentIn(clock.pv, 'rcpt', 'r1'));
  assert.deepEqual(clock.pv.rcpt.b, { n: 2 });
  assert.deepEqual(clock.cb.ri, [[id(1), 400]]);
  // the claim asked again by its id is left to the claim book, which answers it again
  const again = await claimsProved(clock, null, [claims[0]], atOf, { log: false, provers });
  assert.deepEqual([again.rs, again.left.map((c) => c.i)], [[], [id(1)]]);
  // a later frame with the spent proof is refused too
  const later = await claimsProved(clock, null, [{ i: id(9), k: 'rcpt', c: 400, pf: { r: 'r1', c: 400 } }], atOf, { log: false, provers });
  assert.deepEqual(later.rs, [{ i: id(9), c: 0, why: 'spent' }]);
});

test('the proof door: where the home only watches, a refusal is counted and the claim judged as before', async () => {
  const w = await claimsProved(newHeld(), null, [{ i: id(1), k: 'rcpt', c: 50, pf: { x: 1 } }, { i: id(2), k: 'rcpt', c: 80, pf: { r: 'r2', c: 80 } }], atOf, { log: true, provers });
  assert.deepEqual(w.rs, [{ i: id(2), c: 80, pv: 1 }]);
  assert.deepEqual(w.left.map((c) => c.i), [id(1)]);
  assert.deepEqual(w.flags, { 'log-forged': 1 });
});

test('the proof door: an arrival and a change of power its prover proves are named proved; a stack gets room', async () => {
  const arrow = { group: 'Weapons', templateIndex: 131, stackCount: 1, name: 'Arrow' };
  const blade = { uid: 'a'.repeat(16), group: 'Weapons', templateIndex: 113, name: 'Dagger' };
  const m = {
    as: [
      { i: id(1), k: 'rcpt', it: blade, pf: { r: 'p1' } },
      { i: id(2), k: 'rcpt', it: arrow, n: 30, pf: { r: 'p2', n: 20 } },
      { i: id(3), k: 'rcpt', it: { ...blade, uid: 'b'.repeat(16) }, pf: { r: 'p1' } },
      { i: id(4), k: 'find', it: blade },
    ],
    us: [{ i: id(5), k: 'rcpt', it: blade, pf: { r: 'p3' } }, { i: id(6), it: blade }],
  };
  const mine = (uid) => (uid === blade.uid ? blade : null);
  const v = await packProved(newHeld(), null, null, m, mine, atOf, { log: false, provers });
  assert.deepEqual([...v.stocked], [id(1)]);
  assert.deepEqual([...v.powered], [id(5)]);
  assert.deepEqual([...v.no], [[id(3), 'spent']]);
  assert.equal(v.book.sk[stackKeyOf(arrow)], 20);
  assert.deepEqual(v.flags, { 'item-spent': 1 });
  assert.ok(['p1', 'p2', 'p3'].every((r) => proofSpentIn(v.held.pv, 'rcpt', r)));
});

test('the proof door: an arrival answered wait after its proof held is that proof\'s still when the page asks again', async () => {
  const arrow = { group: 'Weapons', templateIndex: 131, stackCount: 1, name: 'Arrow' };
  const blade = { uid: 'a'.repeat(16), group: 'Weapons', templateIndex: 113, name: 'Dagger' };
  const m = { as: [{ i: id(1), k: 'rcpt', it: arrow, n: 30, pf: { r: 'p2', n: 20 } }, { i: id(2), k: 'rcpt', it: blade, pf: { r: 'p1' } }] };
  const first = await packProved(newHeld(), null, null, m, () => null, atOf, { log: false, provers });
  // the home went on to answer both wait: each is kept proved for the page's next ask
  const again = proofsWaited(new Map(), first.spends, [{ i: id(1), no: 'wait' }, { i: id(2), no: 'wait' }]);
  assert.deepEqual([...again.keys()], [id(1), id(2)]);
  const next = await packProved(first.held, first.book, null, m, () => null, atOf, { log: false, provers, again });
  assert.deepEqual([[...next.stocked], [...next.no], next.book.sk[stackKeyOf(arrow)]], [[id(2)], [], 20], 'proved again, the room given once');
  // the same ask with another piece is no proof of it: its proof is spent
  const swapped = { as: [{ i: id(2), k: 'rcpt', it: { ...blade, name: 'Daedric Dagger', material: 9 }, pf: { r: 'p1' } }] };
  assert.deepEqual([...(await packProved(first.held, first.book, null, swapped, () => null, atOf, { log: false, provers, again })).no], [[id(2), 'spent']]);
  // taken, it is let go: the same proof asked once more is refused
  const taken = proofsWaited(again, next.spends, [{ i: id(1) }, { i: id(2), uid: blade.uid }]);
  assert.equal(taken.size, 0);
  const twice = await packProved(next.held, next.book, null, m, () => null, atOf, { log: false, provers, again: taken });
  assert.deepEqual([...twice.no], [[id(1), 'spent'], [id(2), 'spent']]);
  // a prover's wait keeps nothing of its own book
  const waiting = { rcpt: { ...provers.rcpt, piece: () => ({ no: 'wait', b: { took: 1 } }) } };
  const w = await packProved(newHeld(), null, null, m, () => null, atOf, { log: false, provers: waiting });
  assert.equal(w.held.pv?.rcpt?.b, undefined);
});

test('the proof door: a proof\'s shape bounds it, and a prover\'s word is kept to its shape', () => {
  assert.equal(proofValid(undefined), true);
  assert.equal(proofValid('x'.repeat(PROOF_CHARS_MAX)), true);
  assert.equal(proofValid('x'.repeat(PROOF_CHARS_MAX + 1)), false);
  assert.equal(proofValid({ a: 'x'.repeat(PROOF_CHARS_MAX) }), false);
  assert.equal(proofValid(''), false);
  assert.equal(proofValid([1]), false);
  assert.equal(claimValid({ i: id(1), k: 'rcpt', c: 5, pf: 'x'.repeat(PROOF_CHARS_MAX + 1) }), false);
  assert.equal(claimValid({ i: id(1), k: 'rcpt', c: 5, pf: { r: 'a' } }), true);
  assert.equal(arrivalValid({ i: id(1), k: 'rcpt', it: { name: 'x' }, pf: 7 }), false);
  assert.deepEqual(proofWordOf({ id: 'a', c: -1 }), null);
  assert.deepEqual(proofWordOf({ no: 'Bad Reason' }), null);
  assert.deepEqual(proofWordOf({ id: 'a', c: 5, x: 1 }), { id: 'a', c: 5 });
  // a kind keeps its newest spent proofs
  let pv = null;
  for (let n = 0; n <= PROOF_SPENT_MAX; n++) pv = proofSpend(pv, 'rcpt', `r${n}`);
  assert.equal(proofBookOf(pv).rcpt.s.length, PROOF_SPENT_MAX);
  assert.equal(proofSpentIn(pv, 'rcpt', 'r0'), false);
  assert.equal(proofSpentIn(pv, 'rcpt', `r${PROOF_SPENT_MAX}`), true);
});
