// The far field (dfo_terrain::far_field) against src/render/farField.js: its vertices from made worker bytes and made
// answers (heights, tints, the sea, the snow, the woods), with and without the snow and the woods, and its painter's
// order round a footprint. Matched by crates/dfo-terrain/tests/farfield.rs.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

export const made = {
  heightOf: (b, px, py) => b * 8 + (((px * 7 + py * 3) % 11) + 11) % 11 * 1.5,
  tintAt: (px, py, b, v) => [(px * 3 + b) & 255, (py * 5) & 255, (v * 7 + b) & 255],
  oceanAt: (px, py) => ((px + py * 3) % 17 + 17) % 17 === 0,
  snowAt: (px) => 900 + ((px % 5) + 5) % 5 * 100,
  floraAt: (px, py, b, v) =>
    v % 3 === 0
      ? null
      : {
          spec: { forests: v % 2 === 0, desert: false, treeShare: 0.5 },
          art: v % 5 === 0 ? null : { w: 6, h: 12, rgb: [40.4, 80.6, 30.5] },
          ground: v % 4 === 0 ? null : { dirt: [100, 80, 60], grass: [60, 120, 40], stone: [128, 128, 128] },
        },
};
const bytes = (n, k) => Uint8Array.from({ length: n }, (_, i) => (i * k + (i >> 3)) % 251);
const u8 = (a) => fnv(new Uint8Array(a.buffer, a.byteOffset, a.byteLength));

export default async function () {
  const F = await import('../../../src/render/farField.js');
  const { farFieldSide } = await import('../../../src/world/terrain/midRingGrid.js');
  const out = { consts: [F.FAR_RIM_END, F.FAR_RIM_START, F.FAR_LENS_FAR], builds: [], orders: [] };
  for (const [radius, cx, cy, snow, flora] of [[6, 40, 30, false, false], [6, -3, 70, true, true], [60, 120, 60, true, true]]) {
    const n = farFieldSide(radius) ** 2;
    const high = bytes(n, 37), low = bytes(n, 13).map((b) => b % 10);
    const v = F.farFieldVertices({ high, low, baseCX: cx, baseCY: cy, radius, heightOf: made.heightOf, tintAt: made.tintAt,
      oceanAt: made.oceanAt, seaY: 42.5, snowAt: snow ? made.snowAt : null, floraAt: flora ? made.floraAt : null });
    out.builds.push({ radius, cx, cy, snow, flora, positions: u8(v.positions), normals: u8(v.normals), colors: u8(v.colors),
      sea: u8(v.sea), side: v.side, floraBytes: v.flora ? u8(v.flora) : null });
  }
  for (const [cx, cy, cur, covered] of [[100, 50, [101, 49], { x0: 780, x1: 830, y0: 380, y1: 420 }], [0, 0, [-2, 3], { x0: -40, x1: 40, y0: -40, y1: 40 }]]) {
    const idx = F.farFieldOrder({ baseCX: cx, baseCY: cy, curCX: cur[0], curCY: cur[1], covered });
    out.orders.push({ cx, cy, cur, covered, n: idx.length, hash: fnv(new Uint8Array(Uint32Array.from(idx).buffer)) });
  }
  out.offsets = fnv(new Uint8Array(F.cellOffsets(5).buffer));
  return out;
}
