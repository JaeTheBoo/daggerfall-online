// A mesh's glass (dfo_render::window_apertures) against src/render/windowApertures.js windowAperturesOf, over made
// meshes: a house of tiled walls, a quad laid twice a millimetre apart (one window), skewed and degenerate triangles,
// a picture tiled past reason, slivers, and a wide field of quads over several cells. Matched by
// crates/dfo-render/tests/windowapertures.rs.
import { fnv } from './_util.mjs';

function made(seed) {
  let s = seed >>> 0;
  const rnd = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  const P = [], N = [], UV = [], I = [];
  const quad = (o, a, b, n, uv) => {
    const k = P.length / 3;
    for (const [i, j] of [[0, 0], [1, 0], [1, 1], [0, 1]]) {
      P.push(o[0] + a[0] * i + b[0] * j, o[1] + a[1] * i + b[1] * j, o[2] + a[2] * i + b[2] * j);
      N.push(...n);
      UV.push(uv[0] + uv[2] * i, uv[1] + uv[3] * j);
    }
    I.push(k, k + 1, k + 2, k, k + 2, k + 3);
  };
  // a house: four walls tiled 3 x 2, a roof tiled oddly
  quad([0, 0, 0], [6, 0, 0], [0, 4, 0], [0, 0, -1], [0, 0, 3, 2]);
  quad([6, 0, 0], [0, 0, 6], [0, 4, 0], [1, 0, 0], [0.25, 0, 3, 2]);
  quad([6, 0, 6], [-6, 0, 0], [0, 4, 0], [0, 0, 1], [0, 0.5, 2.5, 1.5]);
  quad([0, 0, 6], [0, 0, -6], [0, 4, 0], [-1, 0, 0], [0, 0, 3.01, 2]);
  quad([0, 4, 0], [6, 0, 0], [0, 0, 6], [0, 1, 0], [-1.3, 0.7, 4.4, 4.4]);
  // the first wall again a millimetre out: one window with it
  quad([0, 0, -0.001], [6, 0, 0], [0, 4, 0], [0, 0, -1], [0, 0, 3, 2]);
  // slivers and a picture tiled past reason
  quad([10, 0, 0], [2, 0, 0], [0, 2, 0], [0, 0, -1], [0.99, 0, 0.015, 1]);
  quad([14, 0, 0], [2, 0, 0], [0, 2, 0], [0, 0, -1], [0, 0, 100, 100]);
  // a field of quads across cells, skewed, some with no normal or no area
  for (let i = 0; i < 60; i++) {
    const o = [rnd() * 120 - 60, rnd() * 10, rnd() * 120 - 60];
    const a = [rnd() * 3 + 0.5, rnd() - 0.5, rnd() - 0.5], b = [rnd() - 0.5, rnd() * 3 + 0.5, rnd() - 0.5];
    const n = i % 17 === 5 ? [0, 0, 0] : [rnd() - 0.5, rnd() - 0.5, rnd() + 0.2];
    if (i % 13 === 7) b.splice(0, 3, a[0] * 2, a[1] * 2, a[2] * 2);
    quad(o, a, b, n, [rnd() * 4 - 2, rnd() * 4 - 2, rnd() * 3 + 0.2, rnd() * 3 + 0.2]);
  }
  return { P: Float32Array.from(P), N: Float32Array.from(N), UV: Float32Array.from(UV), I: Uint32Array.from(I) };
}

export default async function () {
  const { windowAperturesOf } = await import('../../../src/render/windowApertures.js');
  const out = [];
  for (const seed of [1, 7, 99]) {
    const m = made(seed);
    for (const [start, count] of [[0, m.I.length], [6, 30], [36, m.I.length - 36]]) {
      const r = windowAperturesOf(m.P, m.N, m.UV, m.I, start, count);
      out.push({ seed, start, count, recs: r.recs.length, cells: r.cells.length, recsHash: fnv(new Uint8Array(r.recs.buffer)), cellsHash: fnv(new Uint8Array(r.cells.buffer)) });
    }
    out.push({ seed, mesh: { P: [...m.P], N: [...m.N], UV: [...m.UV], I: [...m.I] } });
  }
  return out;
}
