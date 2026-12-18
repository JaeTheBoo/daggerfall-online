// A seat's refusals counted by reason (game-server/src/refusalTally.js): the whole count and each reason's, and the
// words a leave line says them in, which tools/lib/gsJournal.mjs reads back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { BLOW_REFUSALS, countRefusal, refusalReasons } from '../../game-server/src/refusalTally.js';

test('refusal tally: each refusal counts in the whole and in its reason, which answers its own count so far', () => {
  const tally = { refused: 0, why: new Map() };
  assert.equal(countRefusal(tally, BLOW_REFUSALS.outOfReach), 1);
  assert.equal(countRefusal(tally, BLOW_REFUSALS.swingPace), 1);
  assert.equal(countRefusal(tally, BLOW_REFUSALS.outOfReach), 2);
  assert.equal(tally.refused, 3);
  assert.deepEqual([...tally.why], [
    ['out of reach', 2],
    ['quicker than its swing', 1],
  ]);
});

test('refusal tally: a leave line says the reasons in the order first met, and nothing with none', () => {
  const tally = { refused: 0, why: new Map() };
  assert.equal(refusalReasons(tally.why), '');
  countRefusal(tally, BLOW_REFUSALS.noBody);
  countRefusal(tally, BLOW_REFUSALS.outOfReach);
  countRefusal(tally, BLOW_REFUSALS.outOfReach);
  assert.equal(refusalReasons(tally.why), ' (1 for no body placed yet, 2 for out of reach)');
});

test("refusal tally: a blow's reason is plain words, never a comma or bracket that would split the leave line's list, and never a server's fault", () => {
  for (const reason of Object.values(BLOW_REFUSALS)) assert.match(reason, /^[a-z' ]+$/i, reason);
  // the play stage flags these words as the server's own fault, never a seat's refusal (tools/lib/playStage.mjs)
  for (const reason of Object.values(BLOW_REFUSALS)) assert.doesNotMatch(reason, /threw|did not stand|could not land|could not keep|kept nothing/, reason);
  assert.equal(new Set(Object.values(BLOW_REFUSALS)).size, Object.keys(BLOW_REFUSALS).length, 'each reason is its own');
});
