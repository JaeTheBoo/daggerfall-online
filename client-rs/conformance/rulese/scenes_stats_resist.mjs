// ui/statsCard.js resistanceRows and systems/spellcast.js savingChance against the Rust, over made-up bodies: a race's
// and a class's flags, the biography's mods, worn resistances, the live willpower and elemental wards.
import { resistanceRows } from '../../../src/ui/statsCard.js';
import { savingChance, careerTolerance, spellHasFlags } from '../../../src/systems/spellcast.js';
import { liveStat } from '../../../src/systems/statMods.js';
import { ruleseCases, mulberry32 } from './cases.mjs';

const { add, write } = ruleseCases();
const rnd = mulberry32(61);
const pick = (xs) => xs[Math.floor(rnd() * xs.length)];
const flags = () => (rnd() < 0.5 ? 0 : Math.floor(rnd() * 128));
const tol = () => ({ resistanceFlags: flags(), immunityFlags: flags(), lowToleranceFlags: flags(), criticalWeaknessFlags: flags() });
for (let i = 0; i < 300; i++) for (const f of [1, 2, 4, 8, 16, 32, 64]) {
  const c = tol();
  add('careerTolerance', [c, f], careerTolerance(c, f));
  if (i < 20)
    for (let el = 0; el < 5; el++) {
      const sf = f | flags();
      add('spellHasFlags', [el, c.resistanceFlags, sf], spellHasFlags(el, c.resistanceFlags, sf));
    }
}
const body = () => {
  const e = { isPlayer: rnd() < 0.7, stats: { willpower: Math.floor(rnd() * 120) } };
  if (rnd() < 0.8) e.raceTemplate = tol();
  if (rnd() < 0.8) e.career = tol();
  for (const k of ['biographyResistMagicMod', 'biographyResistPoisonMod', 'biographyResistDiseaseMod']) if (rnd() < 0.3) e[k] = pick([-10, 5, 10, 25]);
  if (rnd() < 0.5) e._mods = { resist: Object.fromEntries(['fire', 'frost', 'shock', 'poison', 'magic'].filter(() => rnd() < 0.4).map((k) => [k, pick([5, 10, 30, 80])])) };
  e.activeEffects = Array.from({ length: Math.floor(rnd() * 4) }, () => ({ kind: pick(['elementalResistance', 'fortify']), element: Math.floor(rnd() * 5), chance: pick([10, 25, 60, 100, 2.5]), ...(rnd() < 0.2 ? { ended: true } : {}) }));
  return e;
};
const inputs = (e) => ({
  isPlayer: !!e.isPlayer, race: e.raceTemplate ?? null, career: e.career ?? {}, bio: [e.biographyResistMagicMod ?? 0, e.biographyResistPoisonMod ?? 0, e.biographyResistDiseaseMod ?? 0],
  resist: Object.entries(e._mods?.resist ?? {}), willpower: liveStat(e, 'willpower'), effects: e.activeEffects,
});
for (let i = 0; i < 400; i++) {
  const e = body();
  add('resistanceRows', [inputs(e)], resistanceRows(e));
  const el = Math.floor(rnd() * 5), f = 1 << Math.floor(rnd() * 7), mod = pick([0, 0, -20, 15]), pierce = pick([0, 0, 10, -5, NaN, Infinity]);
  const ef = f | (rnd() < 0.2 ? flags() : 0);
  add('savingChance', [el, ef, inputs(e), mod, pierce], savingChance(el, ef, e, mod, pierce));
}
// a chance that is not a number: the JS's `total += a.chance ?? 0` joins text ("10" + "10" makes "01010", a ward of 100)
for (const chances of [['10', '10'], [5, '7'], ['3', null, 4], [true, 2], ['x'], [[], 5], ['', '']]) {
  const e = { isPlayer: true, stats: { willpower: 50 }, activeEffects: chances.map((chance) => ({ kind: 'elementalResistance', element: 0, chance })) };
  add('resistanceRows', [inputs(e)], resistanceRows(e));
}
console.log(`rulese scenes_stats_resist: ${write('scenes_stats_resist.json')} cases`);
