// tamrielRoads.js (the lattice, a region's build: tamrielRegionSteps drained) and roadNetwork.js (the Bay's build)
// against the Rust (crates/dfo-rulesr tamriel_roads, road_network).
//
// The ground is cases.mjs groundOf (a seeded field), so only the seed goes in the fixture. The carved waters need the
// trace (none here: tamrielWaters answers null, the Rust is handed None); the Ghostfence's road blocks are a load
// hook's (`globalThis.__gf`), so the Rust is handed the same pixels. A region's answer is hashed: its roads' and tracks'
// keys and bytes, its land's runs, its places; its stats in full. Regions stand on the Bay's edge and past it.
const src = '../../../src/';
const { register } = await import('node:module');
const TAP = 'ghostfenceRoadBlocks()]';
const hook = `export async function load(url, ctx, next) {
  const r = await next(url, ctx);
  if (!url.endsWith('/world/tamrielRoads.js')) return r;
  const text = String(r.source);
  if (!text.includes(${JSON.stringify(TAP)})) throw new Error('tamrielRoads.js tap: no ghostfenceRoadBlocks()');
  return { ...r, source: text.replace(${JSON.stringify(TAP)}, '(globalThis.__gf ?? ghostfenceRoadBlocks())]') };
}`;
register('data:text/javascript,' + encodeURIComponent(hook));
const T = await import(`${src}world/tamrielRoads.js`);
const { buildRoadNetwork } = await import(`${src}world/road/roadNetwork.js`);
const { rulesrCases, mulberry32, fnvInts, groundOf } = await import('./cases.mjs');

const { add, write } = rulesrCases();

const FRAME = { x0: -862.4, y0: -975.2, w: 6000.5, h: 3750.25 };
const lattice = T.regionLattice(FRAME);
add('regionLattice', [FRAME], lattice);
for (const [i, j] of [[0, 0], [1, 2], [3, 1], [7, 4]]) add('regionOf', [i, j], T.regionOf(lattice, i, j));
for (const [x, y] of [[0, 0], [-862, -975], [500.5, 250], [1999, -1], [5137, 2774]]) add('regionAt', [x, y], T.regionAt(lattice, x, y));

const landJson = (l) => ({
  w: l.w, h: l.h, count: l.count,
  rows: fnvInts(l.rowStart), len: fnvInts(l.runLen), label: fnvInts(l.runLabel), ring: fnvInts(l.ring),
});

for (const seed of [3, 17]) {
  const g = groundOf(seed);
  for (let j = 0; j < lattice.rows; j++) for (let i = 0; i < lattice.cols; i++) {
    const r = T.regionOf(lattice, i, j);
    add('regionHas', [seed, i, j], { has: T.regionHasLand(r, g), wanted: T.regionWanted(r, g) });
  }
  add('regionsByNearness', [seed, 1500, 300], T.regionsByNearness(lattice, (r) => T.regionHasLand(r, g), { x: 1500, y: 300 }).map((r) => [r.i, r.j]));
}
add('regionLand', [5, 1, 1], landJson(T.regionLand(T.regionOf(lattice, 1, 1), groundOf(5))));

// ── a region's build ──
const TYPES = [0, 1, 2, 2, 2, 3, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13];
function regionCase(seed, i, j, opts) {
  const r = T.regionOf(lattice, i, j);
  const g = groundOf(seed);
  const rng = mulberry32(seed * 101 + i * 7 + j);
  const px = () => [r.gx + Math.floor(rng() * 1000), r.gy + Math.floor(rng() * 500)];
  const places = [];
  for (let k = 0; k < opts.places; k++) { const [x, y] = px(); places.push({ x, y, type: TYPES[Math.floor(rng() * TYPES.length)] }); }
  const nodes = [];
  for (let k = 0; k < opts.nodes; k++) { const [x, y] = px(); nodes.push({ x, y, type: [0, 1, 2, 6][Math.floor(rng() * 4)] }); }
  nodes.push({ ...nodes[0], type: 2 }); // a track node on a road node's pixel: the road node takes it
  const obstacles = [], held = [];
  for (let k = 0; k < 12; k++) { const [x, y] = px(); obstacles.push({ x, y }); }
  for (let k = 0; k < 8; k++) held.push({ x: places[k].x, y: places[k].y });
  const STEPS = [[0, -1], [1, 0], [0, 1], [-1, 0], [1, 1], [5, 5]];
  const gates = nodes.slice(0, 6).map((n, k) => ({ x: n.x, y: n.y, into: STEPS[k] }));
  const roadNodes = nodes.filter((n) => n.type <= 1);
  const trunks = roadNodes.length >= 4 ? [[[roadNodes[0].x, roadNodes[0].y], [roadNodes[3].x, roadNodes[3].y]], [[roadNodes[1].x, roadNodes[1].y], [roadNodes[2].x, roadNodes[2].y]], [[r.gx - 5, r.gy], [r.gx + 10, r.gy + 10]]] : [];
  const gf = [];
  for (let k = 0; k < 40; k++) gf.push({ x: r.core.x0 + 300 + k, y: r.core.y0 + 150 + (k >> 2) });
  globalThis.__gf = gf;
  const t0 = Date.now();
  const out = T.buildTamrielRegion({ region: r, places, nodes, obstacles, gates, held, heightAt: g, trunks });
  const ms = Date.now() - t0;
  const ent = (m) => { const l = []; for (const [k, v] of m) l.push(k, v); return { n: m.size, h: fnvInts(l) }; };
  add('region', [seed, i, j, { places, nodes, obstacles, gates, held, trunks, gf }], {
    roads: ent(out.roads), tracks: ent(out.tracks), land: landJson(out.land),
    places: { n: out.places.length, h: fnvInts(out.places.flatMap((p) => [p.x, p.y, p.type])) },
    stats: out.stats,
  });
  console.log(`region ${seed} ${i},${j}: ${out.roads.size} roads, ${out.tracks.size} tracks, ${ms} ms`);
}
regionCase(3, 0, 1, { places: 500, nodes: 30 }); // over the Bay's western edge
regionCase(3, 1, 1, { places: 700, nodes: 40 }); // the Bay's own middle, and past it
regionCase(17, 3, 2, { places: 900, nodes: 50 }); // far past the Bay
regionCase(29, 6, 4, { places: 400, nodes: 25 }); // the frame's south-east

// ── the Bay's own build: every node, Kruskal's tree, the climb dials ──
for (const seed of [41, 43]) {
  const g = groundOf(seed);
  const rng = mulberry32(seed);
  const locations = [];
  for (let k = 0; k < 260; k++) locations.push({ x: Math.floor(rng() * 1000), y: Math.floor(rng() * 500), type: TYPES[Math.floor(rng() * TYPES.length)], region: k % 9, name: `p${k}` });
  const sea = (x, y) => g(x, y) <= 5;
  const net = buildRoadNetwork({ locations, heightAt: g, isWater: sea, obstacles: [{ x: 10, y: 10 }] });
  add('bay', [seed, locations], {
    roads: fnvInts(net.roads), tracks: fnvInts(net.tracks),
    roadN: net.roads.reduce((a, b) => a + (b ? 1 : 0), 0), stats: net.stats,
  });
}
console.log(`a_roads: ${write('a_roads.json')} cases`);
