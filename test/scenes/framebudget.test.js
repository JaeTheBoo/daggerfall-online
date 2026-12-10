// The frame loops stay under the bytecode and register ceilings in tools/frameBudget.json.
// V8 stops optimizing a function past 61,440 bytes of bytecode. Lower a ceiling in the change that shrinks a frame.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { measureBudget, format } from '../../tools/frameBudget.mjs';

test('frame bytecode and registers are within tools/frameBudget.json', async () => {
  const rows = await measureBudget();
  const over = rows.filter((r) => r[3]);
  assert.equal(over.length, 0, `over budget:\n${format(rows)}`);
});
