// world/merchantYards/merchantYardSites.js: the yards' placing grid, sites, law, keeping and carving.
import * as Y from '../../../src/world/merchantYards/merchantYardSites.js';
import { stepsDone } from '../../../src/world/puddleMask.js';
import { wrulesCases, mulberry32 } from './cases.mjs';

const c = wrulesCases();
const bits = (a) => (a ? Array.from(a, (v) => (v ? '1' : '0')).join('') : null);
const sites = (list) => list.map((s) => ({ kind: s.kind, turn: s.turn, yaw: s.yaw, x: s.x, z: s.z, gx: s.gx, gy: s.gy, nx: s.nx, nz: s.nz }));

for (const kind of ['stable', 'transport', 'carpenter', 'nope']) for (let t = 0; t < 4; t++) c.add('yardSpans', [kind, t], Y.YARD_FOOT[kind] ? Y.yardSpans(kind, t) : null);
for (let t = 0; t < 4; t++) c.add('frontStrip', [10, 20, 9, 8, t], Y.frontStrip(10, 20, 9, 8, t));
c.add('fieldRect', [{ rangeX: 7, rangeZ: 4, noise: 1.5 }], Y.fieldRect({ rangeX: 7, rangeZ: 4, noise: 1.5 }, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 10, 2, -30, 1]));
c.add('fieldRect', [{ rangeX: -5, rangeZ: 9 }], Y.fieldRect({ rangeX: -5, rangeZ: 9 }, [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 10, 2, -30, 1]));

/** A made-up town: open ground, closed blocks of houses, roads in a cross and a ring, water in a corner. */
function town(seed, W, H) {
  const rng = mulberry32(seed);
  const w = new Float64Array(W * H).fill(1);
  const rx = Math.floor(W * (0.3 + rng() * 0.4)), ry = Math.floor(H * (0.3 + rng() * 0.4));
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const i = y * W + x;
    if (Math.abs(x - rx) <= 1 || Math.abs(y - ry) <= 1) w[i] = 15;
    if (x > W - 12 && y > H - 10) w[i] = 0;
  }
  for (let k = 0; k < 14; k++) {
    const x0 = Math.floor(rng() * W), y0 = Math.floor(rng() * H), x1 = x0 + 3 + Math.floor(rng() * 12), y1 = y0 + 3 + Math.floor(rng() * 10);
    for (let y = y0; y < Math.min(H, y1); y++) for (let x = x0; x < Math.min(W, x1); x++) if (w[y * W + x] !== 15) w[y * W + x] = rng() < 0.5 ? 0 : -1;
  }
  const box = () => { const x = rng() * W * 1.6, z = rng() * H * 1.6; return [x, z, x + rng() * 12, z + rng() * 10]; };
  const measures = {
    buildings: Array.from({ length: 3 }, box), props: Array.from({ length: 5 }, box),
    flats: Array.from({ length: 8 }, () => [rng() * W * 1.6, rng() * H * 1.6]), closedBlocks: rng() < 0.3 ? [[1, 0]] : [],
    keep: [[rng() * W * 1.6, rng() * H * 1.6, 4 + rng() * 6]],
  };
  if (seed % 4 === 0) measures.buildings.push([NaN, 1, 2, 3], [1, 2]);
  return { w, rx, ry, measures, rng };
}

