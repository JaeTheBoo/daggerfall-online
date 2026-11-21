// The yards' law of a laid-out town against the Rust (crates/dfo-rulesj town_yards_law): src/world/merchantYards/
// merchantYardSites.js townGroundOf (the enhanced-water carve, yardGround, yardLaw), yardSitesOf, keptTownSitesSteps,
// yardMeasuresOf and placedModelBox. Blocks are made of rectangles here (no ARENA2): each case's args rebuild them.
import * as Y from '../../../src/world/merchantYards/merchantYardSites.js';
import { stepsDone } from '../../../src/world/puddleMask.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(131);
const ri = (n) => Math.floor(rng() * n);
const C = 64;

const fnv = (a) => { let h = 0x811c9dc5; for (const v of a) { h ^= v & 0xff; h = Math.imul(h, 0x01000193) >>> 0; } return h; };
const ones = (a) => a.reduce((s, v) => s + (v ? 1 : 0), 0);
const layer = (a) => (a ? [fnv(a), ones(a), a.length] : null);
const site = (s) => ({ kind: s.kind, turn: s.turn, yaw: s.yaw, x: s.x, z: s.z, gx: s.gx, gy: s.gy, nx: s.nx, nz: s.nz });

const NAMES = ['BLOCK01.RMB', 'HOUSE2.RMB', 'TESAOPEN0.RMB', 'TESWALL1.RMB', 'TESAPLAZ.RMB', 'TESGARD.RMB', 'TESLAKE.RMB', 'MARKAA01.RMB'];
const TILES = [2, 2, 2, 2, 46, 1, 3, 0, 7, 55, 2, 47, 9, 33];
// a block's spec: its place, names, its automap's rectangles [x0, y0, x1, y1, byte] and its 16 x 16 tiles
function blockSpec(x, y, bare) {
  const rects = [];
  for (let k = ri(7); k > 0; k--) { const x0 = ri(56), y0 = ri(56); rects.push([x0, y0, x0 + 2 + ri(12), y0 + 2 + ri(12), [1, 5, 9, 18, 23, 24, 117][ri(7)]]); }
  const tiles = Array.from({ length: 16 }, () => Array.from({ length: 16 }, () => TILES[ri(TILES.length)] + (rng() < 0.2 ? 64 * (1 + ri(3)) : 0)));
  const name = NAMES[ri(NAMES.length)];
  return { x, y, name, blockName: rng() < 0.3 ? NAMES[ri(NAMES.length)] : null, rects, tiles, bare };
}
function blockOf(s) {
  if (s.bare) return { x: s.x, y: s.y, dfBlock: { name: s.name } };
  const auto = new Uint8Array(C * C);
  for (const [x0, y0, x1, y1, v] of s.rects) for (let yy = y0; yy < Math.min(C, y1); yy++) for (let xx = x0; xx < Math.min(C, x1); xx++) auto[yy * C + xx] = v;
  const groundTiles = s.tiles.map((col) => col.map((textureRecord) => ({ textureRecord })));
  return { x: s.x, y: s.y, ...(s.blockName ? { blockName: s.blockName } : {}), dfBlock: { name: s.name, rmbBlock: { fldHeader: { autoMapData: auto, groundData: { groundTiles } } } } };
}
function locSpec(bw, bh) {
  const blocks = [];
  for (let y = 0; y < bh; y++) for (let x = 0; x < bw; x++) blocks.push(blockSpec(x, y, rng() < 0.08));
  return { width: bw, height: bh, blocks };
}
const locOf = (s) => ({ width: s.width, height: s.height, blocks: s.blocks.map(blockOf) });
function measuresSpec(bw, bh) {
  const W = bw * C * 1.6, H = bh * C * 1.6, box = () => { const x = rng() * W, z = rng() * H; return [x, z, x + 2 + rng() * 10, z + 2 + rng() * 10]; };
  return { buildings: Array.from({ length: ri(4) }, box), props: Array.from({ length: ri(6) }, box),
    flats: Array.from({ length: ri(8) }, () => [rng() * W, rng() * H]), closedBlocks: rng() < 0.2 ? [[ri(bw), ri(bh)]] : [],
    keep: rng() < 0.3 ? [[rng() * W, rng() * H, 3 + rng() * 8]] : [] };
}
// the town's own shut: a rectangle of cells closed on the nav grid
const shutOf = (r) => (r ? (nav) => { for (let y = r[1]; y < r[3]; y++) for (let x = r[0]; x < r[2]; x++) if (nav.inBounds(x, y)) nav.grid[y * nav.width + x] = 0; } : null);
function planSpec(W, H) {
  const rects = [];
  for (let k = 3 + ri(6); k > 0; k--) { const x0 = ri(W), y0 = ri(H); rects.push([x0, y0, x0 + 1 + ri(40), y0 + 1 + ri(6), ri(8)]); }
  return { W, H, rects };
}
function planOf(p) {
  if (!p) return null;
  const kind = new Uint8Array(p.W * p.H);
  for (const [x0, y0, x1, y1, k] of p.rects) for (let y = y0; y < Math.min(p.H, y1); y++) for (let x = x0; x < Math.min(p.W, x1); x++) kind[y * p.W + x] = k;
  return { W: p.W, H: p.H, kind };
}

