// tamrielCapitals.js: where each capital stands on the trace and the fit (capitalPixel, capitalCentrePixel,
// capitalOnPixel, capitalSpanPixels, imperialOutskirts, spanSideBytes) and the Waterfront canal its province reads,
// against the Rust (crates/dfo-rulesy capital_pixels).
//
// The traces are DFO's own data, no ARENA2: each picture pixel's centre's province off the authored rings, then the same
// with every pixel from a column on erased to sea (the eastern capitals lost). Three fits: the authored one and two
// moved. Every capital stands past the Bay.
const src = '../../../src/';
const K = await import(`${src}world/tamrielCapitals.js`);
const { setTamrielTrace, PROVINCE_OF_ID, waterfrontCanal } = await import(`${src}world/tamriel/tamrielLand.js`);
const { setTamrielFit } = await import(`${src}world/tamriel/tamrielFrame.js`);
const { provinceAt } = await import(`${src}world/tamriel/tamrielGeography.js`);
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const cases = [];
const add = (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]);

function trace(eraseFrom, lake = false) {
  const w = 320,
    h = 200;
  const land = new Uint8Array(w * h),
    province = new Uint8Array(w * h);
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      const p = provinceAt(x + 0.5, y + 0.5);
      if (!p || (eraseFrom != null && x >= eraseFrom)) continue;
      if (lake && x >= 160 && x < 182 && y >= 101 && y < 106) continue;   // a sea south of the Imperial City: its canal
      land[y * w + x] = 1;
      province[y * w + x] = Number(Object.keys(PROVINCE_OF_ID).find((k) => PROVINCE_OF_ID[k] === p.key));
    }
  }
  return { w, h, land, province };
}

add('capitals', [], K.CAPITALS.map((c) => ({ key: c.key, name: c.name, province: c.province, shore: !!c.shore, at: c.at, dims: K.capitalDims(c), sea: c.sea ?? null })));
for (const side of ['N', 'S', 'W', 'E']) add('spanSideBytes', [3, -7, 2, 3, side], K.spanSideBytes(3, -7, 2, 3, side));

const FITS = [{ ox: 862, oy: 975, ppu: 18.75 }, { ox: 800, oy: 900, ppu: 18 }, { ox: 900, oy: 1000, ppu: 19.5 }];
for (const e of [null, 200, 'lake']) {
  setTamrielTrace(e === 'lake' ? trace(null, true) : trace(e));
  for (let f = 0; f < FITS.length; f++) {
    setTamrielFit(FITS[f]);
    add('canal', [e, f], waterfrontCanal());
    const centres = K.CAPITALS.map((_, k) => K.capitalCentrePixel(k));
    add('centres', [e, f], centres);
    for (let k = 0; k < K.CAPITALS.length; k++) {
      const span = K.capitalSpanPixels(k);
      add('span', [e, f, k], span.length ? [span.length, span[0], span[span.length - 1]] : []);
      const c = centres[k];
      if (!c) continue;
      const D = K.capitalDims(K.CAPITALS[k]);
      const on = [];
      for (const [dx, dy] of [[0, 0], [-D.mx, -D.my], [D.w - D.mx - 1, D.h - D.my - 1], [D.w - D.mx, 0], [-D.mx - 1, 0], [0, D.h - D.my], [1, 1], [3, -2]]) {
        const a = K.capitalOnPixel(c.px + dx, c.py + dy);
        on.push([c.px + dx, c.py + dy, a && [a.k, a.s, a.slice, a.centre]]);
      }
      add('onPixel', [e, f, k], on);
    }
    const ic = centres[0];
    if (ic) {
      const out = [];
      for (let d = -60; d <= 60; d += 3) for (const [x, y] of [[ic.px + d, ic.py], [ic.px, ic.py + d], [ic.px + d, ic.py - d]]) out.push([x, y, K.imperialOutskirts(x, y)]);
      add('outskirts', [e, f], out);
    }
  }
}

const out = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'dfo-rulesy');
mkdirSync(out, { recursive: true });
const text = JSON.stringify(cases);
writeFileSync(join(out, 'b_capitals.json'), text);
console.log(`b_capitals: ${cases.length} cases, ${text.length} bytes`);
