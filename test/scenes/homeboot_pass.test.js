// @ts-check
// Through a home the judged boot runs the loan amnesty and the Empire's fold. The page's boot runs neither, so it says
// no line the next checkpoint would take back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setLoansServed, loansServed } from '../../src/systems/banking.js';

const world = readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8');

test('through a home the page boot forgives no loan and folds no account; a join boot still does both (mutants: either call ungated)', () => {
  assert.match(world, /const loansForgiven = realmBoot && !loansServed\(\) \? forgiveLoans\(bootSnapRead\) : null;/);
  assert.match(world, /const empireFolded = realmBoot && !loansServed\(\) \? foldEmpireAccounts\(bootSnapRead\) : null;/);
  // the lines said once the world stands read only those two answers
  assert.match(world, /for \(const line of loanAmnestyLines\(loansForgiven\)\) townTalk\.say\(line\);/);
  assert.match(world, /for \(const line of empireAccountLines\(empireFolded\)\) townTalk\.say\(line\);/);
});

test('the gate the boot reads is the home: set while a home serves the loans, clear without one', () => {
  setLoansServed(true);
  assert.equal(loansServed(), true);
  setLoansServed(false);
  assert.equal(loansServed(), false);
});
