// The procedural textures' engine and their terrain: deterministic, seamless where they tile, drawn only in their
// palette's colours, and every record of the catalog accounted for. Nothing here reads the game's pictures: a synthetic
// palette checks the render's rules, and the terrain is checked against the textures' own palette. Only the forged
// dungeons' census reads the game, to lay its dungeons, and it waits for ARENA2.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { fbm, hash01, valueNoise } from '../../src/world/procTex/procNoise.js';
import { Surface, paintScale, render } from '../../src/world/procTex/procSurface.js';
import { materials, paletteShades, shadeSpec, PALETTE_RUNS, RAMPS } from '../../src/world/procTex/procRamps.js';
import { mottle, blocks } from '../../src/world/procTex/procMaterials.js';
import { paintTerrain, TERRAIN_ARCHIVES, CLIMATES, CORNERS, ISLES, TOWN } from '../../src/world/procTex/recipes/procGround.js';
import { CATALOG, catalogRecords } from '../../src/world/procTex/procCatalog.js';
import { PALETTE_RGB } from '../../src/world/procTex/procPalette.js';
import { packArchives, packUses, paintPackPicture, packGlassMask, keepGlass, summerOf } from '../../src/world/procTex/procPack.js';
import { installPack, paintPicture, _resetPackInstallForTests } from '../../src/world/procTex/procPackInstall.js';
import { packedPicture, unpackedPicture, cachedPicture, keepPicture, PACK_VERSION, _resetPackCacheForTests } from '../../src/world/procTex/procPackCache.js';
import { paintWall } from '../../src/world/procTex/recipes/procWalls.js';
import { vendorTextureCount, isVendorArchive, studioRecordsOf, clearVendorTextures, preloadTextureArchive, vendorTextureStandIn, setTextureDeriveContext } from '../../src/systems/textureReplacement.js';
import { dfmodGroundLayers } from '../../src/systems/dfmodTextures.js';
import { classicRecordRgba } from '../../src/formats/derivedTexture.js';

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

test('procTex pack: every archive the forged world wears paints its first record at its size, opaque, in the palette', () => {
  const archives = packArchives();
  assert.ok(archives.length >= 190, `the pack covers the forged world's archives (${archives.length})`);
  assert.ok(packUses().get('312.3')?.has('window'), 'a record keeps the use the forges name it for');
  for (const a of archives) {
    const size = catalogRecords(a)[0];
    const pic = paintPackPicture(a, 0);
    assert.ok(pic, `${a}.0 is painted`);
    assert.equal(pic.width, size.width);
    assert.equal(pic.height, size.height);
    for (let o = 0; o < pic.data.length; o += 4 * 7) {
      assert.equal(pic.data[o + 3], 255, `${a}.0 is opaque`);
      assert.ok(ownKeys.has(colourKey(pic.data, o)), `${a}.0 keeps to the palette`);
    }
  }
});

const ARENA2 = process.env.ARENA2_PATH;
const needsData = !ARENA2 || !existsSync(ARENA2) ? { skip: 'ARENA2_PATH not set or the path does not exist' } : {};

