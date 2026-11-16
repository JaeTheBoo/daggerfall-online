// The procedural textures' engine and their terrain: deterministic, seamless where they tile, drawn only in the
// palette's own colours when a palette is loaded, and every record of the catalog accounted for. A synthetic palette
// stands in for the player's, so none of this needs the game's files.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fbm, hash01, valueNoise } from '../../src/world/procTex/procNoise.js';
import { Surface, paintScale, render } from '../../src/world/procTex/procSurface.js';
import { materials, paletteShades, PALETTE_RUNS, RAMPS } from '../../src/world/procTex/procRamps.js';
import { mottle, blocks } from '../../src/world/procTex/procMaterials.js';
import { paintTerrain, TERRAIN_ARCHIVES, CORNERS, ISLES, TOWN } from '../../src/world/procTex/recipes/procGround.js';
import { CATALOG, catalogRecords } from '../../src/world/procTex/procCatalog.js';
import { setDfLookPalette } from '../../src/world/dfLook.js';

/** A palette of 256 distinct colours, laid out in sixteen runs of sixteen shades, light to dark, as the game's is. */
const PALETTE = (() => {
  const rgb = [];
  for (let run = 0; run < 16; run++)
    for (let shade = 0; shade < 16; shade++) {
      const l = 1 - shade / 16;
      const hue = (run / 16) * Math.PI * 2;
      rgb.push([
        Math.round(255 * l * (0.6 + 0.4 * Math.cos(hue))),
        Math.round(255 * l * (0.6 + 0.4 * Math.cos(hue + 2.1))),
        Math.round(255 * l * (0.6 + 0.4 * Math.cos(hue + 4.2))),
      ]);
    }
  return { getRed: (i) => rgb[i][0], getGreen: (i) => rgb[i][1], getBlue: (i) => rgb[i][2], rgb };
})();
const colourKey = (d, o) => (d[o] << 16) | (d[o + 1] << 8) | d[o + 2];
const paletteKeys = new Set(PALETTE.rgb.slice(1).map(([r, g, b]) => (r << 16) | (g << 8) | b));

test('procTex noise: a hash of a place is the hash of the texel it lies in, and fractal noise wraps at the picture edge', () => {
  assert.equal(hash01(7, 3.2, 5.4), hash01(7, 3, 5));
  assert.equal(hash01(7, 2.6, 4.6), hash01(7, 3, 5), 'a place past the half belongs to the next texel');
  for (let y = 0; y < 64; y += 7) assert.ok(Math.abs(fbm(3, 0, y, 64, 64) - fbm(3, 64, y, 64, 64)) < 1e-9);
  assert.ok(Math.abs(valueNoise(1, 0, 2.5, 4, 4) - valueNoise(1, 4, 2.5, 4, 4)) < 1e-9);
});

test('procTex surface: a fine surface hands painters texel-unit places and draws at the texel size', () => {
  paintScale(4);
  try {
    const s = new Surface(8, 4);
    assert.equal(s.gw, 32);
    assert.equal(s.gh, 16);
    const xs = [];
    s.each((x) => xs.push(x), 0, 0, 1, 1);
    assert.deepEqual(xs.slice(0, 4), [-0.375, -0.125, 0.125, 0.375]);
    const m = materials(['stone']);
    mottle(s, { mat: m.stone });
    const pic = render(s, m.ramps);
    assert.equal(pic.width, 8);
    assert.equal(pic.height, 4);
  } finally {
    paintScale(1);
  }
});

