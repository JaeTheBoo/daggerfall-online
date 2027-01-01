// @ts-check
// The Gatherer affix in an act's report (src/net/gathererLaw.js): the chance it asks for, held to the affix's own most.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { gathererChance } from '../../src/net/gathererLaw.js';
import { SUPPORT_MOST } from '../../src/systems/loot/supportAffixes.js';

test('a report’s chance is its affix’s per cent, never past the most gear can give, and none for a crafted word', () => {
  assert.equal(gathererChance({ gatherer: 10 }), 0.1);
  assert.equal(gathererChance({ gatherer: 900 }), SUPPORT_MOST.gatherer / 100);
  for (const gatherer of [-5, 0, NaN, Infinity, '25', null, {}]) assert.equal(gathererChance({ gatherer }), 0);
  assert.equal(gathererChance(undefined), 0);
});
