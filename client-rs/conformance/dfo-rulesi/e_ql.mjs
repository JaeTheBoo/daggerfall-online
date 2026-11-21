// The questlines' place rows laid on Quests-Places (src/systems/questlines/qlActions.js QL_PLACE_ROWS through
// src/systems/quest/tables.js addIntoQuestTables) against the Rust (crates/dfo-rulesi ql_places). The table's text is
// the vendored DFU table, read here and handed to the Rust as an argument.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { loadQuestTables, placesTable, addIntoQuestTables, _resetExtraQuestRows } from '../../../src/systems/quest/tables.js';
import { QL_PLACE_ROWS } from '../../../src/systems/questlines/qlActions.js';
import { rulesiCases } from './cases.mjs';

const { add, write } = rulesiCases();
// the questlines' rows alone (other modules lay theirs on import): laid as qlActions.js lays them
_resetExtraQuestRows();
addIntoQuestTables({ places: QL_PLACE_ROWS.map((line) => ({ line, unlessKey: line.split(',')[0].trim() })) });
const real = readFileSync(fileURLToPath(new URL('../../../vendor/dfu-quests/Tables/Quests-Places.txt', import.meta.url)), 'utf8');
const small = 'schema: *name,p1,p2,p3\r\n-- a comment\r\nhome, 0, 1, 2\r\ntempleArkay, 9, 9, 9\r\n';
const bare = 'schema: *name,p1,p2,p3\r\nhome, 0, 1, 2';
for (const [name, text] of [['real', real], ['small', small], ['bare', bare]]) {
  loadQuestTables({ 'Quests-Places': text });
  const t = placesTable();
  add('places', [name === 'real' ? 'real' : text], {
    rows: t.rowCount,
    has: t.hasValue('templeArkay'),
    row: ['p1', 'p2', 'p3'].map((c) => t.getValue(c, 'templeArkay')),
    home: t.hasValue('home') ? ['p1', 'p2', 'p3'].map((c) => t.getValue(c, 'home')) : null,
  });
}
console.log(`e_ql: ${write('e_ql.json')} cases`);
