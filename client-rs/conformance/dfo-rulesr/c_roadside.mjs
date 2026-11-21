// jungleRoadside.js (the measures, turnXZ, lowestDrawn, highestDrawn, standPairs) against the Rust (crates/dfo-rulesr
// jungle_roadside). A pixel's samples are cases.mjs samplesOf; its network is the Bay's table with seeded bytes on the
// pixel and its neighbours (`net` in the args: the pixels and their road and track bytes); the tile and trail tests are
// fixed laws of their arguments, the same in the Rust. Pixels past the Bay stand none (the table's lanes alone).
const src = '../../../src/';
const R = await import(`${src}world/jungle/jungleRoadside.js`);
const { rulesrCases, mulberry32, samplesOf } = await import('./cases.mjs');

const { add, write } = rulesrCases();

add('table', [], { pairs: R.JUNGLE_PAIRS, measures: R.JUNGLE_PAIR_MEASURES, roadside: R.JUNGLE_ROADSIDE, edge: R.EDGE_MIN,
  step: R.PAIR_MEASURE_STEP, top: R.UNDER_TOP, cell: R.UNDER_CELL, records: R.JUNGLE_PAIRS.map((p) => [R.pairRecord(p, 0), R.pairRecord(p, 1)]) });
for (const [x, z, t] of [[1, 0, 0], [3.5, -2, 1.2], [-4.439, 16.334, -2.7], [10, 10, Math.PI]]) add('turnXZ', [x, z, t], R.turnXZ(x, z, t));

const rng = mulberry32(21);
for (let k = 0; k < 60; k++) {
  const seed = 1 + Math.floor(rng() * 500), lo = 0.01 + rng() * 0.05, amp = rng() * 0.25;
  const hm = samplesOf(seed, 10 + k, 20, lo, amp);
  const x = -20 + rng() * 860, z = -20 + rng() * 860, r = rng() * 14;
  const corners = [];
  const cx = rng() * 820, cz = rng() * 820, a = rng() * 6, b = rng() * 6, t = rng() * 3;
  for (const [i, j] of [[-1, -1], [1, -1], [1, 1], [-1, 1]]) corners.push([cx + Math.cos(t) * i * a - Math.sin(t) * j * b, cz + Math.sin(t) * i * a + Math.cos(t) * j * b]);
  add('drawn', [seed, 10 + k, lo, amp, x, z, r, corners], { lo: R.lowestDrawn(hm, x, z, r), hi: R.highestDrawn(hm, corners) });
}

const tileOk = (tx, ty) => (tx * 31 + ty * 17) % 23 !== 0;
const trailOk = (x, z, r) => Math.floor(x + z + r) % 13 !== 0;
const PIXELS = [[100, 100], [0, 0], [999, 499], [500, 250], [37, 410], [812, 3], [1200, -50], [-3, 200], [640, 300], [222, 111]];
for (let k = 0; k < 90; k++) {
  const [px, py] = k < PIXELS.length ? PIXELS[k] : [Math.floor(rng() * 1000), Math.floor(rng() * 500)];
  const seed = 100 + k, lo = 0.015 + rng() * 0.03, amp = rng() < 0.5 ? rng() * 0.02 : rng() * 0.2;
  const hm = samplesOf(seed, px, py, lo, amp);
  const cells = [];
  for (let dy = -1; dy <= 1; dy++)
    for (let dx = -1; dx <= 1; dx++) {
      const x = px + dx, y = py + dy;
      if (x < 0 || y < 0 || x >= 1000 || y >= 500) continue;
      const roads = dx || dy ? (rng() < 0.4 ? Math.floor(rng() * 256) : 0) : Math.floor(rng() * 256) | (k % 3 ? 0 : 0x88);
      const tracks = rng() < 0.3 ? Math.floor(rng() * 256) : 0;
      cells.push([x, y, roads, tracks]);
    }
  const net = { roads: new Uint8Array(500000), tracks: new Uint8Array(500000), rivers: new Uint8Array(500000), streams: new Uint8Array(500000) };
  for (const [x, y, r, t] of cells) { net.roads[x + y * 1000] = r; net.tracks[x + y * 1000] = t; }
  const out = R.standPairs({ px, py, net: k === 7 ? null : net, heightmapData: hm, tileOk, trailOk });
  add('standPairs', [px, py, seed, lo, amp, k === 7 ? null : cells], out);
}
console.log(`c_roadside: ${write('c_roadside.json')} cases`);