test('procTex pack: every picture a forged dungeon wears, through its texture table in every mode and in every climate and season, is one the pack paints', needsData, async () => {
  const { loadData } = await import('../../tools/climbDungeonProbe.mjs');
  const { everyDungeon } = await import('../../tools/delveSiteProbe.mjs');
  const { layoutDungeon } = await import('../../src/world/dungeon/dungeonLayout.js');
  const { dungeonTextureTable, applyTextureTable } = await import('../../src/world/dungeon/dungeonTextures.js');
  const { customModelFor } = await import('../../src/world/customModels.js');
  const { forgeLocation, forgeTakes, isForgeModel } = await import('../../src/world/forge/forgeDungeon.js');
  const { FORGE_STYLE_SETS, FORGE_EXIT_TEXTURE } = await import('../../src/world/forge/forgePictures.js');
  const { applyClimate, SEASON } = await import('../../src/world/climateSwaps.js');
  const data = loadData(ARENA2);
  const archives = new Set(packArchives());
  const registered = (archive, record) => archives.has(archive) && !!catalogRecords(archive)?.[record];
  // three dungeons of each type, every model a Forge block stands - its storeys, doors, gates and way out
  const worn = new Set(),
    drawn = new Map(),
    taken = new Map();
  for (const [r, l] of everyDungeon(data.maps)) {
    const loc = data.maps.getLocation(r, l);
    const type = loc.mapTableData?.dungeonType;
    if ((taken.get(type) ?? 0) >= 3 || !forgeTakes(loc)) continue;
    taken.set(type, (taken.get(type) ?? 0) + 1);
    const own = new Set();
    for (const { layout } of layoutDungeon(forgeLocation(loc), data.blocks, data.getModel).blocks)
      for (const { modelIdNum } of [...layout.placements, ...layout.actionDoors])
        if (isForgeModel(modelIdNum)) for (const sub of customModelFor(modelIdNum)?.subMeshes ?? []) own.add(`${sub.textureArchive}.${sub.textureRecord}`);
    own.forEach((key) => worn.add(key));
    // the game draws a dungeon's models through its texture table (scenes/dungeonContext.js), in the settings' mode; a
    // table archive short of the record leaves the model's own picture (world/texRemap.js)
    for (let mode = 0; mode <= 4; mode++) {
      const table = dungeonTextureTable({ locationId: loc.dungeon.recordElement.header.locationId, mapId: loc.mapTableData?.mapId ?? 0, worldClimate: loc.climate.worldClimate, mode });
      for (const key of own) {
        const [archive, record] = key.split('.').map(Number);
        for (const base of [0, 100, 300, 400]) {
          const swapped = applyTextureTable(archive, table, base);
          const at = catalogRecords(swapped)?.[record] ? swapped : archive;
          drawn.set(`${at}.${record}`, `${key} in ${loc.name}, mode ${mode}`);
        }
      }
    }
  }
  assert.ok(taken.size >= 15, `a sample of every type (${taken.size})`);
  for (const set of new Set(Object.values(FORGE_STYLE_SETS).flat())) assert.ok(worn.has(`${set}.0`), `the sample wears ${set}`);
  assert.ok(worn.has(FORGE_EXIT_TEXTURE.join('.')), 'the sample wears the way out');
  for (const set of [19, 119, 319, 419, 68]) assert.ok(drawn.has(`${set}.0`), `the sample's tables draw ${set}`);
  for (const [key, from] of drawn) assert.ok(registered(...key.split('.').map(Number)), `${from}: ${key} is a picture the pack registers`);
  // and the Forge's own pictures in every climate and season, as a host that turns them by climate would draw them
  for (const key of worn) {
    const [archive, record] = key.split('.').map(Number);
    for (const base of [0, 100, 300, 400])
      for (const season of Object.values(SEASON)) {
        const turned = applyClimate(archive, record, base, season);
        assert.ok(registered(turned, record), `${key} in climate ${base}, season ${season}: ${turned}.${record} is a picture the pack registers`);
        drawn.set(`${turned}.${record}`, key);
      }
  }
  for (const key of drawn.keys()) assert.ok(paintPackPicture(...key.split('.').map(Number)), `${key} is painted`);
});

/** The texels two pictures differ at, and how much lighter the second is there on average. */
function changed(from, to) {
  let n = 0,
    lift = 0;
  for (let o = 0; o < from.data.length; o += 4)
    if (colourKey(from.data, o) !== colourKey(to.data, o)) {
      n++;
      lift += (to.data[o] + to.data[o + 1] + to.data[o + 2] - from.data[o] - from.data[o + 1] - from.data[o + 2]) / 3;
    }
  return { share: n / (from.data.length / 4), lift: n ? lift / n : 0 };
}

test('procTex pack: a solid colour is its palette index; a winter set is its summer one with snow and nothing else', () => {
  const solid = paintPackPicture(1, 5);
  assert.deepEqual([...solid.data.slice(0, 3)], [...PALETTE_RGB.slice(133 * 3, 133 * 3 + 3)], 'archive 1 record 5 is index 133');
  assert.equal(summerOf(313), 312);
  assert.equal(summerOf(312), null);
  for (const [winter, summer, record] of [[313, 312, 1], [80, 79, 0], [83, 82, 1]]) {
    assert.equal(summerOf(winter), summer, `${winter} is ${summer} snowed`);
    const { share, lift } = changed(paintPackPicture(summer, record), paintPackPicture(winter, record));
    assert.ok(share > 0.02 && share < 0.6, `${winter}.${record}: snow on part of it (${share.toFixed(3)})`);
    assert.ok(lift > 20, `${winter}.${record}: where it changed, it is lighter - snow (${lift.toFixed(1)})`);
  }
  assert.equal(summerOf(81), null, 'the books are no winter set');
  assert.deepEqual(paintPackPicture(342, 0).data, paintPackPicture(342, 0).data, 'the same picture every time');
});

