// The land past the Bay (dfo_terrain::tamriel_land) against src/world/tamriel/tamrielLand.js over a MADE trace (no
// game picture): the sea distance, the smooth law's labels, sides, leads and depths at points between the centres, the
// coast distance, the lakes, provinces beyond the Bay and the fit of a made Bay. Matched by
// crates/dfo-terrain/tests/tamrielland.rs.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';
import { f64s } from './_mesh.mjs';

/** The made picture: an island continent, a lake, a nameless corner and nine provinces in blocks. */
export function madeTrace() {
  const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const dx = x - 160, dy = y - 100, i = y * w + x;
      const lake = (x - 100) ** 2 + (y - 90) ** 2 < 36;
      land[i] = !lake && dx * dx * 4 + dy * dy * 9 + ((x * 37 + y * 91) % 23) * 40 < 80000 ? 1 : 0;
      province[i] = x > 250 && y < 70 ? 0 : 1 + ((Math.floor(x / 37) + Math.floor(y / 29) * 3) % 9);
    }
  }
  return { w, h, land, province };
}
export const step = (a, b, s) => { const out = []; for (let v = a; v < b; v += s) out.push(v); return out; };

export default async function () {
  const T = await import('../../../src/world/tamriel/tamrielLand.js');
  const F = await import('../../../src/world/tamriel/tamrielFrame.js');
  const trace = madeTrace();
  const L = T.landLaw(trace);
  const xs = step(-1, 321, 0.37), ys = step(-1, 201, 0.37);
  const labels = new Uint8Array(xs.length * ys.length), sides = new Uint8Array(xs.length * ys.length);
  ys.forEach((y, j) => xs.forEach((x, i) => { labels[j * xs.length + i] = T.landLabelAt(L, x, y); sides[j * xs.length + i] = T.landSideAt(L, x, y) ? 1 : 0; }));
  const cx = step(0.3, 319, 1.7), cy = step(0.3, 199, 1.7);
  const leads = new Uint8Array(cx.length * cy.length);
  cy.forEach((y, j) => cx.forEach((x, i) => { leads[j * cx.length + i] = T.provinceLeadAt(L, x, y, 1, 2) ? 1 : 0; }));
  T.setTamrielTrace(trace);
  const depth = cy.flatMap((y) => cx.map((x) => T.coastDepthAt(x, y)));
  const dist = cy.flatMap((y) => cx.map((x) => T.coastDistanceAt(x, y)));
  F.setTamrielFit({ ox: 46 * 15.5, oy: 52 * 15.5, ppu: 15.5 });
  const beyond = [[-5, 10], [-300, 200], [1200, 300], [500, 700], [500, 250], [-100, -100]].map(([x, y]) => T.provinceKeyBeyondBay(x, y));
  T.setTamrielTrace(null);
  F.setTamrielFit(null);
  const bayLand = (x, y) => { const px = Math.floor((x + 46 * 15.5) / 15.5), py = Math.floor((y + 52 * 15.5) / 15.5); return trace.land[py * 320 + px] === 1; };
  const fit = T.fitBayToPicture({ bayLand, trace, around: { ox: 44, oy: 53 }, span: 3, ppus: [15, 15.5, 16] });
  return {
    dist: fnv(T.seaDistanceField(trace.land, 320, 200)),
    labels: fnv(labels), sides: fnv(sides), leads: fnv(leads),
    depth: f64s(depth), coast: f64s(dist), beyond, lakes: fnv(T.pictureLakes(trace)), fit,
  };
}
