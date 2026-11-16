// The procedural textures' engine and their terrain: deterministic, seamless where they tile, drawn only in their
// palette's colours, and every record of the catalog accounted for. Nothing here reads the game: a synthetic palette
// checks the render's rules, and the terrain is checked against the textures' own palette.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fbm, hash01, valueNoise } from '../../src/world/procTex/procNoise.js';
import { Surface, paintScale, render } from '../../src/world/procTex/procSurface.js';
import { materials, paletteShades, shadeSpec, PALETTE_RUNS, RAMPS } from '../../src/world/procTex/procRamps.js';
import { mottle, blocks } from '../../src/world/procTex/procMaterials.js';
import { paintTerrain, TERRAIN_ARCHIVES, CLIMATES, CORNERS, ISLES, TOWN } from '../../src/world/procTex/recipes/procGround.js';
import { CATALOG, catalogRecords } from '../../src/world/procTex/procCatalog.js';
import { PALETTE_RGB } from '../../src/world/procTex/procPalette.js';
import { packArchives, packUses, paintPackPicture, packGlassMask, keepGlass, summerOf } from '../../src/world/procTex/procPack.js';
import { installPack } from '../../src/world/procTex/procPackInstall.js';
import { vendorTextureCount, isVendorArchive, studioRecordsOf, clearVendorTextures } from '../../src/systems/textureReplacement.js';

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
/** The textures' own palette's colours, index 0 (clear) aside. */
const ownKeys = new Set(Array.from({ length: 255 }, (_, k) => (PALETTE_RGB[(k + 1) * 3] << 16) | (PALETTE_RGB[(k + 1) * 3 + 1] << 8) | PALETTE_RGB[(k + 1) * 3 + 2]));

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
  }
});

test('procTex render: a material given counts by palette index is drawn in those proportions', () => {
  paintScale(1);
  const rgb = new Uint8Array(PALETTE.rgb.flat());
  const s = new Surface(32, 32);
  const m = materials([['dirt', RAMPS.dirt, [[4, 2, 5]], { 66: 3, 67: 0, 68: 0, 69: 1 }]]);
  mottle(s, { mat: m.dirt, amp: 0.3 });
  const pic = render(s, m.ramps, { palette: paletteShades(m, rgb), spread: 0.7 });
  const seen = new Map();
  for (let o = 0; o < pic.data.length; o += 4) seen.set(colourKey(pic.data, o), (seen.get(colourKey(pic.data, o)) ?? 0) + 1);
  const at = (idx) => seen.get((PALETTE.rgb[idx][0] << 16) | (PALETTE.rgb[idx][1] << 8) | PALETTE.rgb[idx][2]) ?? 0;
  assert.equal(at(66) + at(69), 1024, 'only the counted shades are drawn');
  assert.ok(Math.abs(at(66) / 1024 - 0.75) < 0.03, `three in four texels take the commoner shade (${at(66)})`);
});

test('procTex shades: a rule gives each run its shades, most at its peak, an accent kept apart at its share', () => {
  const spec = shadeSpec('snd 8 2/1, gry 11 .5/.5 *.5, ~pch 3 1/1 *.02');
  assert.deepEqual(spec.runs[0], [4, 3, 11]);
  assert.deepEqual(spec.runs[2], [2, 1, 6, 0.02]);
  const snd = Array.from({ length: 16 }, (_, k) => spec.counts[64 + k] ?? 0);
  assert.equal(snd.indexOf(Math.max(...snd)), 8, 'the peak shade takes the most');
  assert.ok(snd[5] > snd[10], 'a wider spread to the light keeps more there');
  const total = (run) => Object.entries(spec.counts).reduce((sum, [idx, n]) => sum + (Number(idx) >> 4 === run ? n : 0), 0);
  assert.ok(Math.abs(total(7) / total(4) - 0.5) < 1e-6, 'a run\'s weight is its share against the others');
  assert.equal(Object.keys(spec.counts).filter((idx) => Number(idx) >> 4 === 2).length, 0, 'an accent has no counts');
  assert.throws(() => shadeSpec('mud 3 1/1'));
});

test('procTex terrain: every climate names its classes\' shades and its mix rules in recipe text alone', () => {
  for (const clim of Object.values(CLIMATES)) {
    if (!clim) continue;
    for (const cell of clim.classes) assert.ok(shadeSpec(cell.shades).runs.length > 0);
    for (const key of ['shore', 'weed', 'paving', 'field']) if (clim[key]) assert.ok(shadeSpec(clim[key]).runs.length > 0);
    for (const [pair, rule] of Object.entries(clim.meet)) {
      assert.match(pair, /^[WDGS]{2}$/);
      for (const part of rule.split(', ')) assert.match(part, /^([WDGSKVX] [\d.]+ -?[\d.]+\/[\d.]+( -?[\d.]+)?|t -?[\d.]+\/[\d.]+)$/, `${pair}: '${part}'`);
    }
  }
  assert.equal(PALETTE_RGB.length, 768, 'the textures carry their own palette');
});

