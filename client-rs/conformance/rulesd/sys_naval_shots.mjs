// shotKinds.js against crates/dfo-rulesd systems::naval::shot_kinds: the fire chance, the rig's fire, the next load.
import { shotFireChance, shotRigFire, nextShot, SHOT_CODES } from '../../../src/systems/naval/shotKinds.js';
import { rulesdCases } from './cases.mjs';

const c = rulesdCases();
const shots = ['round', 'grape', 'chain', 'heated', 'nonsense', null];
for (const s of shots) {
  c.add('code', [s], SHOT_CODES[s] ?? null);
  c.add('rigFire', [s], shotRigFire(s));
  for (const dir of [1, -1, 0, -0.5, NaN]) if (s != null) c.add('next', [s, dir], nextShot(s, dir));
  for (const fc of [0, 0.1, 0.3, 0.8, NaN]) for (const k of [1, 0.5, 2, 3, NaN]) c.add('fire', [s, fc, k], shotFireChance(s, fc, k));
}
console.log(`sys_naval_shots: ${c.write('sys_naval_shots.json')} cases`);
