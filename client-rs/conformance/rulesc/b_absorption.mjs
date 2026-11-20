// Spell absorption (systems/absorption.js) against the Rust port. The spell's cost and school are read off the JS and
// handed to the Rust, as the host does.
import * as A from '../../../src/systems/absorption.js';
import { rulescCases, recorder } from './cases.mjs';

const { add, write } = rulescCases();
for (const p of [0, 1, 7, 33.9, -4, NaN, '12', null]) add('absorbRefund', [p], A.absorbRefund(p));
for (const flags of [undefined, null, 0, 1, 2, 4, 3, '4'])
  for (const day of [false, true]) for (const inside of [false, true]) {
    const career = flags === undefined ? {} : { spellAbsorptionFlags: flags };
    add('careerAbsorbs', [career, day, inside], A.careerAbsorbs(career, { day, inside }));
  }
const FX = [
  [], [{ kind: 'spellAbsorption', chance: 30 }], [{ kind: 'spellAbsorption', chance: 80 }, { kind: 'x', chance: 99 }],
  [{ kind: 'spellAbsorption', chanceBase: 10, chanceMod: 5, chancePerLevel: 3 }], [{ kind: 'spellAbsorption', chance: 40, ended: true }],
  [{ kind: 'spellAbsorption', chanceBase: 2, chancePerLevel: 0 }, { kind: 'spellAbsorption', chance: 12 }], [{ kind: 'spellAbsorption' }],
];
const dmg = { type: 4, subType: 0, magnitudeBaseLow: 20, magnitudeBaseHigh: 20, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1, durationBase: 0, durationMod: 0, durationPerLevel: 1, chanceBase: 0, chanceMod: 0, chancePerLevel: 1 };
const heal = { ...dmg, type: 10, subType: 8 };
let seed = 1;
for (const fx of FX) for (const level of [1, 7, 20]) {
  const target = { career: { spellAbsorptionFlags: [0, 1, 2, 4][seed % 4] }, maxMagicka: [200, 30, 0][seed % 3], magicka: 10, level, skills: new Array(40).fill(50), stats: {}, activeEffects: fx };
  add('spellAbsorptionChance', [target], A.spellAbsorptionChance(target));
  for (const effect of [dmg, heal]) for (const [day, inside, absorbing, paid] of [[false, true, false, 0], [true, false, true, 0], [true, true, true, 3], [false, false, false, 500]]) {
    const r = recorder(seed++);
    const cost = A.effectCastingCost(effect, 0, target), destruction = A.isDestructionEffect(effect);
    add('tryAbsorption', [destruction, cost, target, { day, inside, absorbing, paid }, r.rolls], A.tryAbsorption(effect, 0, target, { day, inside, absorbing, paid, rolls: r.roll }));
  }
}
add('spellAbsorptionChance', [null], A.spellAbsorptionChance(null));
console.log('b_absorption', write('b_absorption.json'));
