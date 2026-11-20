// The Elite hall law (crates/dfo-loot left::eg_hall): halls laid by egHallOf over many seeds, halls and span decrees
// (hall-specs.json), and the readers of a hall run on them (hall-law.json) - the route, its proofs, the span solver
// and its bridges, the fair trail's support and the Molten Rim. No ARENA2 data; no rolls (the hall's dice are its seed's).
import { egHallOf, egMoltenRim, egLawSeam } from '../../../src/net/eliteGates/egLaw.js';
import { egRouteAlongAt, egRouteLen, egRouteOf, egRouteRoadAt, egRouteInHall, egRouteAt, egRouteNear, egRouteAhead } from '../../../src/net/eliteGates/egRoute.js';
import { egSpanPairs, egPairWindows, egSpanBuildOf, egSpanProof, egRouteCross, egFastCross, egCourseOf, egBridgeOf, egBridgeAhead, egJumpReach, egFastReach, egRoadCross } from '../../../src/net/eliteGates/egSpanLaw.js';
import { egRouteLegs, egLegRefusal } from '../../../src/net/eliteGates/egRouteProof.js';
import { egSupportAt, egTubeEdgeIn, egVoidStep } from '../../../src/net/eliteGates/egFair.js';
import { lootCases } from './cases.mjs';

let st = 0x9e3779b9;
const rnd = () => { st = (st + 0x6d2b79f5) >>> 0; let t = st; t = Math.imul(t ^ (t >>> 15), t | 1); t ^= t + Math.imul(t ^ (t >>> 7), t | 61); return ((t ^ (t >>> 14)) >>> 0) / 4294967296; };
const pick = (a) => a[Math.floor(rnd() * a.length)];
const r2 = (v) => Math.round(v * 100) / 100;

const specs = lootCases();
const law = lootCases();
const halls = [];
const SEEDS = [1, 2, 3, 7, 42, 777, 12345, 99991, 0xdeadbeef, 0x7fffffff, 31337, 2024];
for (const seed of SEEDS) {
  for (let k = 0; k < 15; k++) {
    const h = k < 5 ? k + 1 : 1 + Math.floor(rnd() * 100);
    const geo = rnd() < 0.4 ? 0 : Math.floor(rnd() * 9);
    halls.push([seed, h, geo, 10]);
  }
}
// the laws before, drawn as a breach of those laws draws them (the readers read them by z)
for (const lw of [8, 9]) for (let k = 0; k < 10; k++) halls.push([pick(SEEDS), 1 + Math.floor(rnd() * 60), Math.floor(rnd() * 9), lw]);

const pairOut = (p) => ({ a: p.a ? p.a.i : null, b: p.b ? p.b.i : null, edge: p.edge, by: p.by ?? null, ay: p.ay ?? null, to: p.to ?? null });
const proofOut = (p) => ({ ok: p.ok, why: p.why });