for (let i = 0; i < 14; i++) {
  const bw = 1 + ri(3), bh = 1 + ri(2), W = bw * C, H = bh * C;
  const ls = locSpec(bw, bh), ms = measuresSpec(bw, bh);
  const shut = rng() < 0.4 ? [ri(W), ri(H), ri(W), ri(H)] : null;
  const plan = i % 3 === 1 ? planSpec(i === 4 ? W + 1 : W, H) : null;
  const fixed = i === 5 || i === 11 ? [{ kind: 'stable', turn: 1, gx: 3, gy: 4, nx: 8, nz: 10 }, { kind: 'carpenter', turn: 0, gx: 30, gy: 20, nx: 6, nz: 5 }] : null;
  const g = Y.townGroundOf(locOf(ls), ms, shutOf(shut), plan || fixed ? { plan: planOf(plan), fixed } : null);
  if (!g) { add('townGround', [ls, ms, shut, plan, fixed], null); continue; }
  const layers = Object.fromEntries(['blocked', 'road', 'shut', 'street', 'edgeLand', 'square', 'garden', 'town'].map((k) => [k, layer(g[k])]));
  const sites = Y.yardSitesOn(g).map(site);
  const crafts = Y.craftYardSitesOn(g).map(site);
  add('townGround', [ls, ms, shut, plan, fixed], { layers, sites, crafts, after: layer(g.blocked) });
  // the same town's yards, kept on a ground grown a wall (its now's shut) - each first moved a little, some broken
  const moved = sites.map((s, k) => (k % 2 ? { ...s, gx: s.gx + 2 } : s));
  const r = [ri(W >> 1), ri(H >> 1), W, H];
  const kept = stepsDone(Y.keptTownSitesSteps(locOf(ls), ms, shutOf(r), null, moved, crafts));
  add('keptTown', [ls, ms, r, moved, crafts], kept.map(site));
}
{
  const ls = locSpec(2, 2);
  add('yardSitesOf', [ls], Y.yardSitesOf(locOf(ls)).map(site));
  add('yardSitesOf', [{ width: 0, height: 1, blocks: [] }], Y.yardSitesOf({ width: 0, height: 1, blocks: [] }).map(site));
}

// ── yardMeasuresOf and placedModelBox ──
const CUSTOM = { 7: [0, 0, 0, 2, 1, 3, -1, 2, 0.5], 9: [1, 1, 1, -2, 0, 4] };
const CLASSIC = { 11: { x: 400, y: 200, z: 300 }, 12: { x: 80, y: 900, z: 80 }, 99: { x: 1000, y: 500, z: 600 } };
const FIELD = { 20: { rangeX: 7, rangeZ: 10, noise: 1.5 }, 21: { rangeX: 4.9, rangeZ: -3 } };
const tables = { custom: CUSTOM, classic: CLASSIC, field: FIELD };
const cache = new Map();
const boxOf = (id, at) => Y.placedModelBox(id, at, { custom: (k) => CUSTOM[k] ?? null, classic: (k) => CLASSIC[k] ?? null, cache });
const mat = () => { const a = rng() * Math.PI * 2; return [Math.cos(a), 0, -Math.sin(a), 0, 0, 1, 0, 0, Math.sin(a), 0, Math.cos(a), 0, rng() * 100 - 50, rng() * 5, rng() * 100 - 50, 1]; };
for (const id of [7, 9, 11, 12, 99, 5]) for (let k = 0; k < 2; k++) { const at = mat(); add('placedModelBox', [id, at, tables], boxOf(id, at)); }
for (let i = 0; i < 6; i++) {
  const blocks = Array.from({ length: 1 + ri(3) }, (_, b) => ({
    x: b, y: i % 2, originX: b * 102.4, originZ: (i % 2) * 102.4,
    layout: { models: Array.from({ length: ri(6) }, () => ({ modelIdNum: [7, 9, 11, 12, 20, 21, 5][ri(7)], matrix: mat(), ...(rng() < 0.5 ? { recordIndex: ri(9) } : {}) })),
      windmills: Array.from({ length: ri(2) }, () => ({ matrix: mat() })) },
    flats: Array.from({ length: ri(4) }, () => ({ x: rng() * 100, z: rng() * 100 })), closed: rng() < 0.3,
  }));
  const yl = { blocks };
  if (i >= 4) yl.now = { blocks: blocks.map((b, k) => (k === 0 ? b : { ...b, layout: { models: [], windmills: [] } })) };
  const m = Y.yardMeasuresOf(yl, { boxOf, fieldOf: (k) => FIELD[k] ?? null, millBox: (at) => boxOf(99, at), flatsOf: (b) => b.flats, closedBlock: (b) => b.closed });
  add('yardMeasures', [yl.blocks, i >= 4, tables], m);
}
console.log(`dfo-rulesj g_yards: ${write('g_yards.json')} cases`);
