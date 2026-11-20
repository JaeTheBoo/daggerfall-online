// src/world/worldOfDaggerfall/wodSpawner.js and wodPrivateersHold.js against dfo_scene::wod::{spawner, privateers_hold}:
// markers ticked through distances on seeded rolls, and the camp's models, matrices, flats, lights and foe rolls.
import { write } from './_util.mjs';

const S = await import('../../../src/world/worldOfDaggerfall/wodSpawner.js');
const H = await import('../../../src/world/worldOfDaggerfall/wodPrivateersHold.js');
const rng = (seed) => {
  let s = seed >>> 0;
  return () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
};
const specs = [];
for (const spawnType of [0, 1, 2, 3, 4, 9]) for (const enemyID of [0, 1, 2, 3]) for (const questID of [0, 1]) specs.push({ spawnType, enemyID, questID });
const walks = [[400, 250, 120, 99, 50, 10], [200, 50], [350, 100, 100, 20], [1000, 101, 100.5, 0]];
const spawner = [];
for (const [si, spec] of specs.entries())
  for (const [wi, walk] of walks.entries())
    for (const seed of [1, 7, 99]) {
      const m = new S.WodSpawner(spec);
      const r = rng(seed * 1000 + si * 10 + wi);
      const steps = walk.map((d) => [m.tick(d, r), m.active, m.spawnFinished]);
      m.onLoad(250);
      spawner.push([spec, walk, seed * 1000 + si * 10 + wi, steps, m.active]);
    }
const hold = {
  models: H.HOLD_MODELS.map((m) => [m.modelId, m.pos, m.yawDeg, Array.from(H.holdModelMatrix(m))]),
  flats: H.HOLD_FLATS.map((f) => [f.archive, f.record, f.pos, f.fireLight]),
  lights: H.holdFireLights(),
  foes: [3, 11, 42, 500].map((seed) => [seed, H.rollHoldFoes(rng(seed))]),
};
write('wod', { spawner, hold });