test('procTex render: two materials sharing one set of counts are ranked as one - the darker painted takes the dark', () => {
  paintScale(1);
  const rgb = new Uint8Array(PALETTE.rgb.flat());
  const counts = { 66: 1, 67: 1, 68: 1, 69: 1 };
  const m = materials([
    ['stone', RAMPS.dirt, [[4, 2, 5]], counts],
    ['mortar', RAMPS.dirt, [[4, 2, 5]], counts],
  ]);
  const s = new Surface(16, 16);
  s.each((x, y, i) => {
    s.mat[i] = x < 4 ? m.mortar : m.stone;
    s.tone[i] = x < 4 ? 0.1 : 0.6 + (x + y) * 0.001;
  });
  const pic = render(s, m.ramps, { palette: paletteShades(m, rgb), spread: 0.7 });
  const darkest = PALETTE.rgb[69];
  for (let y = 0; y < 16; y++)
    for (let x = 0; x < 4; x++) {
      const o = (y * 16 + x) * 4;
      assert.deepEqual([pic.data[o], pic.data[o + 1], pic.data[o + 2]], darkest, 'the mortar takes the darkest quarter');
    }
});

test('procTex terrain: every record of every set paints 64 x 64, opaque, the same each time, in the palette', () => {
  paintScale(1);
  const records = new Set([...Object.keys(CORNERS), ...Object.keys(ISLES), ...Object.keys(TOWN)].map(Number));
  assert.equal(records.size, 56, 'the corner rule, the islands and the town plans name all 56 records');
  for (const a of TERRAIN_ARCHIVES)
    for (const r of [0, 1, 2, 3, 5, 13, 46, 54]) {
      const pic = paintTerrain(a, r);
      assert.equal(pic.width, 64);
      assert.equal(pic.height, 64);
      for (let o = 0; o < pic.data.length; o += 4) {
        assert.equal(pic.data[o + 3], 255);
        assert.ok(ownKeys.has(colourKey(pic.data, o)), `${a}-${r} drew a colour not in the palette`);
      }
    }
  assert.deepEqual(paintTerrain(302, 7).data, paintTerrain(302, 7).data);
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

test('procTex pack: every archive the forged world wears paints its first record at its size, opaque', () => {
  const archives = packArchives();
  assert.ok(archives.length >= 190, `the pack covers the forged world's archives (${archives.length})`);
  assert.ok(packUses().get('312.3')?.has('window'), 'a record keeps the use the forges name it for');
  for (const a of archives) {
    const size = catalogRecords(a)[0];
    const pic = paintPackPicture(a, 0);
    assert.ok(pic, `${a}.0 is painted`);
    assert.equal(pic.width, size.width);
    assert.equal(pic.height, size.height);
    for (let o = 3; o < pic.data.length; o += 4 * 97) assert.equal(pic.data[o], 255, `${a}.0 is opaque`);
  }
});

test('procTex pack: a solid colour is its palette index, a window keeps its panes, a winter wall is its summer one snowed', () => {
  const solid = paintPackPicture(1, 5);
  assert.deepEqual([...solid.data.slice(0, 3)], [...PALETTE_RGB.slice(133 * 3, 133 * 3 + 3)], 'archive 1 record 5 is index 133');
  const win = paintPackPicture(312, 3);
  assert.ok(win.glass && win.glass.some(Boolean), 'the window wall has glass');
  keepGlass(312, 3, win);
  const mask = packGlassMask(312, 3);
  assert.equal(mask.width, win.width);
  assert.equal(summerOf(313), 312);
  assert.equal(summerOf(312), null);
  assert.notDeepEqual(paintPackPicture(313, 1).data, paintPackPicture(312, 1).data, 'winter adds its snow');
  assert.deepEqual(paintPackPicture(342, 0).data, paintPackPicture(342, 0).data, 'the same picture every time');
});

test('procTex pack: the install stands the forged archives in whole and lays the ground over its set', () => {
  clearVendorTextures();
  try {
    const n = installPack();
    assert.ok(n > 1800, `every picture and every ground record registered (${n})`);
    assert.equal(vendorTextureCount(), n);
    assert.ok(isVendorArchive(312), 'a wall set stands in whole');
    assert.ok(!isVendorArchive(302), 'the ground keeps its classic set beneath');
    assert.equal(studioRecordsOf(302).length, 56);
    assert.equal(installPack(), 0, 'once');
  } finally {
    clearVendorTextures();
  }
});

test('procTex catalog: every archive parses, and the whole holds 6,713 records', () => {
  let records = 0;
  for (const a of Object.keys(CATALOG)) records += catalogRecords(Number(a)).length;
  assert.equal(records, 6713);
  assert.deepEqual(catalogRecords(302)[0], { width: 64, height: 64, frames: 1 });
  assert.equal(catalogRecords(99999), null);
});
