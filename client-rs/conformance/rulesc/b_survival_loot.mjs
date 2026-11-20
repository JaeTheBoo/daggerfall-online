// The food a corpse carries and survival's switch (systems/survival/loot.js, switch.js) against the Rust port.
import { corpseFood, humanoidFood, isAnimal, isHumanoid } from '../../../src/systems/survival/loot.js';
import '../../../src/systems/survival/items.js';
import { tierOfStored } from '../../../src/systems/survival/difficulty.js';
import { rulescCases, recorder } from './cases.mjs';

const { add, write } = rulescCases();
const shown = (it) => [it.templateIndex, it.stackCount, it.water ?? null, (it.foodStage ?? 0) > 0];
const BODIES = [null, {}, { basics: { affinity: 'Animal' }, mobileType: 0 }, { basics: { affinity: 'Animal' }, mobileType: 4 },
  { basics: { affinity: 'Animal' }, mobileType: 5 }, { basics: { affinity: 'Animal' }, mobileType: 6 }, { basics: { affinity: 'Animal' }, mobileType: 20 },
  { basics: { affinity: 'Animal' }, mobileType: 3 }, { basics: { affinity: 'Animal' }, mobileType: 1 }, { mobileType: 11 },
  { mobileType: 130 }, { basics: { team: 'Orcs' }, mobileType: 7 }, { basics: { affinity: 'Human' }, mobileType: 30 }, { mobileType: 8 },
  { basics: { affinity: 'Daedra' }, mobileType: 15 }];
let seed = 1;
for (const b of BODIES) {
  if (b) {
    add('isAnimal', [b], isAnimal(b));
    add('isHumanoid', [b], isHumanoid(b));
  }
  for (const luck of [undefined, 10, 50, 99]) for (let k = 0; k < 12; k++) {
    const r = recorder(seed++);
    add('corpseFood', [r.rolls, b, luck ?? null], corpseFood(b, { luck, rolls: r.roll }).map(shown));
  }
}
for (let k = 0; k < 40; k++) {
  const r = recorder(seed++);
  add('humanoidFood', [r.rolls], shown(humanoidFood(r.roll)));
}
for (const v of [false, true, 'boons', 'casual', 'hard', 'off', null, 0, 'x']) add('tierOfStored', [v], tierOfStored(v));
// env.js: the defaults filled in, and the rest gate's reading.
const E = await import('../../../src/systems/survival/env.js');
for (const env of [{}, { swimming: true }, { swimming: true, submerged: true }, { swimming: true, wading: false }, { hour: 3, byFire: true, extra: 1 }]) {
  const feed = E.survivalFeed({ raceId: 1 }, env);
  add('fullEnv', [env], feed ? feed.env : null);
}
for (const [s, env] of [[null, null], [{ felt: 30 }, { byFire: 1 }], [{ felt: -45 }, { insideBuilding: true }], [{ felt: 'x' }, {}], [{ felt: 5 }, null]])
  add('restGateEnv', [s?.felt ?? null, env], E.restGateEnv(s ? { survival: s } : null, env));
console.log('b_survival_loot', write('b_survival_loot.json'));
