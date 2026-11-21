// A POI material's pictures baked, against the Rust (crates/dfo-rulesn poi_bakes): bakeAlbedo over opaque, cutout and
// blended materials (tints, short and out-of-range colours, cutoffs), with the clear texels bled from their nearest;
// bakeEmission with and without a picture.
const src = '../../../src/';
const P = await import(`${src}poi/poiRuntime.js`);
const { rulesnCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesnCases();
const rng = mulberry32(8804);
const pick = (xs) => xs[Math.floor(rng() * xs.length)];
const int = (a, b) => a + Math.floor(rng() * (b - a + 1));

const picture = () => {
  if (rng() < 0.1) return null;
  const w = int(1, 9), h = int(1, 9);
  const holes = rng() < 0.3;
  const data = Array.from({ length: w * h * 4 }, (_, i) => (i % 4 === 3 ? (holes && rng() < 0.5 ? 0 : pick([0, 10, 128, 200, 255])) : int(0, 255)));
  return { width: w, height: h, data };
};
const colour = () => pick([undefined, [1, 1, 1, 1], [0.5, 0.25, 1, 0.8], [2, -1, 0.3, 1.5], [0.7, 0.7], [0.1, 0.9, 0.33, 0.5, 9]]);
for (let i = 0; i < 250; i++) {
  const img = picture();
  const m = { color: colour(), alpha: pick([undefined, 'opaque', 'cutout', 'blend']), cutoff: pick([undefined, 0, 0.3, 0.5, 0.99, 1.5, -1]),
    emissive: rng() < 0.2, emissiveColor: pick([undefined, [0, 0, 0], [1, 0.5, 0], [2, -1, 0.25], [0.3]]) };
  const run = (f) => { try { const r = f(); return r && [r.width, r.height, [...r.colors]]; } catch { return 'throws'; } };
  const bad = img && rng() < 0.05 ? { ...img, data: img.data.slice(1) } : img;
  const size = { width: int(1, 4), height: int(1, 4) };
  add('poi', [bad, m, size], [
    run(() => P.bakeAlbedo(bad && { ...bad, data: Uint8Array.from(bad.data) }, m)),
    P.emits(m),
    run(() => P.bakeEmission(bad && { ...bad, data: Uint8Array.from(bad.data) }, m, size)),
  ]);
}
console.log(`dfo-rulesn d_poi: ${write('d_poi.json')} cases`);
