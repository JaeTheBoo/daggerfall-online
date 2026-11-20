// The law's lines (dfo_terrain::tamriel_lines) against src/world/tamriel/tamrielLines.js over the made trace of
// tamrielland.mjs at a made fit: every square and piece of the whole walk, the ends' places and the linked chains.
// Matched by crates/dfo-terrain/tests/tamriellines.rs.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';
import { f64s } from './_mesh.mjs';
import { madeTrace } from './tamrielland.mjs';

export const FIT = { ox: 46 * 4, oy: 52 * 4, ppu: 4 };

export default async function () {
  const T = await import('../../../src/world/tamriel/tamrielLines.js');
  const F = await import('../../../src/world/tamriel/tamrielFrame.js');
  F.setTamrielFit(FIT);
  const lines = T.lawLines(madeTrace());
  const { segs, squares } = lines.all();
  const chains = T.linkPieces(segs, lines.points);
  F.setTamrielFit(null);
  const kinds = { coast: 0, border: 1 };
  return {
    squares: squares.length,
    segs: segs.length,
    sq: f64s(squares.flatMap((s) => [s.bx, s.by, ...s.l, s.segs.length])),
    seg: f64s(segs.flatMap((s) => [s.a, s.b, kinds[s.kind], s.pair, ...s.side])),
    ends: f64s(segs.flatMap((s) => [s.a, s.b].flatMap((id) => [lines.points.get(id).x, lines.points.get(id).y]))),
    chains: chains.length,
    links: f64s(chains.flatMap((c) => [c.length, ...c.flatMap((p) => [p.x, p.y])])),
    label: fnv(Uint8Array.from([-3, 0, 400, 700].flatMap((y) => [-3, 0, 500, 900].map((x) => lines.label(x, y))))),
  };
}
