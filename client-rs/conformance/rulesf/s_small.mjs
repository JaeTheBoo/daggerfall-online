// The small top-level systems files against the Rust (crates/dfo-rulesf systems): racialLive.js liveVampirism.
import { liveVampirism } from '../../../src/systems/racialLive.js';
import { rulesfCases } from './cases.mjs';

const { add, write } = rulesfCases();
const v = { kind: 'racialOverride', racial: 'vampirism' };
for (const e of [null, {}, { activeEffects: null }, { activeEffects: [] }, { activeEffects: [null, v] }, { activeEffects: [{ ...v, ended: true }, v] },
  { activeEffects: [{ ...v, ended: 0 }] }, { activeEffects: [{ ...v, racial: 'werewolf' }] }, { activeEffects: [{ kind: 'disease', racial: 'vampirism' }] },
  { activeEffects: [{ ...v, ended: 'x', n: 1 }, { ...v, n: 2 }] }])
  add('liveVampirism', [e], liveVampirism(e));
console.log(`rulesf s_small: ${write('s_small.json')} cases`);
