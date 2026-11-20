// Pins for crates/dfo-terrain/src/deepwaters/{rumare,tamriel_bake}.rs: src/world/rumareWaters.js and
// src/world/tamrielWatersBake.js over a MADE trace, fit and ground (no game data). Run from the repo root:
//   node client-rs/conformance/terrain/tamriel-waters.pins.mjs
// It prints the numbers and FNV-1a hashes the Rust tests pin.
const T = await import('../../../src/world/tamriel/tamrielLand.js');
const F = await import('../../../src/world/tamriel/tamrielFrame.js');
const R = await import('../../../src/world/rumareWaters.js');
const W = await import('../../../src/world/tamrielWatersBake.js');

const fnv = (u8) => { let h = 0x811c9dc5; for (const b of u8) h = Math.imul(h ^ b, 0x01000193) >>> 0; return h.toString(16).padStart(8, '0'); };

/** The made picture: land north of row 101 (a bay cut at x 150..160 down from row 90), Imperial (9) on it, sea south. */
export function madeTrace() {
  const w = 320, h = 200, land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const i = y * w + x, inlet = x >= 150 && x < 160 && y >= 90;
      land[i] = y < 101 && !inlet ? 1 : 0;
      province[i] = land[i] ? 9 : 0;
    }
  return { w, h, land, province };
}
/** The made ground: one small byte a pixel, low (sea) where the picture is sea, a ridge of noise on land. */
export const wet = (x, y) => y >= 760 || (x >= 1612 && x < 1767 && y >= 590);
export const smallAt = (x, y) => (wet(x, y) ? 0 : 40 + ((x * 7 + y * 13) % 11));
export const largeAt = (x, y, k) => (wet(x, y) ? 0 : (x * 3 + y * 5 + k * 7) % 31);
const woods = {
  getHeightMapValue: (x, y) => smallAt(x, y),
  getHeightMapValuesRange1Dim: (x, y, d) => { const o = new Uint8Array(d * d); for (let c = 0; c < d; c++) for (let r = 0; r < d; r++) o[r + c * d] = smallAt(x + r, y + c); return o; },
  getLargeHeightMapValuesRange: (x, y, d) => { const n = (d * 3) ** 2, o = new Uint8Array(n); for (let k = 0; k < n; k++) o[k] = largeAt(x, y, k); return o; },
};

T.setTamrielTrace(madeTrace());
F.setTamrielFit({ ox: 46 * 15.5, oy: 52 * 15.5, ppu: 15.5 });
const canal = T.waterfrontCanal();
console.log('canal', JSON.stringify(canal));
console.log('frame', JSON.stringify(W.tamrielWaterFrame()));
const c = R.rumareCity();
console.log('city', JSON.stringify(c));
const f64 = (v) => fnv(new Uint8Array(Float64Array.from(v).buffer));
const bools = (v) => fnv(Uint8Array.from(v, (b) => (b ? 1 : 0)));
const fracs = [];
for (let i = 0; i <= 8; i++) for (let j = 0; j <= 8; j++) fracs.push([j / 8 - 0.03125, i / 8 + 0.01]);