test('procTex pack: the books are books, not a city wall; an animated record moves only where it moves', () => {
  assert.equal(paintWall({ archive: 81, record: 0, frame: 0, frames: 1, width: 64, height: 64, seed: 1, uses: new Set() }), null);
  assert.equal(paintPackPicture(81, 0).glass, null, 'a shelf of books has no window');
  const hearth = [0, 1, 2, 3].map((frame) => paintPackPicture(87, 0, frame));
  const { width, height } = hearth[0];
  for (const frame of [1, 2, 3]) {
    let moved = 0,
      still = 0;
    for (let y = 0; y < height; y++)
      for (let x = 0; x < width; x++) {
        const o = (y * width + x) * 4;
        const differs = colourKey(hearth[0].data, o) !== colourKey(hearth[frame].data, o);
        const fire = y > height * 0.35 && Math.abs(x - width / 2) < width * 0.3;
        if (differs && fire) moved++;
        if (differs && !fire) still++;
      }
    assert.ok(moved > 0, `the fire moves in frame ${frame}`);
    assert.ok(still < width * height * 0.03, `frame ${frame}: the stone round the fire stays (${still} texels moved)`);
  }
});

test('procTex pack: a window keeps its panes - every kind, the dark hole too - and nothing else keeps glass', () => {
  for (const [archive, record] of [[312, 3], [26, 3], [64, 3], [172, 3], [316, 2]]) {
    const pic = paintPackPicture(archive, record);
    assert.ok(pic.glass?.some(Boolean), `${archive}.${record} has glass`);
    keepGlass(archive, record, pic);
    const mask = packGlassMask(archive, record);
    assert.deepEqual([mask.width, mask.height], [pic.width, pic.height]);
    // the window light's rows run bottom-up: its row 0 is the picture's last
    for (let y = 0; y < pic.height; y++)
      for (let x = 0; x < pic.width; x++)
        assert.equal(mask.colors[((pic.height - 1 - y) * pic.width + x) * 4] === 255, pic.glass[y * pic.width + x] === 1, `${archive}.${record} pane at ${x},${y}`);
  }
  for (const [archive, record] of [[48, 0], [71, 0], [74, 2], [81, 0], [312, 1]]) assert.equal(paintPackPicture(archive, record).glass, null, `${archive}.${record} keeps no glass`);
});

test('procTex pack: the install stands every pack archive in whole, the ground too, once', () => {
  clearVendorTextures();
  _resetPackInstallForTests();
  try {
    const n = installPack();
    assert.ok(n > 1800, `every picture and every ground record registered (${n})`);
    assert.equal(vendorTextureCount(), n);
    assert.ok(isVendorArchive(312), 'a wall set stands in whole');
    assert.ok(isVendorArchive(302), 'and the ground: no TEXTURE file is read for it');
    assert.equal(studioRecordsOf(302).length, 56, 'its records laid in the ground set as the studio\'s are');
    assert.equal(installPack(), 0, 'once');
    clearVendorTextures();
    assert.equal(installPack(), n, 'again when the registry was cleared under it');
  } finally {
    clearVendorTextures();
    _resetPackInstallForTests();
  }
});

test('procTex pack: the ground set is built from the pack alone - its stand-in shell, its pictures, their size', async () => {
  clearVendorTextures();
  _resetPackInstallForTests();
  try {
    installPack();
    setTextureDeriveContext({ classicRgba: async () => null }); // the data pipeline's, which the pack's builds never read
    await preloadTextureArchive(302);
    const shell = vendorTextureStandIn(302);
    assert.equal(shell.recordCount, 56);
    const layers = await dfmodGroundLayers(302, shell);
    assert.equal(layers.length, 56);
    assert.ok(layers.every((l) => l.width === 64 && l.height === 64));
    const four = paintPackPicture(302, 4);
    // the layer is bottom-up (getColor32's order), the picture top-down
    const row = (l, y) => [...l.colors.slice((63 - y) * 64 * 4, (63 - y) * 64 * 4 + 12)];
    assert.deepEqual(row(layers[4], 10), [...four.data.slice(10 * 64 * 4, 10 * 64 * 4 + 12)], 'record 4 is the pack\'s');
    assert.equal(classicRecordRgba(shell.getDFBitmap(4, 0), null).width, 64, 'a stand-in record reads as RGBA without a palette');
  } finally {
    clearVendorTextures();
    _resetPackInstallForTests();
  }
});

/** A Worker stand-in: answers each ask by painting as the real one does, or fails as one that would not start. */
function fakeWorkers({ fail = false, error = false } = {}) {
  const made = [];
  class FakeWorker {
    constructor() {
      made.push(this);
      if (fail) setImmediate(() => this.onerror?.({ preventDefault() {} }));
    }
    postMessage({ id, archive, record, frame }) {
      if (fail) return;
      setImmediate(() => {
        if (error) return this.onmessage({ data: { id, error: 'no such recipe' } });
        const pic = paintPackPicture(archive, record, frame);
        this.onmessage({ data: pic ? { id, ...pic } : { id, none: true } });
      });
    }
    terminate() {
      this.ended = true;
    }
  }
  return { FakeWorker, made };
}

