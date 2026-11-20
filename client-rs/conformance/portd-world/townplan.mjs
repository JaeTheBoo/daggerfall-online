// src/world/urban/townFabric.js fabricGrid and planSteps against dfo_scene::makers::town_plan, on made-up towns (the
// repo's own blocks, never the game's): houses as rectangles on the town map, grass, roads and water on the ground
// tiles, props and flats with foot plates; with ends, a middle, a seed, villages with no mains, ground and road tests.
import { fnv, write } from './_util.mjs';

const F = await import('../../../src/world/urban/townFabric.js');

function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const block = (seed, dense = false) => {
  const r = rng(seed),
    C = 64,
    automap = new Array(C * C).fill(0),
    ground = new Array(256).fill(0);
  for (let tx = 0; tx < 16; tx++)
    for (let ty = 0; ty < 16; ty++) {
      const v = r();
      ground[tx * 16 + ty] = tx === 7 || ty === 8 ? 46 : v < (dense ? 0.1 : 0.55) ? 2 : v < 0.6 ? 6 : v < 0.65 ? 47 : 1;
    }
  for (let k = 0; k < (dense ? 40 : 9); k++) {
    const x0 = Math.floor(r() * 56),
      y0 = Math.floor(r() * 56),
      w = 4 + Math.floor(r() * 9),
      h = 4 + Math.floor(r() * 9),
      b = 1 + Math.floor(r() * 23);
    for (let y = y0; y < Math.min(C, y0 + h); y++) for (let x = x0; x < Math.min(C, x0 + w); x++) automap[y * C + x] = b;
  }
  for (let k = 0; k < 6; k++) automap[Math.floor(r() * C * C)] = [25, 117, 224, 250, 251][k % 5];
  const records = [];
  for (let k = 0; k < 5; k++) {
    const x = r() * 100,
      z = r() * 100,
      rec = { x, z };
    if (k % 2 === 0) rec.id = [41214, 43011, 41712, 500][k % 4];
    if (k === 2) rec.plate = [x - 1, z - 0.5, x + 1.5, z + 2];
    records.push(rec);
  }
  return { automap, ground, records };
};
const cases = [
  { w: 2, h: 2, seed: 11, o: { ends: [[0, 64], [128, 64], [64, 0], [64, 128]], seed: 1234 } },
  { w: 3, h: 1, seed: 29, o: { ends: [[0, 32], [192, 32]], centre: [90, 30], seed: 77 }, holes: [1] },
  { w: 2, h: 1, seed: 5, o: { mains: false, seed: 9 }, ground: true },
  { w: 2, h: 2, seed: 41, o: { ends: [[0, 0], [128, 128]], seed: 3, outWalls: false }, road: true },
  { w: 2, h: 2, seed: 61, o: { ends: [[0, 64], [128, 64]], seed: 21 }, dense: true },
  { w: 2, h: 1, seed: 63, o: { seed: 8, mains: false }, dense: true },
];
const h32 = (a) => fnv(Uint8Array.from(a));
const e3 = (l) => l.map((e) => [e.inner, e.outer, e.dir]);
const out = cases.map((c) => {
  const blocks = Array.from({ length: c.w * c.h }, (_, i) => (c.holes?.includes(i) ? null : block(c.seed * 100 + i, !!c.dense)));
  const at = (bx, by) => {
    const b = blocks[by * c.w + bx];
    return b && { automap: b.automap, ground: (tx, ty) => b.ground[tx * 16 + ty], records: b.records };
  };
  const onGround = c.ground ? (x, z) => (x * 7 + z * 3) % 11 !== 0 && z > 3 : null;
  const onRoad = c.road ? (x, z) => Math.abs(x - z) < 2 : null;
  const g = F.fabricGrid(c.w, c.h, at, { onGround, onRoad });
  const p = F.fabricPlan(g, c.o);
  return {
    case: c,
    blocks,
    grid: ['town', 'built', 'house', 'prop', 'flagless', 'grass', 'road'].map((k) => h32(g[k])),
    kind: h32(p.kind),
    under: h32(p.under),
    shut: h32(p.shut),
    fences: e3(p.fences),
    gates: e3(p.gates),
    walls: e3(p.walls),
    props: p.props.map((q) => [q.cell, q.dir]),
    dead: p.dead,
    paths: p.paths,
    ends: p.ends,
    centre: p.centre,
    counts: p.counts,
  };
});
// townFabricStand.js: the capitals as the fabric reads them, a wall's gates, and a city's plan through fabricEnds
const S = await import('../../../src/world/urban/townFabricStand.js');
const { CAPITALS } = await import('../../../src/world/tamrielCapitals.js');
const { gateOpening } = await import('../../../src/world/townWalls.js');
const capitals = CAPITALS.map((c) => [c.anchor, c.plan?.length ?? 0, c.gates ?? []]);
const capitalEnds = CAPITALS.slice(1).map((_, k) => S.fabricEnds({ capital: { k: k + 1 } }, 512, 512));
const gates = [
  { at: [10, 20], out: [0, 1], stretch: 1 },
  { at: [-4.5, 7], out: [0.6, -0.8], stretch: 1.25 },
].map((p) => gateOpening(p));
const city = (() => {
  const c = cases[0],
    blocks = Array.from({ length: c.w * c.h }, (_, i) => block(c.seed * 100 + i));
  const at = (bx, by) => {
    const b = blocks[by * c.w + bx];
    return { automap: b.automap, ground: (tx, ty) => b.ground[tx * 16 + ty], records: b.records };
  };
  const g = F.fabricGrid(c.w, c.h, at);
  const { mains, ends, centre } = S.fabricEnds({ mapTableData: { locationType: 0 } }, g.W, g.H);
  const p = F.fabricPlan(g, { ends, centre, seed: 4242, mains });
  return { kind: h32(p.kind), shut: h32(p.shut), counts: p.counts, ends: p.ends };
})();
write('townplan', out);
write('townstand', { capitals, capitalEnds, gates, city });
console.log(out.map((o) => JSON.stringify(o.counts)).join('\n'));
