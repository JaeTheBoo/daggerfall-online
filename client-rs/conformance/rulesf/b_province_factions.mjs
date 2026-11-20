// provinceFactions.js against the Rust (crates/dfo-rulesf systems::faction::province_factions).
import * as pf from '../../../src/systems/faction/provinceFactions.js';
import { rulesfCases } from './cases.mjs';

const { add, write } = rulesfCases();
add('courts', [], pf.PROVINCE_COURTS);
add('records', [], pf.provinceFactionRecords());
add('ids', [], pf.PROVINCE_FACTION_IDS);
for (const r of [0, 17, 61, 62, 66, 70, 71, 62.5, -1]) {
  for (const k of ['province', 'ruler', 'court', 'people', 'nope']) add('id', [k, r], pf.provinceFactionId(k, r));
  add('court', [r], pf.provinceCourtOf(r)?.region ?? null);
  add('rulerName', [r], pf.provinceRulerName(r));
}
for (const id of [...pf.PROVINCE_FACTION_IDS, 0, 6061, 6071, 6400, 150, 6062.5]) {
  add('is', [id], pf.isProvinceFactionId(id));
  add('shown', [id], pf.provinceFactionShownName(id));
}
{
  const dict = new Map([[6062, { id: 6062, name: 'kept' }], [6370, { id: 6370, name: 'x' }]]);
  const names = new Map([['People of Morrowind', 1]]);
  const n = pf.addProvinceFactions(dict, names);
  add('addFactions', [], [n, [...dict.keys()].sort((a, b) => a - b), Object.fromEntries([...names].sort())]);
  add('addFactionsNoNames', [], [pf.addProvinceFactions(new Map(), null), pf.addProvinceFactions(null)]);
}
console.log(`b_province_factions: ${write('b_province_factions.json')} cases`);
