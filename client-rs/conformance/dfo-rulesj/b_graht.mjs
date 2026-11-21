// The graht-oak's law against the Rust: src/world/jungle/grahtOakMesh.js's rule half. The skeleton's numbers, the
// trunk's radius and axis and the buttress's section (dfo-scene jungle::graht holds the skeleton, radius and section's
// height and edge; crates/dfo-rulesj graht_oak the rest), and the per-LOD detail and submesh order the host reads.
import * as g from '../../../src/world/jungle/grahtOakMesh.js';
import { rulesjCases } from './cases.mjs';

const { add, write } = rulesjCases();
add('tables', [], { variants: g.GRAHT_VARIANTS, lods: g.GRAHT_LODS, subs: g.GRAHT_SUBS, detail: g.GRAHT_DETAIL });
const ys = [-12, -3, -0.5, 0, 0.7, 4, 9, 18, 40, 73.9, 74, 80, 88, 100, 139, 150, 158, 200];
const us = [0, 0.1, 0.25, 0.5, 0.8, 0.83, 0.9, 1];
for (let v = 0; v < g.GRAHT_VARIANTS; v++) {
  const sk = g.grahtSkeleton(v), t = sk.trunk;
  add('seed', [v], g.grahtSeed(v));
  add('skeleton', [v], {
    trunk: { r0: t.r0, rCrown: t.rCrown, rTop: t.rTop, crownFrom: t.crownFrom, leaderTop: t.leaderTop, flare: t.flare,
      flareH: t.flareH, lean: t.lean, leanK: t.leanK, leanP: t.leanP },
    fins: sk.fins.map((f) => ({ angle: f.angle, reach: f.reach, rise: f.rise, snake: f.snake })),
    height: sk.height, crownR: sk.crownR,
  });
  for (const y of ys) add('trunk', [v, y], [g.grahtTrunkRadius(t, y), g.trunkAxis(t, y)]);
  sk.fins.forEach((f, i) => { for (const u of us) add('fin', [v, i, u], g.finSection(t, f, u)); });
}
console.log(`dfo-rulesj b_graht: ${write('b_graht.json')} cases`);
