// src/scenes/raidSitesHost.js gridStreets, streetCellAt, streetEdgeCell and createRaidSites' `reachable` against the Rust
// (crates/dfo-rulesl raid_sites): fixtures/dfo-rulesl/f_raid.json. Made-up walk grids (open ground cut by walls and
// blocks, written a hex nibble a cell); `reachable` runs on the real host, its town found at any scene point inside
// the grid (the scene's x, z are the town's frame), `from` in the same town or none.
const src = '../../../src/';
const { gridStreets, streetCellAt, streetEdgeCell, createRaidSites } = await import(`${src}scenes/raidSitesHost.js`);
const { ruleslCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = ruleslCases();
const rng = mulberry32(66);
const NAV_CELL = 1.6;

function navOf(w, h) {
  const grid = new Uint8Array(w * h);
  const open = rng() < 0.1 ? 0 : 1;
  for (let i = 0; i < w * h; i++) grid[i] = open && rng() < 0.97 ? [2, 7, 12, 15][Math.floor(rng() * 4)] << 4 : 0;
  // walls across, each with a gap or none, and blocks
  for (let k = Math.floor(rng() * 4); k > 0; k--) {
    const along = rng() < 0.5, at = Math.floor(rng() * (along ? h : w)), gap = rng() < 0.6 ? Math.floor(rng() * (along ? w : h)) : -1;
    for (let j = 0; j < (along ? w : h); j++) if (Math.abs(j - gap) > 1) grid[along ? at * w + j : j * w + at] = 0;
  }
  for (let k = Math.floor(rng() * 8); k > 0; k--) {
    const x0 = Math.floor(rng() * w), y0 = Math.floor(rng() * h), bw = 2 + Math.floor(rng() * 12), bh = 2 + Math.floor(rng() * 12);
    for (let y = y0; y < Math.min(h, y0 + bh); y++) for (let x = x0; x < Math.min(w, x0 + bw); x++) grid[y * w + x] = 0;
  }
  return { width: w, height: h, grid, weightAt: (gx, gy) => (gx >= 0 && gy >= 0 && gx < w && gy < h ? grid[gy * w + gx] >> 4 : 0) };
}
const text = (nav) => Array.from(nav.grid, (b) => (b >> 4).toString(16)).join('');

for (let k = 0; k < 40; k++) {
  const w = [8, 20, 40, 64][k % 4], h = [8, 30, 40, 64][(k >> 2) % 4];
  const nav = navOf(w, h);
  const s = gridStreets(nav);
  const label = s?.label ?? new Int32Array(w * h);
  const cells = [];
  for (let n = 0; n < 12; n++) {
    const local = [(rng() * 1.2 - 0.1) * w * NAV_CELL, (rng() * 1.2 - 0.1) * h * NAV_CELL];
    const ring = [0, 1, 4][n % 3];
    cells.push([local, ring]);
  }
  const cellsOut = cells.map(([local, ring]) => streetCellAt(nav, label, local, ring));
  const edges = s ? [0, 1, 2, 3, -1, 5].map((side) => [side, streetEdgeCell(nav, s.label, s.id, side)]) : [];
  const town = { town: 1, nav, local: null, toScene: (u, v) => [u, v] };
  const sites = createRaidSites({
    townAt: (x, z) => (x >= 0 && z >= 0 && x < w * NAV_CELL && z < h * NAV_CELL ? { ...town, local: [x, z] } : null),
    feet: () => null,
    groundAt: () => 0,
    standGuard: async () => null,
    spawnFoe: async () => null,
  });
  const reach = [];
  for (let n = 0; n < 16; n++) {
    const spot = [(rng() * 1.2 - 0.1) * w * NAV_CELL, 0, (rng() * 1.2 - 0.1) * h * NAV_CELL];
    const from = rng() < 0.2 ? null : [(rng() * 1.2 - 0.1) * w * NAV_CELL, 0, (rng() * 1.2 - 0.1) * h * NAV_CELL];
    reach.push([spot, from]);
  }
  add('town', [w, h, text(nav), cells, reach], {
    streets: s ? { id: s.id, square: s.square } : null,
    cells: cellsOut,
    edges,
    reach: reach.map(([spot, from]) => sites.reachable(spot, from)),
  });
}
console.log(`f_raid: ${write('f_raid.json')} cases`);
