// townPopulation.js's pool against the Rust (crates/dfo-rulesf systems::town::town_population): the real class over a
// stub navgrid and stub walkers, the identity roll a stub that draws from the pool's die as RandomiseNPC does.
import * as tp from '../../../src/systems/town/townPopulation.js';
import { NAV_CELL } from '../../../src/world/city/cityNavigation.js';
import { rulesfCases, recorder, mulberry32 } from './cases.mjs';

const { add, write } = rulesfCases();
add('consts', [], [tp.POP_TICKS_PER_SECOND, tp.POP_SPAWN_RADIUS, tp.POP_MAX_SEEKS, tp.POP_SPAWN_RANGE_OUTSIDE_RECT,
  tp.GUARD_CHANCE_DENOM, NAV_CELL]);

for (const [seed, blocks, w, h, night] of [[1, 16, 40, 30, false], [2, 64, 100, 100, true], [3, 3, 10, 10, false], [4, 200, 64, 64, false]]) {
  const die = recorder(seed);
  const plan = mulberry32(seed * 77);
  const nav = {
    width: w, height: h,
    worldToNav: (x, z) => [Math.floor(x / NAV_CELL), Math.floor(z / NAV_CELL)],
    getRandomSpawnPosition: (gx, gy, radius, tries, rand) => {
      const r = rand();
      return r < 0.2 ? null : [gx * NAV_CELL + r * radius - 40, gy * NAV_CELL - r * 30];
    },
  };
  const makePerson = () => ({ pos: [0, 0, 0], seekCount: 0, released: 0, kind: -1,
    place(x, z) { this.pos = [x, 0, z]; }, release() { this.released++; }, update() { return null; }, moveCount: 0 });
  let suppress = false;
  const pop = new tp.TownPopulation(nav, { totalBlocks: blocks, makePerson, rand: die.roll, suppressSpawns: () => suppress });
  pop._randomiseNPC = (p) => { p.kind = Math.floor(die.roll() * 32) * 10 + Math.floor(die.roll() * 2); };
  const steps = [];
  const log = [];
  for (let i = 0; i < 90; i++) {
    const r = plan();
    let s;
    if (r < 0.08 && pop.pool.length) s = ['seek', Math.floor(plan() * pop.pool.length), Math.floor(plan() * 7)];
    else if (r < 0.16 && pop.pool.length) s = ['move', Math.floor(plan() * pop.pool.length), [plan() * 300 - 50, plan() * 4, plan() * 300 - 50]];
    else if (r < 0.2 && pop.pool.length) s = ['retire', Math.floor(plan() * (pop.pool.length + 1))];
    else if (r < 0.23) s = ['suppress', plan() < 0.5];
    else s = ['step', [0.05, 0.1, 0.03, 0.2][Math.floor(plan() * 4)], [plan() * (w * 1.6 + 200) - 100, plan() * 3, plan() * (h * 1.6 + 200) - 100], plan() * 7 - 3.5, !(night && plan() < 0.4)];
    steps.push(s);
    let out = null;
    if (s[0] === 'seek') pop.pool[s[1]].person.seekCount = s[2];
    else if (s[0] === 'move') pop.pool[s[1]].person.pos = s[2];
    else if (s[0] === 'retire') out = pop.retire(pop.pool[s[1]]?.person ?? {});
    else if (s[0] === 'suppress') suppress = s[1];
    else pop.update(s[1], s[2], s[3], s[2], s[4]);
    log.push([out, pop.pool.map((it) => [it.active, it.scheduleEnable, it.scheduleRecycle, it.visible, it.person.pos, it.person.released, it.person.kind])]);
  }
  add('pool', [blocks, w, h, steps, die.rolls], [pop.maxPopulation, log]);
}
console.log(`b_town_population: ${write('b_town_population.json')} cases`);
