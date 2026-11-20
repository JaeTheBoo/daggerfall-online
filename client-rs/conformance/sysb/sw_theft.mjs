// Theft's cases (crates/dfo-sysb/src/sw/theft.rs): theft.js and stolenGoods.js. Pieces are objects named 0..n; the
// Rust side names them by index.
import * as th from '../../../src/systems/theft.js';
import * as sg from '../../../src/systems/stolenGoods.js';
import { totalWeight } from '../../../src/systems/inventory.js';
import { sysbCases } from './cases.mjs';

const c = sysbCases();
const P = Array.from({ length: 6 }, (_, i) => ({ i }));
const ids = (l) => l.map((o) => o.i);
const sets = [[], [0], [0, 1, 2], [2, 1, 0, 3], [4, 5]];
for (const b of sets) for (const a of sets) {
  const before = b.map((i) => P[i]), after = a.map((i) => P[i]);
  c.add('theftBasket', [b, a], [ids(th.theftBasket(before, after)), th.shopShelfTheft(new Set(before), after)]);
}
const baskets = [
  [], [{ templateIndex: 113, group: 'Weapons', weightInKg: 2.6 }], [{ weightInKg: 0.1 }, { weightInKg: 0.1 }, { weightInKg: 0.3 }],
  [{ weightInKg: 20.9, stackCount: 2 }], [{ weightInKg: 0.99 }],
];
const rollsAt = [0, 0.049, 0.05, 0.5, 0.94, 0.95, 0.999];
for (const b of baskets)
  for (const pp of [0, 35, 100, 150])
    for (const q of [0, 10, 20])
      for (const r of rollsAt) {
        const w = totalWeight(b);
        c.add('theft', [w, b.length, pp, q, r], [
          th.shopliftingLoad(b), th.privatePropertyTheft({ basket: b, pickpocketSkill: pp, shopQuality: q, rolls: () => r }),
          th.shopliftAttempt({ basket: b, pickpocketSkill: pp, shopQuality: q, rolls: () => r }),
        ]);
      }

const lists = [[], [{}], [{ a: 1 }, [], 5, null, { stolen: false }], [{ stolen: true, x: 1 }]];
for (const l of lists) {
  const m = structuredClone(l);
  sg.markStolen(m);
  const cl = structuredClone(l).map((it) => sg.clearStolen(it) ?? null);
  c.add('marks', [l], [m, cl, l.map((it) => sg.isStolen(it))]);
}
// the keeping: a script over pieces 0..5
{
  const steps = [['take', 0, 1], ['take', 3, 4], ['ret', 1], ['ret', 4], ['land', 1, 1, 2], ['land', 0, 5, 5], ['take', 2, 3], ['land', 9, 1, 1], ['ret', 0]];
  const keeping = new Set([P[0]]);
  const out = [];
  for (const [k, a, b, d] of steps) {
    if (k === 'take') out.push(sg.takenFromKeeping(keeping, P[a], P[b]));
    else if (k === 'ret') out.push(sg.returnedToKeeping(keeping, P[a], P[a]));
    else out.push(sg.landedInKeeping(keeping, P[a] ?? {}, P[b], P[d]));
    out.push([...keeping].map((o) => o.i).sort());
  }
  c.add('keeping', [steps], [out, sg.takenFromKeeping(null, P[0], P[1]), sg.returnedToKeeping(undefined, P[0], P[0]), sg.landedInKeeping(null, P[0], P[0], P[0])]);
}
const stacks = [[], [{}], [{ stackCount: 5 }, { stackCount: 0 }, { stackCount: 2.5 }, { stackCount: -1 }, null, { stackCount: '3' }], [{ stackCount: 1000000 }]];
for (const s of stacks) c.add('piecesOf', [s], sg.piecesOf(s));
for (const n of [0, 1, 2, 12, 1500, 1234567]) c.add('confiscatedText', [n], sg.confiscatedText(n));
c.add('lines', [], [sg.stolenLine(), sg.stolenTag()]);
console.log(`sysb sw_theft: ${c.write('sw_theft.json')} cases`);
