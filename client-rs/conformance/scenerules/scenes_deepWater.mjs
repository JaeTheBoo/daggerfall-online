// The deep's scene rules (crates/dfo-scenerules/src/scenes/deep_water.rs).
import { nearestEdgeDistanceSq } from '../../../src/scenes/deepWater/deepWatersEncounters.js';
import { clampAboveSeafloor } from '../../../src/scenes/deepWater/deepWatersSwimMove.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const p of [[0, 0, 0], [5, 9, 5], [-3, 0, 12], [20, 0, -1], [10, 0, 10], [NaN, 0, 3]]) for (const [ox, oz, s] of [[0, 0, 10], [-5, 2, 4]])
  c.add('nearestEdgeDistanceSq', [p, ox, oz, s], nearestEdgeDistanceSq(p, ox, oz, s));
for (const y of [-10, -5.1, -4, 0, 3]) for (const h of [1.8, 0.6]) for (const floor of [null, -5]) for (const ground of [null, -4.5, 0.5, 3.1]) {
  const p = { pos: [1, y, 2], height: h };
  clampAboveSeafloor(p, { seafloorY: () => floor, vanillaGroundY: () => ground });
  c.add('clampAboveSeafloor', [y, h, floor, ground], p.pos[1]);
}
console.log(`scenerules scenes_deepWater: ${c.write('scenes_deepWater.json')} cases`);
