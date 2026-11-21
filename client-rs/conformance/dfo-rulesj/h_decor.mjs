// A room's strays back to their owner against the Rust (crates/dfo-rulesj decor_strays): src/systems/decor/decorPack.js
// returnUnstood over a stub room - its own ids, the things it hands back for them, the unserved goods - with the give
// and the line said recorded.
import { returnUnstood } from '../../../src/systems/decor/decorPack.js';
import { FURNITURE_TEMPLATES } from '../../../src/systems/decor/decorFurnish.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(151);
const ri = (n) => Math.floor(rng() * n);
const thing = (id) => (rng() < 0.3 ? { id, group: 'Furniture', templateIndex: FURNITURE_TEMPLATES[ri(FURNITURE_TEMPLATES.length)], name: `Bed ${id}` } : { id, group: 'Lights', templateIndex: 3, name: `Candle ${id}` });

for (let k = 0; k < 24; k++) {
  const ids = Array.from({ length: ri(6) }, (_, i) => `o${k}_${i}`);
  // what the room hands back for each own id (null: it no longer holds it)
  const held = Object.fromEntries(ids.map((id) => [id, rng() < 0.8 ? thing(id) : null]));
  const unserved = k % 3 === 0 ? null : Array.from({ length: ri(3) }, (_, i) => thing(`u${k}_${i}`));
  const pieces = ids.filter(() => rng() < 0.4).map((id) => ({ id })).concat(k % 4 === 1 ? [null, { id: 7 }, { id: 'zz' }] : []);
  const noOwn = k % 7 === 6;
  const taken = [];
  const room = { ...(noOwn ? {} : { ownIds: () => ids }), takeOwn: (id) => { taken.push(id); return held[id]; }, ...(unserved ? { takeUnserved: (p) => { taken.push(`unserved:${(p ?? []).length}`); return unserved; } } : {}) };
  const given = [], said = [];
  const back = returnUnstood(room, pieces, (it) => given.push(it.id), k % 5 === 2 ? undefined : (line) => said.push(line));
  add('returnUnstood', [noOwn ? null : ids, held, unserved, pieces, k % 5 !== 2], { back: back.map((b) => b.id), taken, given, said });
}
console.log(`dfo-rulesj h_decor: ${write('h_decor.json')} cases`);
