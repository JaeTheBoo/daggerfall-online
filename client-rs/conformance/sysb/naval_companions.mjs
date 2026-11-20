// The crew companions' cases (crates/dfo-sysb/src/naval/crew_companions.rs): restores, a script of calls, the rows.
import * as C from '../../../src/systems/naval/crewCompanions.js';
import { registerCompanionCount } from '../../../src/systems/companionSlots.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
let withYou = 0;
registerCompanionCount('test', () => withYou);
const records = [
  null, 5, {}, { party: 'x' },
  { party: [{ boat: 1, name: 'Ada', role: 'Gunner', mobile: 3, gender: 'female', health: '40', maxHealth: 80, items: [{ a: 1 }] }, { boat: 1, name: 'Ada' }, { boat: 0, name: 'Bo' },
    { boat: 2, name: '' }, { boat: 2.5, name: 'Cy' }, { boat: 2, name: 'Cy', role: '', mobile: 1.5, health: -1, maxHealth: null }, { boat: 3, name: 'Di' }],
    resting: [{ boat: 1, name: 'Ada', until: 5 }, { boat: 4, name: 'Ed', until: 100 }, { boat: 4, name: 'Ed', until: 200 }, { boat: 4, name: 'Fa', until: NaN }, { boat: 4, name: 'Fa', until: '9' }, { boat: 5, name: 'Gi', until: 9 }] },
  { party: [{ boat: 7, name: 'x'.repeat(81) }, { boat: 7, name: 'x'.repeat(80), health: 0, maxHealth: Infinity }, null] },
];
for (const r of records) c.add('restore', [r], C.createCompanions(r).snapshot());
const hand = (name, role = 'Deckhand') => ({ name, role, mobile: 2, gender: 'male' });
const script = [
  ['take', 1, 'Ada', 0, 0], ['take', 1, 'Ada', 0, 0], ['why', 1, 'Bo', 0, true, 0], ['take', 1, 'Bo', 0, 3], ['take', 1, 'Bo', 0, 2], ['why', 1, 'Cy', 0, true, 0],
  ['why', 1, 'Cy', 0, false, 0], ['take', 1, 'Cy', 0, 0], ['hurt', 1, 'Ada', 30, 80], ['hurt', 1, 'Bo', 90, 80], ['hurt', 1, 'Ada', 0.5, 80], ['hurt', 1, 'Ada', 5, 0],
  ['knock', 1, 'Ada', 100], ['knock', 1, 'Ada', 100], ['why', 1, 'Ada', 200, true, 0], ['take', 1, 'Ada', 200, 0], ['why', 1, 'Ada', 580, true, 0],
  ['rows', 1, true, 300], ['rows', 1, false, 300], ['rows', 1, true, 579.5], ['wake', 579], ['wake', 580], ['take', 0, 'Zed', 0, 0], ['take', 2, '', 0, 0],
  ['sendBack', 1, 'Bo'], ['sendBack', 1, 'Bo'], ['take', 2, 'Ed', 600, 0], ['take', 2, 'Fa', 600, 0], ['knock', 2, 'Fa', 700], ['away', 2], ['away', 1], ['prune', 'Ed'], ['rows', 2, true, 800],
];
const comp = C.createCompanions();
const hands = [hand('Ada', 'Gunner'), hand('Bo'), hand('Cy', 'Cook'), hand('Ed'), hand('Fa', 'Bard')];
const out = [];
const snap = (x) => (x === undefined ? null : JSON.parse(JSON.stringify(x)));
for (const s of script) {
  const [op, boat] = s;
  if (op === 'take') { withYou = s[4]; out.push(comp.take(boat, hand(s[2]), s[3])); }
  else if (op === 'why') { withYou = s[5]; out.push(comp.why(boat, { name: s[2] }, s[3], s[4])); }
  else if (op === 'hurt') out.push((comp.hurt(boat, s[2], s[3], s[4]), comp.of(boat, s[2])));
  else if (op === 'knock') out.push(comp.knock(boat, s[2], s[3]));
  else if (op === 'sendBack') out.push(comp.sendBack(boat, s[2]));
  else if (op === 'wake') out.push(comp.wake(s[1]));
  else if (op === 'away') out.push([...comp.awayOf(boat)]);
  else if (op === 'prune') out.push(comp.prune((b, n) => n !== s[1]));
  else if (op === 'rows') { withYou = 0; out.push(C.companionRows({ boat, crewed: s[2], hands, now: s[3], companions: comp })); }
  out[out.length - 1] = snap(out[out.length - 1]);
  out.push(comp.snapshot());
}
c.add('script', [script], out);
for (const y of [0, 1, -2, 3.14]) for (const i of [0, 1]) for (const n of [1, 2]) c.add('companionSlot', [y, i, n], C.companionSlot(y, i, n));
for (const [s, e] of [[50, 99], [0, 99], [-1, 99], [NaN, 99]]) c.add('packCapacityKg', [s, e], C.packCapacityKg(s > 0 ? { stats: { strength: s }, live: e } : { stats: { strength: s } }));
console.log(`sysb naval_companions: ${c.write('naval_companions.json')} cases`);
