// The foe attack and cast rules (src/characters/enemy/enemyAttack.js, enemyCasting.js) over seeded inputs.
// crates/dfo-actors/tests/attack.rs replays them.
import { resetMeleeTimer, attackRollPasses } from '../../../src/characters/enemy/enemyAttack.js';
import { pickRangedSpell, pickTouchSpell, hasRangedSpell, hasMagickaToCast } from '../../../src/characters/enemy/enemyCasting.js';
import { part, rng } from './enc.mjs';

const P = part('attack');
const R = rng(66);
const pick = (xs) => xs[Math.floor(R() * xs.length)];
for (let i = 0; i < 800; i++) {
  const lvl = pick([1, 10, 11, 30, 60, 100, 2.5]), refl = pick([0, 1, 2, 3, 4]), roll = pick([0, 0.999999, R(), R()]);
  P.put('timer', [lvl, refl, roll], resetMeleeTimer(lvl, refl, roll));
  const speed = pick([0, 7, 8, 9, 40, 50, 99, 100, 150, 63.5, -5, NaN]), r = Math.floor(R() * 32768);
  P.put('roll', [speed, r], attackRollPasses(speed, () => r));
}
for (let i = 0; i < 800; i++) {
  const magicka = pick([undefined, 0, -1, 5, 100, NaN]);
  const spells = Array.from({ length: Math.floor(R() * 6) }, () => ({ rangeType: pick([0, 1, 2, 3, 4]), on: R() < 0.3 }));
  const roll = R();
  // the effects veto: the fixture marks which spells are already on the target
  const entity = { magicka, spells: spells.map((s) => ({ rangeType: s.rangeType, effects: s.on ? [] : [{ type: 9999 }] })) };
  const target = { activeEffects: [] };
  const idx = (sp) => (sp ? entity.spells.indexOf(sp) : null);
  P.put('spell', [magicka ?? null, spells.map((s) => s.rangeType), spells.map((s) => s.on), roll], {
    ranged: idx(pickRangedSpell(entity, target, () => roll)), touch: idx(pickTouchSpell(entity, target, () => roll)),
    hasRanged: hasRangedSpell(entity), hasMagicka: hasMagickaToCast(entity),
  });
}
console.log(`actors/attack: ${P.done()} cases`);
