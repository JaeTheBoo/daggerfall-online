// The two Meaner Monsters edits (src/characters/meanerMonsters.js, src/combat/pcaaoMeanerMonsters.js) applied to a
// seeded base row for every id, on and off. crates/dfo-actors/tests/meaner.rs replays them.
import { applyMeanerMonsters, MEANER_MONSTERS_EDIT } from '../../../src/characters/meanerMonsters.js';
import { meanerMonstersRow, MEANER_MONSTERS } from '../../../src/combat/pcaaoMeanerMonsters.js';
import { part, rng } from './enc.mjs';

const P = part('meaner');
const R = rng(55);
const F = ['level', 'minHealth', 'maxHealth', 'armorValue', 'minDamage', 'maxDamage', 'minDamage2', 'maxDamage2', 'minDamage3', 'maxDamage3'];
for (let id = -1; id < 300; id++) {
  const base = Object.fromEntries(F.map((k) => [k, Math.floor(R() * 200) - 20]));
  for (const on of [false, true]) {
    const pick = (row) => Object.fromEntries(F.map((k) => [k, row[k]]));
    P.put('row', [id, base, on], { mod: pick(applyMeanerMonsters(id, base, on)), pcaao: pick(meanerMonstersRow(id, base, on)) });
  }
  P.put('has', [id], { mod: id in MEANER_MONSTERS_EDIT, pcaao: id in MEANER_MONSTERS });
}
console.log(`actors/meaner: ${P.done()} cases`);