halls.forEach(([seed, h, geo, lw], n) => {
  egLawSeam(lw);
  const spec = egHallOf(seed, h, geo, lw);
  egLawSeam();
  specs.add(`spec ${seed}/${h}/${geo}/${lw}`, [seed, h, geo, lw], JSON.parse(JSON.stringify(spec)));
  const R = egRouteOf(spec);
  law.add('egRouteOf', [n], { paths: R.paths, ways: R.ways, len: R.len, line: R.line });
  law.add('egRouteLen', [n], [egRouteLen(spec, 0), egRouteLen(spec, 1)]);
  // points about the hall: its nodes, its steps, its discs, and anywhere
  const pts = [];
  for (const p of R.nodes.slice(0, 12)) pts.push([p[0] + rnd() * 4 - 2, rnd() < 0.2 ? NaN : p[1] + rnd() * 6 - 3, p[2] + rnd() * 4 - 2]);
  for (const s of spec.steps.slice(0, 12)) pts.push([s.x + rnd() - 0.5, s.y + rnd() * 1.5 - 0.5, s.z + rnd() - 0.5]);
  for (let q = 0; q < 8; q++) pts.push([rnd() * 120 - 60, rnd() * 30 - 10, rnd() * 170 - 10]);
  for (const [x, y, z] of pts) {
    const road = rnd() < 0.3 ? 1 : 0;
    law.add('egRouteAlongAt', [n, x, y, z, road], egRouteAlongAt(spec, x, y, z, road));
    law.add('egRouteRoadAt', [n, x, y, z], egRouteRoadAt(spec, x, y, z));
    const near = egRouteNear(spec, [x, y, z]);
    law.add('egRouteNear', [n, x, y, z], near);
    law.add('egRouteAhead', [n, x, y, z, 2.5, -1.5], egRouteAhead(spec, [x, y, z], 2.5, -1.5));
    law.add('egRouteInHall', [n, x + spec.x0, z, 5], egRouteInHall(spec, x + spec.x0, z, 5));
    law.add('egBridgeAhead', [n, x, z], egBridgeAhead(spec, x, z));
    for (const tS of [0, 1.234, 7.5]) {
      const plan = rnd() < 0.2, hw = rnd() < 0.5 ? 0 : 1000, tm = rnd() < 0.5 ? 0 : 2000;
      law.add('egSupportAt', [n, x, y, z, tS, plan, hw, tm], egSupportAt(spec, x, y, z, tS, plan, hw, null, tm));
    }
  }
  for (const s of [0, 10, 33.3, 80, 200]) law.add('egRouteAt', [n, s, s > 50 ? 1 : 0], egRouteAt(spec, s, s > 50 ? 1 : 0));
  // the solver
  const P = egSpanPairs(spec);
  law.add('egSpanPairs', [n], P.map(pairOut));
  const B = egSpanBuildOf(spec.v);
  P.forEach((p, g) => {
    if (g % 3 === 0) law.add('egPairWindows', [n, g], egPairWindows(p, B));
    law.add('egBridgeOf', [n, g], egBridgeOf(spec, g, P));
  });
  law.add('egSpanProof', [n, true], proofOut(egSpanProof(spec)));
  law.add('egSpanProof', [n, false], proofOut(egSpanProof(spec, false)));
  for (const road of [0, 1]) {
    law.add('egRouteCross', [n, road], egRouteCross(spec, road));
    law.add('egFastCross', [n, road], egFastCross(spec, road));
    law.add('egRoadCross', [n, road], egRoadCross(spec, road));
    const c = egCourseOf(spec, road);
    law.add('egCourseOf', [n, road], c ? { road: c.road, steps: c.steps.map((s) => s.i), checkpoints: c.checkpoints, end: c.end } : null);
    law.add('egRouteLegs', [n, road], egRouteLegs(spec, road).map((g) => ({ i: g.i, kind: g.kind, road: g.road, rise: g.rise, plan: g.plan, len: g.len, steps: g.steps.map((s) => s.i), z0: g.z0, z1: g.z1, why: egLegRefusal(g) })));
  }
  law.add('egMoltenRim', [n], egMoltenRim(spec));
  for (const tMs of [0, 5000, 30000, 90000]) law.add('egTubeEdgeIn', [n, 1000, 4000, tMs], egTubeEdgeIn(spec, 1000, 4000, tMs));
  // a fall over the voids
  if (spec.voids?.length) {
    for (const v of spec.voids.slice(0, 3)) {
      const [x, z] = v.poly[0], fromY = v.y1 + 3, mem = { v: null }, out = [];
      const bs = Array.from({ length: 8 }, (_, k) => [x + rnd() - 0.5, fromY - k * 1.2, z + rnd() - 0.5]);
      let a = null;
      for (let k = 0; k < 8; k++) {
        const b = bs[k];
        const hit = egVoidStep(mem, spec, fromY, a, b, k === 7);
        out.push([a, b, hit ? spec.voids.indexOf(hit) : -1]);
        a = b;
      }
      law.add('egVoidStep', [n, fromY, bs], out);
    }
  }
});
for (let h = -6; h <= 3; h += 0.37) law.add('egJumpReach', [h], [egJumpReach(h), egFastReach(h)]);
console.log(`loot hall: ${specs.write('hall-specs.json')} halls, ${law.write('hall-law.json')} law cases`);
