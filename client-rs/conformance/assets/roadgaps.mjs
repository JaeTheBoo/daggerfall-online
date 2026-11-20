// The region network's gap links as the JS lays them (src/world/road/roadGaps.js): three synthetic grids of scattered
// road and track pieces, and the Bay's own network with its rivers as the blocks. The Rust test builds the same grids
// off the same generator and compares the links laid and the grids' hashes.
import { fnv } from './_util.mjs';
import { modRoads, lcg } from './roadclearance.mjs';

const { linkGaps } = await import('../../../src/world/road/roadGaps.js');

/** A grid of short pieces: each a few compass steps from a seed pixel, roads or tracks. */
export function synth(g, W, H) {
  const roads = new Uint8Array(W * H),
    tracks = new Uint8Array(W * H);
  const D = [[128, 0, -1], [64, 1, -1], [32, 1, 0], [16, 1, 1], [8, 0, 1], [4, -1, 1], [2, -1, 0], [1, -1, -1]];
  let s = 1000 + g;
  for (let p = 0; p < (W * H) / 12; p++) {
    s = lcg(s);
    let x = (s >>> 8) % W,
      y = (s >>> 20) % H;
    s = lcg(s);
    const arr = s & 1 ? roads : tracks;
    const len = 1 + ((s >>> 4) & 3);
    for (let k = 0; k < len; k++) {
      s = lcg(s);
      const k8 = (s >>> 12) & 7,
        [bit, dx, dy] = D[k8],
        back = D[(k8 + 4) % 8][0];
      const nx = x + dx,
        ny = y + dy;
      if (nx < 0 || ny < 0 || nx >= W || ny >= H) break;
      arr[y * W + x] |= bit;
      arr[ny * W + nx] |= back;
      x = nx;
      y = ny;
    }
  }
  return { roads, tracks };
}
export const blockedOf = (g) => (u, v) => ((u * 7 + v * 13 + g) % 23) === 0;
export const ownsOf = (W, H) => (u, v) => u >= 2 && v >= 2 && u < W - 2 && v < H - 2;

export default async function () {
  const out = [];
  for (const [g, W, H] of [[0, 40, 30], [1, 97, 61], [2, 128, 128]]) {
    const net = synth(g, W, H);
    const before = fnv(net.roads) + fnv(net.tracks);
    const links = linkGaps(net, W, H, { blocked: blockedOf(g), owns: ownsOf(W, H) });
    out.push({ g, W, H, before, links, roads: fnv(net.roads), tracks: fnv(net.tracks) });
  }
  const bay = modRoads();
  const roads = Uint8Array.from(bay.roads),
    tracks = Uint8Array.from(bay.tracks);
  const links = linkGaps({ roads, tracks }, 1000, 500, { blocked: (u, v) => bay.rivers[v * 1000 + u] !== 0, owns: (u) => u % 3 !== 0 });
  out.push({ g: 'bay', links, roads: fnv(roads), tracks: fnv(tracks) });
  return out;
}
