// The ground's soft edges (src/world/terrain/groundEdge.js): the kind table and its packed words, groundEdgeAt for
// every byte over a spread of pixel-local points, the wander, and coastCutAt over a fixed clipped-cell pattern, each as
// an FNV hash of its numbers.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const G = await import('../../../src/world/terrain/groundEdge.js');

/** The points: pixel-local tiles, inside and on the pixel's edges. */
export const points = () => {
  const p = [];
  for (let i = 0; i < 23; i++) for (let j = 0; j < 23; j++) p.push([i * 5.71 + 0.013, j * 5.83 + 0.007]);
  p.push([0, 0], [128, 128], [64.5, 0.5], [127.999, 3.25]);
  return p;
};
/** The clipped cells: a fixed pattern with runs and holes. */
export const clipped = (cx, cy) => (cx * 7 + cy * 13) % 11 < 6 || (cx > 90 && cy < 30);

export default function () {
  const pts = points();
  const edge = [];
  for (let b = 0; b < 256; b++)
    for (const [x, y] of pts.slice(0, 60)) {
      const e = G.groundEdgeAt(b, x, y);
      edge.push(e ? e.a : -1, e ? e.b : -1, e ? e.share : -1);
    }
  const wander = pts.map(([x, y]) => G.groundEdgeWander(x, y));
  const cut = [];
  for (const [x, y] of pts) {
    const c = G.coastCutAt(clipped, x, y);
    cut.push(c.cut ? 1 : 0, c.from ? c.from[0] : -9999, c.from ? c.from[1] : -9999);
  }
  return {
    reach: String(G.GROUND_EDGE_REACH),
    cutWander: String(G.COAST_CUT_WANDER),
    table: fnv(G.GROUND_KIND_TABLE),
    packed: fnv(G.packGroundKinds()),
    edge: fnv(Float64Array.from(edge)),
    wander: fnv(Float64Array.from(wander)),
    cut: fnv(Int32Array.from(cut)),
  };
}