test('procTex pack: workers answer each ask; a worker that fails hands every waiting ask to the page; an error is an error', async () => {
  const had = globalThis.Worker;
  const warn = console.warn;
  try {
    console.warn = () => {};
    for (const [opts, expect] of [[{}, 'answered'], [{ fail: true }, 'painted here'], [{ error: true }, 'rejected']]) {
      const { FakeWorker, made } = fakeWorkers(opts);
      globalThis.Worker = FakeWorker;
      _resetPackInstallForTests();
      const asks = [paintPicture(312, 0), paintPicture(312, 1), paintPicture(312, 3)];
      if (expect === 'rejected') {
        await assert.rejects(asks[0], /no such recipe/);
        await Promise.allSettled(asks);
        continue;
      }
      const pics = await Promise.all(asks);
      assert.ok(made.length >= 1, 'workers were made');
      pics.forEach((pic, k) => assert.deepEqual(pic.data, paintPackPicture(312, [0, 1, 3][k]).data, `${expect}: the same picture`));
      if (expect === 'painted here') {
        assert.ok(made.every((w) => w.ended), 'the failed pool is ended');
        assert.deepEqual((await paintPicture(312, 2)).data, paintPackPicture(312, 2).data, 'and later asks paint here');
      }
    }
  } finally {
    globalThis.Worker = had;
    console.warn = warn;
    _resetPackInstallForTests();
  }
});

/** A small IndexedDB in memory: one database of stores, each a Map; a request answers on the next turn. */
function memoryIndexedDb() {
  const dbs = new Map();
  const request = (run) => {
    const req = {};
    setImmediate(() => {
      req.result = run();
      req.onsuccess?.();
    });
    return req;
  };
  return {
    dbs,
    open(name) {
      const req = {};
      setImmediate(() => {
        const fresh = !dbs.has(name);
        if (fresh) dbs.set(name, new Map());
        const stores = dbs.get(name);
        req.result = {
          objectStoreNames: { contains: (store) => stores.has(store) },
          createObjectStore: (store) => stores.set(store, new Map()),
          transaction: (store) => ({
            objectStore: () => ({
              get: (key) => request(() => stores.get(store).get(key)),
              put: (value, key) => request(() => stores.get(store).set(key, structuredClone(value))),
              clear: () => request(() => stores.get(store).clear()),
            }),
          }),
        };
        if (fresh) req.onupgradeneeded?.();
        req.onsuccess?.();
      });
      return req;
    },
  };
}

test('procTex pack: a painted picture is kept on the device as palette indices, under the pack version, and drawn again as painted', async () => {
  const pic = paintPackPicture(312, 3);
  const packed = packedPicture(pic);
  assert.equal(packed.indices.length, pic.width * pic.height, 'one byte a texel');
  assert.deepEqual(unpackedPicture(packed).data, new Uint8ClampedArray(pic.data), 'drawn back as painted');
  pic.glass[0] ^= 1;
  assert.notEqual(packed.glass[0], pic.glass[0], 'the glass kept is its own copy');
  pic.glass[0] ^= 1;
  assert.equal(packedPicture({ width: 1, height: 1, data: [1, 2, 3, 255] }), null, 'a colour off the palette is not kept');
  const had = globalThis.indexedDB;
  try {
    globalThis.indexedDB = memoryIndexedDb();
    _resetPackCacheForTests();
    assert.equal(await cachedPicture(312, 3), null, 'nothing kept yet');
    await keepPicture(312, 3, 0, pic);
    assert.deepEqual((await cachedPicture(312, 3)).data, new Uint8ClampedArray(pic.data), 'kept, and drawn as painted');
    const store = globalThis.indexedDB.dbs.get('procedural-textures').get('pictures');
    assert.equal(store.get('version'), PACK_VERSION);
    store.set('version', 'an older pack');
    _resetPackCacheForTests();
    assert.equal(await cachedPicture(312, 3), null, 'another version\'s pictures are forgotten');
    delete globalThis.indexedDB;
    _resetPackCacheForTests();
    assert.equal(await cachedPicture(312, 3), null, 'no IndexedDB: nothing kept, nothing broken');
    await keepPicture(312, 3, 0, pic);
  } finally {
    globalThis.indexedDB = had;
    _resetPackCacheForTests();
  }
});

test('procTex catalog: every archive parses, and the whole holds 6,713 records', () => {
  let records = 0;
  for (const a of Object.keys(CATALOG)) records += catalogRecords(Number(a)).length;
  assert.equal(records, 6713);
  assert.deepEqual(catalogRecords(302)[0], { width: 64, height: 64, frames: 1 });
  assert.equal(catalogRecords(99999), null);
});
