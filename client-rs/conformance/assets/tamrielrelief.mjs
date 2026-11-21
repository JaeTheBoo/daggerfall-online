// The continent's relief (dfo_terrain::tamriel_relief) against src/world/tamriel/tamrielRelief.js: the shipped cells
// (src/world/tamriel/tamrielReliefData.js) masked by the made trace of tamrielland.mjs, the relief between the cells,
// every province's peaks line at a made fit and the summits near made spines. Matched by
// crates/dfo-terrain/tests/tamrielrelief.rs.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';
import { f64s } from './_mesh.mjs';
import { madeTrace, step } from './tamrielland.mjs';

export const FIT = { ox: 46 * 15.5, oy: 52 * 15.5, ppu: 15.5 };
export const SPINES = [
  ['Imperial', 'a', [[160, 100]]],
  ['Skyrim', 'b', [[60, 40], [80, 45]]],
  ['Morrowind', 'c', [[300, 190]]],
  ['Elsweyr', 'd', [[200, 150], [230, 160]]],
];

export default async function () {
  const R = await import('../../../src/world/tamriel/tamrielRelief.js');
  const T = await import('../../../src/world/tamriel/tamrielLand.js');
  const F = await import('../../../src/world/tamriel/tamrielFrame.js');
  const trace = madeTrace();
  const relief = await R.loadRelief(trace);
  T.setTamrielTrace({ ...trace, relief });
  F.setTamrielFit(FIT);
  const canal = T.waterfrontCanal();
  const xs = step(-1, 321, 0.83), ys = step(-1, 201, 0.83);
  const at = ys.flatMap((y) => xs.map((x) => R.reliefAt(x, y)));
  const peaks = Object.fromEntries(Object.values(T.PROVINCE_OF_ID).map((k) => [k, R.peaksLine(k)]));
  const summits = SPINES.map(([p, n, pts]) => R.namedSummit(p, n, pts));
  T.setTamrielTrace(null);
  F.setTamrielFit(null);
  return { canal, cells: fnv(relief), at: f64s(at), peaks, summits };
}
