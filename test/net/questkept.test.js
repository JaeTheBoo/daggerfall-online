// A quest's gold kept for its steps (src/net/realm/questKept.js): kept on its take once per reward, carried by the
// held clock, given up the moment its steps are on the record, and let go with its take.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { questBookSeeded, questTaken, questKeyOf, questKilled, questEnded, questPieceProved } from '../../src/net/realm/questBook.js';
import { questClaimKept, questClaimsDue } from '../../src/net/realm/questKept.js';
import { claimsWorked } from '../../src/net/realm/claimBook.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';

const fresh = () => questBookSeeded(null, () => '00000000000000aa');
const id = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
const steps = { _gold_: [['k16']], _fee_: [['i:_letter_']] };
const took = () => questTaken(fresh(), { s: 'A', n: 0, at: 0, gold: { _gold_: 400, _fee_: 30 }, prints: { _letter_: ['p', 1] }, steps });
const claim = (/** @type {number} */ i, sym = '_gold_', c = 400) => ({ i: id(i), k: 'quest', key: questKeyOf('A', 0, sym), c });

test('quest gold kept: once per reward and per id, only for gold its take holds, and carried by the held clock', () => {
  const one = questClaimKept(took(), claim(1));
  assert.equal(one.kept, true);
  assert.deepEqual(one.book?.t?.[0].kc, [[id(1), '_gold_', 400]]);
  // asked again by its id, or the same reward by another, it is kept once
  assert.deepEqual(questClaimKept(one.book, claim(1)).book, one.book);
  const twice = questClaimKept(one.book, claim(2, '_gold_', 9));
  assert.deepEqual([twice.kept, twice.book?.t?.[0].kc], [true, [[id(1), '_gold_', 400]]]);
  // gold the take does not hold, and a take that is none, keep nothing
  assert.equal(questClaimKept(took(), claim(3, '_none_')).kept, false);
  assert.equal(questClaimKept(took(), { ...claim(4), key: questKeyOf('B', 0, '_gold_') }).kept, false);
  // through the held clock, as a home's restart reads it
  const clock = heldOf(JSON.parse(JSON.stringify({ ...newHeld(), qb: one.book })));
  assert.deepEqual(/** @type {any} */ (clock)?.qb?.t?.[0].kc, [[id(1), '_gold_', 400]]);
});

test('quest gold kept: due the moment its own steps are on the record, let go with an ended take', () => {
  let b = questClaimKept(took(), claim(1)).book;
  b = questClaimKept(b, claim(2, '_fee_', 30)).book;
  assert.deepEqual(questClaimsDue(b, []).due, [], 'no step yet');
  // the kill is the gold's step, not the fee's
  const slain = questClaimsDue(questKilled(b, 16), []);
  assert.deepEqual(slain.due, [{ i: id(1), k: 'quest', key: questKeyOf('A', 0, '_gold_'), c: 400 }]);
  assert.deepEqual(slain.book?.t?.[0].kc, [[id(2), '_fee_', 30]]);
  // the letter packed is the fee's
  const packed = questClaimsDue(questPieceProved(slain.book, questKeyOf('A', 0, '_letter_'), 'p').book, []);
  assert.deepEqual(packed.due.map((c) => c.i), [id(2)]);
  assert.equal(packed.book?.t?.[0].kc, undefined);
  // paid through the claim book, as the page's own ask: what was minted, once
  const w = claimsWorked({ ...newHeld(), qb: slain.book }, null, slain.due, { level: 1 });
  assert.equal(w.c, 400);
  assert.equal(claimsWorked(w.held, null, slain.due, { level: 1 }).c, 0);
  // an ended take lets its claims go
  assert.deepEqual(questClaimsDue(questKilled(questEnded(b, 'A'), 16), []).due, []);
});
