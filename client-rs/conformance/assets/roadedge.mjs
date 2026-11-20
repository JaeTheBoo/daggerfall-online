// A road's edge as the JS blends it (src/world/road/roadEdge.js): the wet table, the lattice hash and noise, and the
// blend over synthetic tilemaps of paving, its kerbs, dry ground, wet ground and clip marks. Floats are hashed or
// written as their bits, so the Rust test compares them exactly.
import { fnv } from './_util.mjs';

const re = await import('../../../src/world/road/roadEdge.js');
const bits = (v) => {
  const d = new DataView(new ArrayBuffer(8));
  d.setFloat64(0, v);
  return d.getBigUint64(0).toString(16).padStart(16, '0');
};
const f64 = (v) => fnv(Float64Array.from(v));

/** A tiny LCG the Rust test repeats: the next u32. */
const lcg = (s) => (Math.imul(s, 1664525) + 1013904223) >>> 0;

/** Four tilemaps: a straight road, a diagonal one, a checkered field, and a road along a shore with clip marks. */
function grids() {
  const wet = [];
  for (let r = 0; r < 56; r++) if ((re.ROAD_EDGE_WET[r >> 5] >>> (r & 31)) & 1) wet.push(r);
  const dry = [];
  for (let r = 0; r < 56; r++) if (!((re.ROAD_EDGE_WET[r >> 5] >>> (r & 31)) & 1) && r !== 46) dry.push(r);
  const out = [];
  for (let g = 0; g < 4; g++) {
    const b = new Array(128 * 128);
    let s = 7 + g;
    for (let y = 0; y < 128; y++)
      for (let x = 0; x < 128; x++) {
        s = lcg(s);
        const t = s >>> 30;
        let rec;
        if (g === 0) rec = x >= 60 && x < 62 ? 46 : y >= 30 && y < 33 ? 46 : dry[(x * 3 + y) % dry.length];
        else if (g === 1) rec = Math.abs(x - y) < 2 ? 46 : Math.abs(x - y) === 2 ? (x > y ? 47 : 55) : 2;
        else if (g === 2) rec = (s >>> 8) % 3 === 0 ? 46 : dry[(s >>> 12) % dry.length];
        else rec = x < 20 ? wet[(s >>> 8) % wet.length] : x < 24 ? 56 + ((s >>> 10) & 7) : y >= 50 && y < 52 ? 46 : 2;
        b[y * 128 + x] = (rec << 2) | t;
      }
    out.push(b);
  }
  return out;
}

export default async function () {
  const hashes = [];
  for (let s = 0; s < 4; s++)
    for (let y = -3; y < 520; y += 7) for (let x = -5; x < 520; x += 11) hashes.push(re.roadEdgeHash(x, y, 0x0d5 + s));
  const noise = [];
  const wander = [];
  let s = 99;
  for (let i = 0; i < 4000; i++) {
    s = lcg(s);
    const x = (s >>> 12) / 4096 - 0.5;
    s = lcg(s);
    const y = (s >>> 12) / 4096 - 0.5;
    for (const n of [32, 128, 512]) noise.push(re.roadEdgeNoise(x, y, n, 0x0d5));
    wander.push(re.roadEdgeWander(x, y));
  }
  const near = [];
  for (let i = 0; i <= 200; i++) near.push(re.nearWeight(i / 256));
  const gs = grids();
  const edges = gs.map((b, g) => {
    const at = (cx, cy) => b[Math.min(127, Math.max(0, cy)) * 128 + Math.min(127, Math.max(0, cx))];
    const flat = [];
    const first = [];
    let q = 1234 + g;
    for (let i = 0; i < 20000; i++) {
      q = lcg(q);
      const x = (q >>> 12) / 7680 - 0.25;
      q = lcg(q);
      const y = (q >>> 12) / 7680 - 0.25;
      const e = re.roadEdgeAt(at, x, y);
      flat.push(e.rho, e.draw.length);
      for (const [cx, cy, w] of e.draw) flat.push(cx, cy, w);
      const ml = re.mirroredLocal(e.draw[e.draw.length - 1][0], e.draw[e.draw.length - 1][1], x, y);
      flat.push(ml[0], ml[1]);
      if (i < 40 && e.draw.length > 1) first.push({ x: bits(x), y: bits(y), rho: bits(e.rho), draw: e.draw.map((d) => [d[0], d[1], bits(d[2])]) });
    }
    return { bytes: b, hash: f64(flat), first };
  });
  return {
    wet: [...re.ROAD_EDGE_WET],
    reach: bits(re.ROAD_EDGE_REACH),
    hashes: f64(hashes),
    noise: f64(noise),
    wander: f64(wander),
    near: f64(near),
    edges,
  };
}
