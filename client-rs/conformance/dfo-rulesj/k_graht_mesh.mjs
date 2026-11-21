// The graht-oak's mesh against the Rust: src/world/jungle/grahtOakMesh.js grahtSkeleton (whole) and grahtOakMesh at
// every variant and LOD (crates/dfo-rulesj graht_oak graht_tree, graht_oak_mesh): the submeshes, every 23rd vertex and
// the sums of every float, and the icosphere and a mass's push.
import * as g from '../../../src/world/jungle/grahtOakMesh.js';
import { rulesjCases } from './cases.mjs';

const { add, write } = rulesjCases();
const sum = (a) => { let s = 0; for (const x of a) s += x; return s; };
const every = (a, n, k) => { const out = []; for (let i = 0; i < a.length / n; i += k) out.push(...a.slice(i * n, i * n + n)); return out; };
for (let v = 0; v < g.GRAHT_VARIANTS; v++) {
  const sk = g.grahtSkeleton(v), t = sk.trunk;
  add('tree', [v], { twist: t.twist, flutes: t.flutes, flutePhase: t.flutePhase,
    fins: sk.fins.map((f) => [f.root, f.rootTurn]),
    limbs: sk.limbs.map((l) => ({ path: l.path, r0: l.r0, forks: l.forks.map((f) => [f.path, f.r0, f.at]) })),
    blobs: sk.blobs.map((b) => [b.c, b.r, b.squash, b.limb, b.seed]),
    vines: sk.vines.map((x) => [x.top, x.length, x.turn]), height: sk.height, crownR: sk.crownR });
  for (let l = 0; l < g.GRAHT_LODS; l++) {
    const m = g.grahtOakMesh(v, l);
    add('mesh', [v, l], { subs: m.subs, sums: [sum(m.positions), sum(m.normals), sum(m.uvs)],
      p: every(Array.from(m.positions), 3, 23), n: every(Array.from(m.normals), 3, 23), uv: every(Array.from(m.uvs), 2, 23) });
  }
}
for (const n of [0, 1, 2]) { const s = g.icosphere(n); add('ico', [n], [s.v.length, s.f]); }
for (const [seed, i] of [[0, 0], [1, 5], [4294967295, 41], [123456789, 7]]) add('jitter', [seed, i], g.blobJitter(seed, i));
console.log(`dfo-rulesj k_graht_mesh: ${write('k_graht_mesh.json')} cases`);
