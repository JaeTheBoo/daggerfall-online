// The small leftovers against the Rust (crates/dfo-rulesf systems): realmUnsavedNotice.js's words, difficulty.js's
// tier ids and stored values.
import * as ru from '../../../src/systems/online/realmUnsavedNotice.js';
import * as df from '../../../src/systems/survival/difficulty.js';
import { rulesfCases } from './cases.mjs';

const { add, write } = rulesfCases();
for (const m of [0, 1, 2, 5, 59, 999, 1000, 1500, 123456, 1234567]) {
  add('unsaved', [m], ru.realmUnsavedText(m));
  add('notSent', [m], ru.realmNotSavedText(m));
}
add('savedAgain', [], ru.realmSavedAgainText());
add('tierIds', [], df.SURVIVAL_TIER_IDS);
for (const t of [...df.SURVIVAL_TIER_IDS, 'nope']) add('stored', [t], df.SURVIVAL_STORED[t] ?? null);
for (const v of [false, true, 'boons', 'casual', 'hard', 'off', null, 0, '', 'Hard']) add('isStored', [v], df.isStoredTier(v));
console.log(`b_small: ${write('b_small.json')} cases`);