// rumareWaters over the span and round it, a quarter pixel apart.
const pts = [];
for (let y = 720; y <= 752; y += 0.25) for (let x = 1929; x <= 1961; x += 0.25) pts.push([x, y]);
console.log('seaAt', bools(pts.map(([x, y]) => R.rumareSeaAt(x, y))));
console.log('landHeight', f64(pts.map(([x, y]) => R.rumareLandHeight(x, y, 0.2, 0.2 + ((x * 3 + y) % 7) / 10))));
const pix = [];
for (let y = 710; y <= 762; y++) for (let x = 1919; x <= 1971; x++) pix.push([x, y]);
console.log('slice', bools(pix.map(([x, y]) => R.rumareSlice(x, y))));
console.log('seaPixel', bools(pix.map(([x, y]) => R.rumareSeaPixel(x, y))));
console.log('allLand', bools(pix.map(([x, y]) => R.rumareSliceAllLand(x, y))));
console.log('mouth', bools(pix.map(([x, y]) => R.rumareMouthPixel(x, y))));
console.log('basin', f64(pix.map(([x, y]) => R.rumareBasin(x, y))));
const rects = pix.flatMap(([x, y]) => { const r = R.rumareSliceRect(x, y, 11); return r ? [r.xMin, r.xMax, r.yMin, r.yMax] : [-99]; });
console.log('rect', fnv(new Uint8Array(Int32Array.from(rects).buffer)));
console.log('class', fnv(Uint8Array.from(pix.map(([x, y]) => W.rumareClass(x, y) ?? 9))));
console.log('openSea', bools(pix.map(([x, y]) => W.pictureOpenSeaAt(x, y))));
const fl = [];
for (let z = -11000; z <= 11000; z += 250) for (let x = -11000; x <= 11000; x += 250) fl.push(R.rumareFlatAt(x, z));
console.log('flat', bools(fl));
for (const [x, y] of [[1945, 736], [1945, 725], [1933, 736], [1945, 748], [1939, 730]]) {
  const g = R.rumareSeaGrid(x, y);
  console.log('grid', x, y, fnv(g));
}
console.log('openSeaPts', JSON.stringify([[500, 250], [1945, 800], [1700, 700], [1650, 620], [-900, 100], [3000, 2400]].map(([x, y]) => W.pictureOpenSeaAt(x, y))));

const bake = new W.TamrielWatersBake({ woods });
const PIX = [[1945, 800], [1700, 760], [1700, 759], [1611, 620], [1612, 600], [1800, 700], [1945, 736], [1945, 725], [1933, 736], [1945, 748], [1939, 742], [1950, 759], [500, 250], [-713, -806]];
for (const [px, py] of PIX) {
  const inF = bake.inFrame(px, py);
  const holds = bake.holdsSea(px, py);
  const sea = bake.seaBits(px, py);
  const out = { px, py, inF, holds, sea: sea ? fnv(sea) : null };
  if (inF) {
    const i = bake._index(px, py);
    Object.assign(out, {
      cls: bake._class(i, px, py),
      fine: fnv(bake.fineBits(px, py)),
      full: fnv(bake.fullBits(px, py)),
      dist: fnv(bake._plane('dist', px, py)),
      edge: fnv(bake._plane('edge', px, py)),
      distM: f64(fracs.map(([x, z]) => bake.sampleDistanceMeters(px, py, x, z))),
      edgeM: f64(fracs.map(([x, z]) => bake.sampleEdgeDistanceMeters(px, py, x, z))),
      isWater: bools(fracs.map(([x, z]) => bake.isWaterAt(px, py, x, z))),
      carved: bools(fracs.map(([x, z]) => bake.isCarvedWater(px, py, x, z))),
      has: [bake.mapPixelHasWaterCells(px, py), bake.mapPixelHasLandCells(px, py), bake.mapPixelHasFineWaterCells(px, py), bake.mapPixelOrCardinalNeighborHasWaterCells(px, py)],
    });
  }
  console.log('bake', JSON.stringify(out));
}
// The rows a prepared pixel hands another bake, and that bake's answers from them alone.
bake.prepare(1946, 757);
const rows = bake.exportPlanes(1946, 757);
console.log('rows', rows.length, fnv(Uint8Array.from(rows.flatMap((r) => [r.i & 255, r.cls ?? 9, ...(r.sea ?? []), ...(r.fine ?? []), ...(r.dist ?? []), ...(r.edge ?? [])]))));
const other = new W.TamrielWatersBake({ woods });
other.adoptPlanes(rows);
console.log('adopted', other.holdsSea(1946, 757), fnv(other.seaBits(1946, 757)), fnv(other._plane('dist', 1946, 757)));
