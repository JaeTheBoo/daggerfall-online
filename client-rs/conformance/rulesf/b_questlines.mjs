// The questlines' small leftovers against the Rust (crates/dfo-rulesf systems::questlines): qlLaw.js BINDING_KINDS,
// bindingSymbols and QUESTLINES_PREF; qlActions.js QL_PLACE_ROWS.
import { BINDING_KINDS, bindingSymbols, QUESTLINES_PREF } from '../../../src/systems/questlines/qlLaw.js';
import { QL_PLACE_ROWS } from '../../../src/systems/questlines/qlActions.js';
import { rulesfCases } from './cases.mjs';

const { add, write } = rulesfCases();
add('BINDING_KINDS', [], BINDING_KINDS);
add('QUESTLINES_PREF', [], QUESTLINES_PREF);
add('QL_PLACE_ROWS', [], QL_PLACE_ROWS);
const bs = [null, 0, 'x', [], {}, { task: '_S.02_' }, { item: 'gold', clock: '_C_', step: 3 },
  { all: [{ task: 'a' }, { any: [{ foeDead: '_foe_' }, { not: { clockDone: 'c2' } }] }], task: 'z' },
  { any: 'no', not: 0, item: 5 }, { not: { item: null, task: 7.5 } }, { clockDone: ['a', 'b'] }, { foeDead: '=x_' },
  { all: [null, 1, { item: '__' }] }];
for (const b of bs) add('bindingSymbols', [b], bindingSymbols(b));
console.log(`b_questlines: ${write('b_questlines.json')} cases`);