test('procTex palette: a material keeps to its palette runs, one run in its painters\' order, runs as equals by light', () => {
  const rgb = new Uint8Array(PALETTE.rgb.flat());
  const m = materials(['brickDark', 'rockGrey', 'water']);
  const pal = paletteShades(m, rgb);
  const red = PALETTE_RUNS.brickDark.filter((r) => r[3] === undefined);
  assert.equal(red.length, 1);
  assert.deepEqual([...pal.shades[m.brickDark]], [...Array.from({ length: red[0][2] - red[0][1] + 1 }, (_, k) => red[0][0] * 16 + red[0][2] - k)]);
  const lum = (i) => 0.2126 * rgb[i * 3] + 0.7152 * rgb[i * 3 + 1] + 0.0722 * rgb[i * 3 + 2];
  const grey = [...pal.shades[m.rockGrey]];
  for (let k = 1; k < grey.length; k++) assert.ok(lum(grey[k]) >= lum(grey[k - 1]), 'merged runs climb in light');
  assert.ok(pal.accents[m.water].length >= 1, 'water carries its teal accent');
  for (const key of Object.keys(PALETTE_RUNS)) assert.ok(RAMPS[key], `${key} has runs and no ramp to draw it without a palette`);
});

test('procTex render: with a palette loaded every texel is one of the palette\'s colours, never index 0', () => {
  setDfLookPalette(PALETTE);
  paintScale(2);
  try {
    const rgb = new Uint8Array(PALETTE.rgb.flat());
    const s = new Surface(32, 32);
    const m = materials(['stone', 'mortar']);
    blocks(s, { mat: m.stone, mortar: m.mortar, rows: 4, widths: [8, 14] });
    const pic = render(s, m.ramps, { palette: paletteShades(m, rgb), spread: 0.7 });
    for (let o = 0; o < pic.data.length; o += 4) assert.ok(paletteKeys.has(colourKey(pic.data, o)));
  } finally {
    paintScale(1);
    setDfLookPalette(null);
  }
});

test('procTex terrain: every record of every set paints 64 x 64, opaque, the same each time, in the palette', () => {
  setDfLookPalette(PALETTE);
  paintScale(1);
  try {
    const records = new Set([...Object.keys(CORNERS), ...Object.keys(ISLES), ...Object.keys(TOWN)].map(Number));
    assert.equal(records.size, 56, 'the corner rule, the islands and the town plans name all 56 records');
    for (const a of TERRAIN_ARCHIVES)
      for (const r of [0, 1, 2, 3, 5, 13, 46, 54]) {
        const pic = paintTerrain(a, r);
        assert.equal(pic.width, 64);
        assert.equal(pic.height, 64);
        for (let o = 0; o < pic.data.length; o += 4) {
          assert.equal(pic.data[o + 3], 255);
          assert.ok(paletteKeys.has(colourKey(pic.data, o)), `${a}-${r} drew a colour not in the palette`);
        }
      }
    assert.deepEqual(paintTerrain(302, 7).data, paintTerrain(302, 7).data);
  } finally {
    setDfLookPalette(null);
  }
});

test('procTex terrain: a plain set tiles - its left and right edges, and its top and bottom, meet as neighbours do', () => {
  paintScale(1);
  for (const r of [0, 1, 2, 3]) {
    const pic = paintTerrain(302, r);
    const lum = (x, y) => {
      const o = (y * 64 + x) * 4;
      return 0.3 * pic.data[o] + 0.59 * pic.data[o + 1] + 0.11 * pic.data[o + 2];
    };
    let seam = 0,
      inner = 0;
    for (let y = 0; y < 64; y++) {
      seam += Math.abs(lum(63, y) - lum(0, y));
      inner += Math.abs(lum(31, y) - lum(32, y));
    }
    assert.ok(seam < inner * 1.6 + 64, `302-${r}: the wrap seam (${seam}) is no rougher than the middle (${inner})`);
  }
});

test('procTex catalog: every archive parses, and the whole holds 6,713 records', () => {
  let records = 0;
  for (const a of Object.keys(CATALOG)) records += catalogRecords(Number(a)).length;
  assert.equal(records, 6713);
  assert.deepEqual(catalogRecords(302)[0], { width: 64, height: 64, frames: 1 });
  assert.equal(catalogRecords(99999), null);
});
