// bountyQuarry.js landWildOf against the Rust, on the Bay's climates and past it on the zones' fauna bands. The
// tables, the aquatic rows and the levels the Rust's host hands in are written beside the answers.
import { landWildOf } from '../../../src/systems/bounty/bountyQuarry.js';
import { encounterTableChoices } from '../../../src/characters/encounterTableDoor.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { faunaLevelIn } from '../../../src/systems/tamrielFauna.js';
import * as TF from '../../../src/systems/tamrielFauna.js';
import { rulesdCases } from './cases.mjs';

const { add, write } = rulesdCases();
TF.installTamrielFauna();
const tables = {};
for (let i = 0; i < 45; i++) tables[i] = encounterTableChoices(i);
const aquatic = Object.keys(ENEMY_BASICS).filter((id) => ENEMY_BASICS[id]?.behaviour === 'Aquatic').map(Number);
const levels = {};
for (let id = 0; id < 400; id++) { const l = faunaLevelIn(id, false, false); if (l != null) levels[id] = l; }
// past the Bay: the bands the zones answer (faunaBandAt) on pixels of Tamriel's provinces
const bands = [null];
for (const [px, py] of [[1300, 300], [200, 1500], [2000, 1800], [2800, 900], [900, 2400], [100, 100]]) {
  try { const b = TF.faunaBandAt(px, py); if (b && !bands.some((x) => JSON.stringify(x) === JSON.stringify(b))) bands.push(b); } catch { /* the land is not loaded in node */ }
}
for (const b of [[20, 21, 22], [23, 24, 25], [32, 33, 34], [35, 36, 37]]) bands.push(b);
for (const b of bands) for (const i of b ?? []) tables[i] = encounterTableChoices(i);
add('host', [], { tables, aquatic, levels });
for (const climate of [223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 0, 999, -1]) for (const fauna of bands)
  add('landWildOf', [climate, fauna], landWildOf(climate, fauna, (id) => faunaLevelIn(id, false, false)));
console.log(`rulesd sys_bounty_quarry: ${write('sys_bounty_quarry.json')} cases (${bands.length} bands)`);
