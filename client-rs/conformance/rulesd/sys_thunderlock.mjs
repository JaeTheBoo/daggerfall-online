// thunderlock.js against crates/dfo-rulesd systems::thunderlock: the pellets' count and spending, a find's stack.
import { pelletCount, spendPellet, pelletFindStack, PELLET_TEMPLATE } from '../../../src/systems/thunderlock.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
const P = PELLET_TEMPLATE;
const lists = [
  [],
  [{ templateIndex: P, stackCount: 3 }],
  [{ templateIndex: P }],
  [{ templateIndex: 1 }, { templateIndex: P, stackCount: 1 }, { templateIndex: P, stackCount: 5 }],
  [{ templateIndex: P, stackCount: 0 }, { templateIndex: P, stackCount: -2 }, { templateIndex: P, stackCount: 2 }],
  [{ templateIndex: P, stackCount: null }, { templateIndex: String(P), stackCount: 9 }],
  [{ templateIndex: P, stackCount: 0 }],
];
for (const l of lists) {
  c.add('pelletCount', [structuredClone(l)], pelletCount(structuredClone(l)));
  const w = structuredClone(l);
  const ok = spendPellet(w);
  c.add('spendPellet', [structuredClone(l)], [ok, w]);
}
for (let s = 1; s <= 30; s++) c.add('pelletFindStack', [s], pelletFindStack(mulberry32(s)));
for (const r of [0, 0.999999, 1, 1.5]) c.add('pelletFindStackAt', [r], pelletFindStack(() => r));
console.log(`sys_thunderlock: ${c.write('sys_thunderlock.json')} cases`);
