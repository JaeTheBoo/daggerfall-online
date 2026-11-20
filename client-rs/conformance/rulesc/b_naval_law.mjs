// The law at sea (systems/naval/navalLaw.js) against the Rust port.
import * as L from '../../../src/systems/naval/navalLaw.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
for (const n of [0, 24, 25, 49.9, 50, 99, 100, 120, -5, NaN, 'x', '60', null]) add('notorietyLevel', [n], L.notorietyLevel(n));
for (const c of ['Daggerfall', 'Wayrest', 'Sentinel', 'Nowhere', null]) add('crownRegion', [c], L.crownRegion(c));
for (const act of ['fire', 'sink', 'board', 'repel', 'flee'])
  for (const faction of ['merchant', 'navy', 'pirate', 'fisher', null])
    for (const flagship of [false, true])
      for (const crown of ['Wayrest', null])
        for (const firstStrike of [false, true])
          add('lawOf', [act, faction, flagship, crown, firstStrike], L.lawOf(act, { faction, flagship }, { crown, firstStrike }));
// A notoriety ledger replayed op by op: [op, crown, amount] and every read after it.
const CR = ['Daggerfall', 'Wayrest', 'Sentinel', 'Port', ''];
for (let s = 1; s <= 12; s++) {
  const r = mulberry32(s);
  const n = L.createNotoriety();
  const ops = [];
  for (let k = 0; k < 30; k++) {
    const w = r();
    let op;
    if (w < 0.55) op = ['add', CR[Math.floor(r() * CR.length)], Math.round(r() * 60 - 15)];
    else if (w < 0.8) op = ['decay', null, [0, 0.5, 1, 2, -1][Math.floor(r() * 5)]];
    else if (w < 0.9) op = ['restore', null, [{ Daggerfall: 40, Port: 9 }, { Wayrest: '130', Sentinel: -3 }, null, [], { Sentinel: 'x', Daggerfall: 0.5 }][Math.floor(r() * 5)]];
    else op = ['get', CR[Math.floor(r() * CR.length)], null];
    let got = null;
    if (op[0] === 'add') got = n.add(op[1], op[2]);
    else if (op[0] === 'decay') n.decay(op[2]);
    else if (op[0] === 'restore') n.restore(op[2]);
    else got = n.get(op[1]);
    ops.push([op, got, n.highest(), Object.entries(n.snapshot())]);
  }
  add('notoriety', [ops.map((o) => o[0])], ops.map((o) => o.slice(1)));
}
console.log('b_naval_law', write('b_naval_law.json'));