const digest = (a) => { let h = 0; for (const v of a) h = (Math.imul(h, 31) + (v | 0)) >>> 0; return h; };
const wchar = (v) => (v === 15 ? 'r' : v === 0 ? '0' : v === -1 ? 'n' : '1');
for (let seed = 1; seed <= 12; seed++) {
  const W = 50 + (seed * 7) % 70, H = 40 + (seed * 11) % 60;
  const T = town(seed, W, H);
  const nav = { width: W, height: H, weightAt: (x, y) => T.w[y * W + x] };
  const g = Y.yardGround(nav, T.measures);
  const out = { ground: { blocked: bits(g.blocked), road: bits(g.road) } };
  const layers = {};
  if (seed % 3 !== 0) {
    const n = W * H, r = T.rng;
    layers.shut = Uint8Array.from(g.road);
    layers.street = Uint8Array.from(g.road);
    layers.town = new Uint8Array(n).map((_, i) => ((i % W) > 4 && (i % W) < W - 5 && Math.floor(i / W) > 3 ? 1 : 0));
    layers.edgeLand = new Uint8Array(n).map((_, i) => (layers.town[i] ? 0 : 1));
    layers.garden = new Uint8Array(n).map(() => (r() < 0.02 ? 1 : 0));
    layers.square = new Uint8Array(n).map((_, i) => (Math.abs((i % W) - T.rx - 8) < 5 && Math.abs(Math.floor(i / W) - T.ry - 8) < 5 ? 1 : 0));
    if (seed % 5 === 0) delete layers.town;
  }
  const make = () => ({ width: W, height: H, blocked: Uint8Array.from(g.blocked), road: Uint8Array.from(g.road), ...layers });
  out.site = [];
  for (const kind of ['stable', 'transport', 'carpenter'])
    for (const o of [{}, { edge: true, byExit: true }, { edge: true, garden: true, square: true }]) out.site.push(Y.yardSite(make(), kind, o));
  out.exit = digest(Y.exitField(make()));
  const g1 = make();
  const both = Y.yardSitesOn(g1);
  const crafts = Y.craftYardSitesOn(g1);
  out.on = { both: sites(both), crafts: sites(crafts), blocked: digest(g1.blocked) };
  const g2 = make();
  const wall = 3 + (seed % 9);
  for (let y = 0; y < H; y++) for (let x = 0; x < wall; x++) g2.blocked[y * W + x] = 1;
  const gained = seed % 2 ? new Uint8Array(W * H).map((_, i) => (i % W < 2 ? 1 : 0)) : null;
  const ports = seed % 3 === 1 ? [{ kind: 'port', gx: 5, gy: 5, nx: 6, nz: 4 }] : [];
  out.fits = [...both, ...crafts].map((s) => Y.siteFits(g2, s, gained));
  const kept = stepsDone(Y.keptSitesSteps(g2, [...both, ...crafts], ports, gained));
  out.kept = { sites: sites(kept), blocked: digest(g2.blocked) };
  const fixed = [{ kind: 'stable', turn: 1, gx: 3, gy: 4, nx: 8, nz: 9 }, { kind: 'transport', turn: 2, gx: W - 15, gy: 1, nx: 12, nz: 9 }];
  out.fixed = sites(Y.yardSitesOn({ ...make(), fixed }));
  const grid = new Uint8Array(W * H).map((_, i) => (i % 7 ? 1 : 0));
  const extra = { gx: W - 3, gy: H - 2, nx: 6, nz: 6 };
  const n = Y.carveYards({ grid, width: W, inBounds: (x, y) => x >= 0 && y >= 0 && x < W && y < H }, [...both, extra]);
  out.carve = { n, grid: digest(grid) };
  const L = Object.fromEntries(Object.entries(layers).map(([k, v]) => [k, bits(v)]));
  c.add('town', [{ W, H, weights: Array.from(T.w, wchar).join(''), measures: T.measures, layers: L, wall, gained: !!gained, ports, fixed, extra }], out);
}
// Fields with no noise, no ranges, an endless noise, or no spec at all (the flat field's own fallbacks).
const AT = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 10, 2, -30, 1];
for (const spec of [{}, { rangeX: 7.9, rangeZ: -7.9, noise: Infinity }, { rangeX: 3, rangeZ: 3, noise: NaN }, null]) c.add('fieldRect', [spec], Y.fieldRect(spec, AT));

// Layers shorter than the grid: a cell past a short layer's end reads as undefined, an open cell.
{
  const W = 46, H = 34, T = town(7, W, H);
  const g = Y.yardGround({ width: W, height: H, weightAt: (x, y) => T.w[y * W + x] }, T.measures);
  const cut = Math.floor((W * H) / 2);
  const half = (a) => Uint8Array.from(a).slice(0, cut);
  const L = { shut: half(g.road), street: half(g.road), town: new Uint8Array(cut).fill(1), edgeLand: new Uint8Array(cut), garden: new Uint8Array(cut), square: new Uint8Array(cut).fill(1) };
  const make = () => ({ width: W, height: H, blocked: half(g.blocked), road: half(g.road), ...L });
  const out = { site: [] };
  for (const kind of ['stable', 'transport', 'carpenter'])
    for (const o of [{}, { edge: true, byExit: true }, { edge: true, garden: true, square: true }]) out.site.push(Y.yardSite(make(), kind, o));
  out.exit = digest(Y.exitField(make()));
  const probe = [{ kind: 'stable', gx: 4, gy: 4, nx: 6, nz: 5 }, { kind: 'stable', gx: 20, gy: 26, nx: 8, nz: 5 }];
  out.fits = probe.map((s) => Y.siteFits(make(), s, new Uint8Array(10)));
  const g3 = make();
  Y.closeSite(g3, probe[1]);
  out.closed = bits(g3.blocked);
  const grid = new Uint8Array(cut).fill(1);
  out.carve = { n: Y.carveYards({ grid, width: W, inBounds: (x, y) => x >= 0 && y >= 0 && x < W && y < H }, probe), grid: bits(grid) };
  c.add('short', [{ W, H, cut, weights: Array.from(T.w, wchar).join(''), measures: T.measures, probe }], out);
}
console.log(`wrules/yards: ${c.write('yards.json')} cases`);
