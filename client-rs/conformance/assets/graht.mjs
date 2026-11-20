// The graht-oaks' law as the JS lays it (src/world/jungle/grahtOaks.js): every variant's measures, the land records,
// a pixel's sites over a few world origins on made-up ground (the Rust test's same stubs), its storeys' mask and its
// trees' bodies. Hashes of Float32Array buffers (the foot's reach of Float64Array).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';
import { stubDraw, stubGround } from './landlaw.mjs';

const g = await import('../../../src/world/jungle/grahtOaks.js');
const f64 = (v) => fnv(Float64Array.from(v));
// the measures and bodies at f32: Rust's libm sin/cos can differ from V8's by an ulp, and the draw reads them at f32
const f32 = (v) => fnv(Float32Array.from(v));

export default async function () {
  const measures = g.GRAHT_MEASURES.map((m) =>
    f32([m.height, m.crownR, m.crownFrom, m.trunk, m.ground, m.foot, ...m.finBodies.flat()]),
  );
  const cases = [
    [2048, 1024],
    [-4096, 7680],
    [131072, -256],
  ].map(([ox, oz]) => {
    const t = g.grahtSites({
      ox,
      oz,
      tiles: 128,
      tileM: 6.4,
      share: (x, z) => ((x * 3 + z) % 100) / 100,
      growsOn: (ti) => ti % 41 !== 0,
      steepAt: (ti) => ti % 29 === 0,
      ground: stubGround,
      trailOk: (x, z, r) => (x + z + r) % 50 > 5,
      draw: stubDraw,
    });
    const mask = g.grahtFootMask(t, 128, 6.4);
    const bodies = [];
    for (let i = 0; i < t.length; i += g.GRAHT_TREE_FLOATS)
      for (const b of g.grahtBodies(t, i)) bodies.push(...b.c, b.r, b.h);
    return { count: t.length / g.GRAHT_TREE_FLOATS, sites: fnv(t), mask: mask ? fnv(mask) : null, bodies: f32(bodies) };
  });
  return { measures, landRecords: g.GRAHT_LAND_RECORDS, footMax: f64([g.GRAHT_FOOT_MAX]), cases };
}
