// The ranges past the Bay (dfo_terrain::tamriel_ranges) against src/world/tamriel/tamrielRanges.js, over the made trace
// with the shipped relief (tamrielrelief.mjs's setup) at its made fit: the field, the swing, the ceiling, the waters'
// distance and the ranges' move at made samples. Matched by crates/dfo-terrain/tests/tamrielranges.rs.
import './_worldpins.mjs';
import { madeTrace } from './tamrielland.mjs';
import { FIT } from './tamrielrelief.mjs';

export default async function () {
  const G = await import('../../../src/world/tamriel/tamrielRanges.js');
  const R = await import('../../../src/world/tamriel/tamrielRelief.js');
  const T = await import('../../../src/world/tamriel/tamrielLand.js');
  const F = await import('../../../src/world/tamriel/tamrielFrame.js');
  const trace = madeTrace();
  const relief = await R.loadRelief(trace);
  T.setTamrielTrace({ ...trace, relief });
  F.setTamrielFit(FIT);
  const samples = [];
  for (let i = 0; i < 400; i++) {
    const px = 1900 + (i % 20) * 41.3 + (i % 7) * 0.37, py = 300 + Math.floor(i / 20) * 37.7;
    const h = 40 + (i * 37) % 1700;
    samples.push([(px + 1) * 128 + (i % 128), (500 + 1 - py) * 128 - (i % 97), h, px, py]);
  }
  const ridges = samples.map(([gx, gy]) => G.ridges(gx, gy));
  const swing = samples.map(([, , h]) => [G.rangeSwing(h), G.rangeCentre(h)]);
  const dist = samples.map(([, , , px, py]) => G.waterDistance(px, py));
  const at = samples.map(([gx, gy, h]) => G.tamrielRangeAt(gx, gy, h));
  const shaped = samples.map(([gx, gy, h, px, py]) => G.rangeShaper(Math.floor(px), Math.floor(py))(gx, gy, h));
  const bound = samples.map(([, , h, px, py]) => G.rangeBound(px, py, h));
  const out = { stands: R.reliefStands(), ceiling: G.rangeCeiling(), up: G.rangeUp(), samples, ridges, swing, dist, at, shaped, bound };
  T.setTamrielTrace(null);
  F.setTamrielFit(null);
  return out;
}
