// The verge's room (dfo_terrain::road_verge) as roadVerge.js measures it, with lowPolyTrees.js lptVariety: made
// tilemaps, points and solids from an LCG, no road network (roadband.mjs pins the roads' own room). Floats hashed.
// Matched by crates/dfo-terrain/tests/roadverge.rs.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';
import * as V from '../../../src/world/road/roadVerge.js';
import { lptVariety } from '../../../src/world/lowPolyTrees.js';

const lcg = (s) => (Math.imul(s, 1664525) + 1013904223) >>> 0;
const f64 = (v) => fnv(Float64Array.from(v));

export default async function () {
  let s = 4242;
  const next = () => (s = lcg(s));
  const frac = () => (next() >>> 8) / 16777216;
  const tilemap = new Uint8Array(16384), paths = new Uint8Array(16384);
  for (let i = 0; i < 16384; i++) { const r = next(); tilemap[i] = (r >>> 24) % 4 === 0 ? [46, 47, 55, 46 | 0x40][(r >>> 8) & 3] : (r >>> 16) & 0xff; paths[i] = (r & 0xfff) < 40 ? 1 : 0; }
  const mask = V.pathTileMask(tilemap, paths);
  const bare = V.pathTileMask(tilemap);
  const variety = [], room = [], fit = [], trunk = [], reach = [];
  for (let i = 0; i < 400; i++) {
    const px = (next() >>> 8) % 3000 - 1500, py = (next() >>> 8) % 3000 - 1500, x = frac() * 819.2, z = frac() * 819.2;
    for (const loc of [false, true]) { const v = lptVariety(px, py, x, z, loc); variety.push(v.scale, v.yaw); }
    for (const r of [0, -1, 3, 12.5, 40]) room.push(V.tileRoom(mask, x, z, r));
    for (const [crown, widest] of [[0, 1.4], [2.5, 1.4], [6, 1.4], [0.8, 1]]) fit.push(V.lptFitCap(mask, null, px, py, x, z, crown, widest), V.lptFitCap(null, null, px, py, x, z, crown, widest));
    reach.push(V.natureReach(frac() * 3, 500 + (i % 14), i % 40, px, py, x, z));
  }
  const solids = [];
  for (let i = 0; i < 12; i++) solids.push({ c: [frac() * 60, frac() * 5, frac() * 60], r: frac() * 2 });
  for (let i = 0; i < 300; i++) {
    const x = frac() * 70, z = frac() * 70;
    for (const [t, w] of [[0, 1], [1.2, 1.4], [3.42, 1], [0.5, 1.4]]) trunk.push(V.lptTrunkCap(solids, x, z, t, w), V.lptTrunkCap([], x, z, t, w));
  }
  const crowns = [];
  for (const a of [500, 501, 502, 503, 504, 505, 506, 507, 508, 509, 510, 511, 302, 600]) for (let r = 0; r < 40; r++) crowns.push(V.lptCrownOf(a, r));
  return {
    mask: fnv(mask), bare: fnv(bare), variety: f64(variety), room: f64(room), fit: f64(fit), trunk: f64(trunk), reach: f64(reach), crowns: f64(crowns),
    solids: solids.map((o) => [...o.c, o.r]), tileM: V.TILE_M,
  };
}
