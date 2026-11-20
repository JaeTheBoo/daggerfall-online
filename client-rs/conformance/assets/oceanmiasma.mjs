// The abyss miasma (dfo_scene::ocean_miasma) against src/world/oceanHolesMiasma.js: two pits' plumes on a fixed
// Lehmer roll, prewarmed and stepped, every puff's numbers hashed; the size curve and the reach. Procedural: reads
// no ARENA2 bytes. Matched by crates/dfo-scene/tests/oceanmiasma.rs.
import { createMiasma, evaluateSizeCurve, miasmaReach } from '../../../src/world/oceanHolesMiasma.js';
import { f64s } from './_mesh.mjs';

const lehmer = (seed) => {
  let s = seed;
  return () => (s = (s * 16807) % 2147483647) / 2147483647;
};
const PITS = [
  [72, 300, 40, 1],
  [7.5, 120, 12, 99],
];

export default async function () {
  const pits = PITS.map(([count, height, radius, seed]) => {
    const roll = lehmer(seed);
    const m = createMiasma({ count, height, radius, roll });
    const frames = [];
    for (const dt of [1 / 60, 0, 0.5, 1 / 30, 3, 40, 1 / 60]) {
      m.step(dt);
      frames.push([m.particles.length, f64s(m.particles.flatMap((q) => [...q.p, ...q.v, q.size, q.rot, q.age, m.sizeOf(q)]))]);
    }
    return { rate: m.rate, max: m.max, frames, reach: miasmaReach({ height, radius }) };
  });
  const curve = f64s(Array.from({ length: 201 }, (_, i) => evaluateSizeCurve(i / 100 - 0.25)));
  return { pits, curve };
}
