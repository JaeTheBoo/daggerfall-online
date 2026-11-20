// travel/townWalk.js against crates/dfo-rulesc/src/systems/travel/town_walk.rs: fixtures/rulesc/a_town_walk.json.
// The first case lists the grids (row-major weights); each later case names one by index, with or without its bytes.
import * as T from '../../../src/systems/travel/townWalk.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();

/** A walled town: streets (15), grass (12), stone (4), blocks of houses (0), a wall a cell thick with gates. */
function town(seed, W, H, walled) {
  const r = mulberry32(seed);
  const w = new Array(W * H).fill(0).map(() => [15, 15, 12, 4][Math.floor(r() * 4)]);
  for (let k = 0; k < (W * H) / 30; k++) {
    const x0 = Math.floor(r() * W), y0 = Math.floor(r() * H), bw = 1 + Math.floor(r() * 4), bh = 1 + Math.floor(r() * 4);
    for (let y = y0; y < Math.min(H, y0 + bh); y++) for (let x = x0; x < Math.min(W, x0 + bw); x++) w[y * W + x] = 0;
  }
  const gates = [];
  if (walled) {
    const m = 3;
    for (let x = m; x < W - m; x++) w[m * W + x] = w[(H - 1 - m) * W + x] = 0;
    for (let y = m; y < H - m; y++) w[y * W + m] = w[y * W + W - 1 - m] = 0;
    gates.push([Math.floor(W / 2), m], [m, Math.floor(H / 2)], [W - 1 - m, Math.floor(H / 3)]);
    for (const [gx, gy] of gates) {
      for (const [dx, dy] of [[1, 0], [-1, 0], [0, 1], [0, -1]]) {
        for (let k = 1; k <= 2; k++) {
          const x = gx + dx * k, y = gy + dy * k;
          if (x >= 0 && y >= 0 && x < W && y < H && !(x === m || y === m || x === W - 1 - m || y === H - 1 - m)) w[y * W + x] = 15;
        }
      }
    }
  }
  return { W, H, w, gates };
}
const navOf = (g, bytes) => {
  const nav = { width: g.W, height: g.H, weightAt: (x, y) => g.w[y * g.W + x] };
  if (bytes) {
    nav.grid = new Uint8Array(g.w.map((v, i) => (v << 4) | (i % 3)));
    nav.weightAt = (x, y) => nav.grid[y * g.W + x] >> 4;
  }
  return nav;
};
const arg = (g, bytes) => ({ g: grids.indexOf(g), bytes: !!bytes });

const grids = [
  town(1, 12, 10, false),
  town(2, 30, 30, true),
  town(3, 40, 24, true),
  town(4, 1, 7, false),
  town(5, 25, 1, false),
  town(6, 20, 20, true),
];
// The grids once, first: every later case names its grid by index.
add('grids', [], grids.map((g) => ({ width: g.W, height: g.H, weights: g.w })));
for (const [gi, g] of grids.entries()) {
  const r = mulberry32(100 + gi);
  const cell = () => [Math.floor(r() * (g.W + 6)) - 3, Math.floor(r() * (g.H + 6)) - 3];
  for (const bytes of [false, true]) {
    const nav = navOf(g, bytes);
    const a = arg(g, bytes);
    add('componentsOf', [a], [...T.componentsOf(nav)]);
    const e = T.edgePieces(nav);
    add('edgePieces', [a], { edge: [...e.edge].sort((p, q) => p - q), all: e.all });
    const passages = g.gates.map((gt) => T.gatePassage(nav, gt)).filter(Boolean);
    for (const gt of [...g.gates, cell(), cell()]) add('gatePassage', [a, gt, 24], T.gatePassage(nav, gt));
    add('gatePassage', [a, g.gates[0] ?? [0, 0], 1], T.gatePassage(nav, g.gates[0] ?? [0, 0], 1));
    const carved = T.carveNav(nav, passages);
    add('carveNav', [a, passages], carved === nav ? null : [...carved.grid]);
    add('carveNav', [a, []], T.carveNav(nav, []) === nav ? null : 'copied');
    for (let i = 0; i < 6; i++) {
      const c = cell();
      add('snapCell', [a, c, 8], T.snapCell(nav, c));
      add('snapCell', [a, c, 1], T.snapCell(nav, c, 1));
      add('exitCells', [a, c, 6], T.exitCells(nav, c));
      add('exitCells', [a, c, 2], T.exitCells(nav, c, 2));
      const d = cell();
      for (const m of [0, 0.3, 0.6]) add('clearLine', [a, c, d, m], T.clearLine(nav, c, d, m));
    }
    for (const nv of [nav, carved]) {
      const na = nv === nav ? a : { ...a, carved: passages };
      for (let i = 0; i < 8; i++) {
        const from = cell(), to = i % 3 === 0 ? [g.W + 10, Math.floor(g.H / 2)] : cell();
        add('townWayCells', [na, from, to], T.townWayCells(nv, from, to));
      }
    }
  }
}
// The string-pull on a hand path.
const g0 = grids[1];
const n0 = navOf(g0, false);
const way = T.townWayCells(n0, [10, 10], [20, 20], { hWeight: 1 });
add('townWayCellsOpts', [arg(g0), [10, 10], [20, 20], 1, 900], way);
add('townWayCellsOpts', [arg(g0), [10, 10], [20, 20], 1, 5], T.townWayCells(n0, [10, 10], [20, 20], { hWeight: 1, maxExpansions: 5 }));
add('simplifyWay', [arg(g0), [[5, 5], [5, 6], [6, 6], [6, 7], [7, 7]], 0.3], T.simplifyWay(n0, [[5, 5], [5, 6], [6, 6], [6, 7], [7, 7]]));
add('simplifyWay', [arg(g0), [[5, 5]], 0.3], T.simplifyWay(n0, [[5, 5]]));
add('consts', [], [T.TOWN_PACE_MAX, T.IMPERIAL_PACE_MAX, T.TOWN_SNAP_CELLS, T.TOWN_EXIT_TRIES, T.TOWN_WAY_H_WEIGHT, T.GATE_REACH_CELLS, T.TOWN_WAY_MARGIN, T.WAY_CELLS_A_STEP, T.PIECES_CELLS_A_STEP]);
console.log(`a_town_walk: ${write('a_town_walk.json')} cases`);
