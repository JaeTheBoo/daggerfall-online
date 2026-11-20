// The land as the road router prices it (src/world/road/roadLand.js): the grain over points on the Bay and far past it,
// and a synthetic region the map's width wide (heights, rivers wide and narrow, a still lake, sea, kept pixels) through
// landForRoutes, riverFords and landStep. The Rust test builds the same region off the same generator.
import { fnv } from './_util.mjs';
import { lcg } from './roadclearance.mjs';

const rl = await import('../../../src/world/road/roadLand.js');
const f64 = (v) => fnv(Float64Array.from(v));

/** The region: heights, water (1 wet, 2 sea), keep and still, and a river raster. */
export function region(W, H) {
  const heights = new Float64Array(W * H),
    water = new Uint8Array(W * H),
    keep = new Uint8Array(W * H),
    still = new Uint8Array(W * H),
    dir = new Uint8Array(W * H),
    width = new Float64Array(W * H);
  let s = 31;
  for (let y = 0; y < H; y++)
    for (let x = 0; x < W; x++) {
      const i = y * W + x;
      s = lcg(s);
      heights[i] = (x % 97) + (s >>> 26) + (y > 30 ? 30 : 0);
      if (x % 41 === 7 || (x % 89 === 3 && x % 2 === 1) || (x % 89 >= 3 && x % 89 < 6 && y % 3 === 0)) water[i] = 1;
      if (x > 900 && y < 8) water[i] = 2;
      if (x > 600 && x < 612 && y > 10 && y < 20) {
        water[i] = 1;
        still[i] = 1;
      }
      if ((s >>> 8) % 37 === 0) keep[i] = 1;
      if (y % 13 === 5) {
        dir[i] = 1 + ((s >>> 4) & 7);
        width[i] = (s >>> 12) % 300;
      }
    }
  return { heights, water, keep, still, dir, width };
}

export default async function () {
  const grain = [];
  for (let y = -3000; y < 3000; y += 37.5) for (let x = -3000; x < 3000; x += 41.25) grain.push(rl.landGrain(x, y));
  const W = 1000,
    H = 40;
  const g = region(W, H);
  const t = rl.landForRoutes(g.heights, g.water, g.keep, W, H, { smoothR: 2 }, rl.landGrain, g.still);
  const t3 = rl.landForRoutes(g.heights, g.water, null, W, H, { smoothR: 3, gradeCost: 0.1 }, null, null);
  const fords = rl.riverFords({ dir: g.dir, width: g.width });
  const plain = [];
  const rivered = [];
  let s = 5;
  for (let k = 0; k < 20000; k++) {
    s = lcg(s);
    const cx = 1 + ((s >>> 8) % (W - 2)),
      cy = 1 + ((s >>> 20) % (H - 2));
    const [, dx, dy] = [[128, 0, -1], [64, 1, -1], [32, 1, 0], [16, 1, 1], [8, 0, 1], [4, -1, 1], [2, -1, 0], [1, -1, -1]][s & 7];
    const len = dx && dy ? Math.SQRT2 : 1;
    plain.push(rl.landStep(t, cx, cy, cx + dx, cy + dy, len), rl.landStep(t3, cx, cy, cx + dx, cy + dy, len));
    t.river = fords;
    rivered.push(rl.landStep(t, cx, cy, cx + dx, cy + dy, len));
    t.river = null;
  }
  return {
    grain: f64(grain),
    height: fnv(t.height),
    shore: fnv(t.shore),
    ford: fnv(t.ford),
    fords: t.ford.reduce((a, b) => a + b, 0),
    shores: t.shore.reduce((a, b) => a + b, 0),
    grainGrid: fnv(t.grain),
    height3: fnv(t3.height),
    ford3: fnv(t3.ford),
    riverFords: fnv(fords),
    plain: f64(plain),
    rivered: f64(rivered),
  };
}
