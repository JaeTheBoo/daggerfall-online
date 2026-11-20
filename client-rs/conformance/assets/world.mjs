// The exterior world past the Bay and on it, as the JS builds it: the continent's ground (src/world/tamriel/tamrielGround.js
// groundWoods over the trace of TMAP00I0.IMG and TAMRIEL2.IMG, fitted to the Bay as the world host fits it), the climates,
// DFU's nature scatter (src/world/terrain/terrainNature.js layoutNature) and a town's DFU stamp and flattening
// (terrainTiles.js setLocationTiles, calcAvgMaxHeight, blendLocationTerrain).
//
// The continent's per-pixel bytes (tamrielHeightByte, tamrielClimateAt, rumareBasin) are baked once to a cache file OUTSIDE
// the repo (continentPath(): $DFO_CONTINENT, else $XDG_CACHE_HOME/dfo or ~/.cache/dfo). They are derived from ARENA2, so
// the fixture holds only FNV-1a hashes: of each tested pixel's window of those bytes (the Rust test checks the bake against
// them) and of everything built on them.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { homedir } from 'node:os';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { MapsFile, getWorldClimateSettings, longitudeLatitudeToMapPixel } from '../../../src/formats/mapsFile.js';
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { preloadTamrielTrace } from '../../../src/ui/tamrielTrace.js';
import { fitBayToPicture, setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit, tamrielFrameInBay, tamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { isWaterPixel } from '../../../src/ui/overworldModel.js';
import { groundWoods, groundClimateIndex, tamrielHeightByte, tamrielClimateAt, bayEdgeDistance, dropGroundCache } from '../../../src/world/tamriel/tamrielGround.js';
import { rumareBasin } from '../../../src/world/rumareWaters.js';
import { generatePixelTerrain } from '../../../src/world/terrain/terrainGen.js';
import { generateSamples, HEIGHTMAP_DIMENSION } from '../../../src/world/terrain/terrainSampler.js';
import { setLocationTiles, calcAvgMaxHeight, blendLocationTerrain } from '../../../src/world/terrain/terrainTiles.js';
import { layoutNature } from '../../../src/world/terrain/terrainNature.js';
import { WATER_MASK_TABLE, WATER_DRAW_MASK_TABLE } from '../../../src/world/water/waterCorners.js';
import { StreamingWorldState } from '../../../src/world/streamingWorld.js';
import { fnv, readArena2 } from './_util.mjs';

/** The bake's file: the Rust crate reads the same path (dfo_terrain::continent::default_path). */
export function continentPath() {
  if (process.env.DFO_CONTINENT) return process.env.DFO_CONTINENT;
  return join(process.env.XDG_CACHE_HOME || join(homedir(), '.cache'), 'dfo', 'continent.bin');
}

/** Pixels the kernel reads round a baked box's edge: its windows reach 2 past a pixel, the large map 3. */
const MARGIN = 8;
const MAGIC = 'DFOCONT1';

/** The continent's bytes over the frame (and MARGIN round it): heights, climates, and the Rumare basin's sparse cells. */
function bake(path, fit) {
  const f = tamrielFrameInBay();
  const x0 = Math.floor(f.x0) - MARGIN, y0 = Math.floor(f.y0) - MARGIN;
  const w = Math.ceil(f.x0 + f.w) + MARGIN - x0, h = Math.ceil(f.y0 + f.h) + MARGIN - y0;
  const heights = new Uint8Array(w * h), climates = new Uint8Array(w * h), basin = [];
  for (let j = 0; j < h; j++) {
    for (let i = 0; i < w; i++) {
      const x = x0 + i, y = y0 + j, c = tamrielClimateAt(x, y);
      if (!(c >= 0 && c < 256)) throw new Error(`climate ${c} at ${x},${y} does not fit a byte`);
      heights[j * w + i] = tamrielHeightByte(x, y);
      climates[j * w + i] = c;
      const b = rumareBasin(x, y);
      if (b > 0) basin.push([x, y, b]);
    }
    if (j % 256 === 0) dropGroundCache();
  }
  const head = Buffer.alloc(8 + 16 + 24 + 4);
  head.write(MAGIC, 0, 'latin1');
  head.writeInt32LE(x0, 8); head.writeInt32LE(y0, 12); head.writeUInt32LE(w, 16); head.writeUInt32LE(h, 20);
  head.writeDoubleLE(fit.ox, 24); head.writeDoubleLE(fit.oy, 32); head.writeDoubleLE(fit.ppu, 40);
  head.writeUInt32LE(basin.length, 48);
  const cells = Buffer.alloc(basin.length * 16);
  basin.forEach(([x, y, b], k) => { cells.writeInt32LE(x, k * 16); cells.writeInt32LE(y, k * 16 + 4); cells.writeDoubleLE(b, k * 16 + 8); });
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, Buffer.concat([head, heights, climates, cells]));
  return { x0, y0, w, h, heights, climates, basin };
}

/** Whether a kept bake still answers the JS's own law on a sparse sweep (the law moved under the same fit: bake again). */
function fresh(b) {
  for (let j = 0; j < b.h; j += 31) for (let i = 0; i < b.w; i += 29) {
    const x = b.x0 + i, y = b.y0 + j;
    if (b.heights[j * b.w + i] !== tamrielHeightByte(x, y) || b.climates[j * b.w + i] !== tamrielClimateAt(x, y)) return false;
  }
  return true;
}

/** The bake on disk when it is of this fit and still the law's, else a fresh one. */
function bakeFor(fit) {
  const path = continentPath();
  if (existsSync(path)) {
    const b = readFileSync(path);
    if (b.toString('latin1', 0, 8) === MAGIC && b.readDoubleLE(24) === fit.ox && b.readDoubleLE(32) === fit.oy && b.readDoubleLE(40) === fit.ppu) {
      const x0 = b.readInt32LE(8), y0 = b.readInt32LE(12), w = b.readUInt32LE(16), h = b.readUInt32LE(20);
      const at = 52 + 2 * w * h, basin = Array.from({ length: b.readUInt32LE(48) }, (_, k) => [b.readInt32LE(at + k * 16), b.readInt32LE(at + k * 16 + 4), b.readDoubleLE(at + k * 16 + 8)]);
      const kept = { x0, y0, w, h, heights: b.subarray(52, 52 + w * h), climates: b.subarray(52 + w * h, at), basin };
      if (fresh(kept)) return kept;
    }
  }
  return bake(path, fit);
}

/** A window of the continent's own law about a pixel, x fastest: what the Rust test checks its bake against. */
function windowOf(x, y) {
  const n = 12, heights = new Uint8Array(n * n), climates = new Uint8Array(n * n), keep = new Float64Array(n * n);
  for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
    heights[j * n + i] = tamrielHeightByte(x - 4 + i, y - 4 + j);
    climates[j * n + i] = tamrielClimateAt(x - 4 + i, y - 4 + j);
    keep[j * n + i] = rumareBasin(x - 4 + i, y - 4 + j);
  }
  return { heights: fnv(heights), climates: fnv(climates), basin: fnv(keep) };
}

/** The nature flats as [record, x, y, z] f64s. */
const flatsHash = (flats) => fnv(Float64Array.from(flats.flatMap((f) => [f.record, f.x, f.y, f.z])));

/** Land, sea and climate picks past the Bay, the first of each on a coarse sweep of the bake (deterministic). */
function picks(b) {
  const want = {
    highland: (h) => h >= 60,
    lowland: (h) => h >= 6 && h <= 20,
    sea: (h) => h === 0,
    desert: (h, c) => h > 6 && (c === 224 || c === 225),
    mountain: (h, c) => h > 6 && c === 226,
    swamp: (h, c) => h > 6 && c === 228,
  };
  const out = [];
  for (const [name, ok] of Object.entries(want)) {
    let hit = null;
    for (let j = 40; j < b.h - 40 && !hit; j += 37) for (let i = 40; i < b.w - 40 && !hit; i += 41) {
      const x = b.x0 + i, y = b.y0 + j;
      if (bayEdgeDistance(x, y) > 40 && ok(b.heights[j * b.w + i], b.climates[j * b.w + i])) hit = [x, y];
    }
    if (hit) out.push({ name, px: hit[0], py: hit[1] });
  }
  // the Rumare basin about the Imperial City: a cell half let down, its large map eased
  const half = b.basin.find(([, , v]) => v > 0.3 && v < 0.9);
  if (half) out.push({ name: 'rumare basin', px: half[0], py: half[1] });
  return out;
}

export default async function (arena2) {
  const bytes = (n) => readArena2(arena2, n);
  const pal = new DFPalette();
  pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const bay = new WoodsFile();
  if (!bay.load(bytes('WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const blocks = new BlocksFile();
  if (!blocks.load(bytes('BLOCKS.BSA'))) throw new Error('BLOCKS.BSA did not load');
  const fitAt = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), bay.getHeightMapValue(x, y)), trace });
  setTamrielTrace(trace);
  setTamrielFit({ ox: fitAt.ox * fitAt.ppu, oy: fitAt.oy * fitAt.ppu, ppu: fitAt.ppu });
  try {
    const fit = { ...tamrielFit() };
    const b = bakeFor(fit);
    const ground = groundWoods(bay);
    const climateAt = groundClimateIndex(maps.getClimateIndex.bind(maps));
    const named = [
      { name: 'bay hills', px: 207, py: 213 },
      { name: 'bay coast', px: 659, py: 206 },
      { name: 'seam west', px: -1, py: 250 },
      { name: 'blend west', px: -6, py: 250 },
      { name: 'blend east', px: 1010, py: 250 },
      { name: 'blend north', px: 500, py: -9 },
      { name: 'blend south', px: 500, py: 503 },
      ...picks(b),
    ];
    const pixels = [];
    for (const p of named) {
      const climate = climateAt(p.px, p.py);
      const settings = getWorldClimateSettings(climate);
      const row = { ...p, window: windowOf(p.px, p.py), climate, height: ground.getHeightMapValue(p.px, p.py), strides: [] };
      for (const stride of [1, 4]) {
        const t = generatePixelTerrain({ woods: ground, px: p.px, py: p.py, stride, tilemap: new Uint8Array(128 * 128), climateType: settings.climateType });
        const s = { stride, samples: fnv(t.samples), tilemap: fnv(t.tilemap), tilemapBytes: fnv(t.tilemapBytes), positions: fnv(t.positions), normals: fnv(t.normals) };
        if (stride === 1) {
          const flats = layoutNature(t.samples, t.tilemap, { mapPixelX: p.px, mapPixelY: p.py, rawWorldHeight: ground.getHeightMapValue(p.px, p.py), climateType: settings.climateType });
          s.flats = flats.length;
          s.flatsHash = flatsHash(flats);
          s.water = fnv(t.tilemapBytes.map((b) => WATER_DRAW_MASK_TABLE[b]));
        }
        row.strides.push(s);
      }
      pixels.push(row);
    }

    // A town's DFU stamp and flattening. setLocationTiles stamps a town's outline (TOWN-SHAPES); a `capital` stamps the
    // blocks' whole ground as DFU does, so it is read through one, and the rect is DFU's: the stamp's bounds and the
    // town type's clearance.
    const towns = [];
    for (const [region, type] of [['Daggerfall', 0], ['Wayrest', 2], ['Sentinel', 0]]) {
      const r = maps.getRegionIndex(region), table = maps.getRegion(r).mapTable;
      const loc = maps.getLocation(r, table.findIndex((e) => e.locationType === type));
      const name = loc.name;
      const { x: px, y: py } = mapPixelOf(loc);
      const stamp = new Uint8Array(128 * 128);
      const cap = setLocationTiles({ ...loc, capital: {} }, maps, blocks, stamp);
      const clear = loc.mapTableData.locationType === 0 ? 3 : 2;
      const raw = { xMin: cap.xMin, xMax: cap.xMax - 1, yMin: cap.yMin, yMax: cap.yMax - 1 };
      if (!(raw.xMin > 0 && raw.yMin > 0 && raw.xMax < 127 && raw.yMax < 127)) throw new Error(`${name}: its stamp reaches the pixel's edge`);
      const rect = { xMin: raw.xMin - clear, xMax: raw.xMax + clear, yMin: raw.yMin - clear, yMax: raw.yMax + clear };
      const samples = generateSamples(ground, px, py, HEIGHTMAP_DIMENSION, null, null);
      const [avg] = calcAvgMaxHeight(samples);
      const blended = Float32Array.from(samples);
      blendLocationTerrain(blended, avg, rect);
      const climate = climateAt(px, py), settings = getWorldClimateSettings(climate);
      const t = generatePixelTerrain({ woods: ground, px, py, tilemap: Uint8Array.from(stamp), locationRect: rect, hasLocation: true, climateType: settings.climateType });
      const flats = layoutNature(t.samples, t.tilemap, { mapPixelX: px, mapPixelY: py, rawWorldHeight: ground.getHeightMapValue(px, py), climateType: settings.climateType, locationRect: rect });
      towns.push({
        region: loc.regionIndex, location: loc.locationIndex, name, px, py, rect,
        stamp: fnv(stamp), avg, blended: fnv(blended),
        samples: fnv(t.samples), tilemap: fnv(t.tilemap), tilemapBytes: fnv(t.tilemapBytes), positions: fnv(t.positions), normals: fnv(t.normals),
        flats: flats.length, flatsHash: flatsHash(flats),
      });
    }

    // The streaming grid: the load list round a pixel past the Bay, nearest first, and after a step east.
    StreamingWorldState.frame = tamrielFrameInBay();
    const state = new StreamingWorldState(3);
    const first = state.init(-2, 250).map((p) => [p.px, p.py]);
    const step = state.update([TERRAIN_STEP, 0, 0]);
    StreamingWorldState.frame = null;
    const stream = {
      frame: tamrielFrameInBay(), init: first,
      step: { load: step.load.map((p) => [p.px, p.py]), unload: step.unload.map((p) => [p.px, p.py]), offset: step.offset, current: step.current },
    };
    return { water: { law: fnv(WATER_MASK_TABLE), drawn: fnv(WATER_DRAW_MASK_TABLE) }, fit, bake: { x0: b.x0, y0: b.y0, w: b.w, h: b.h }, pixels, towns, stream };
  } finally {
    setTamrielTrace(null);
    setTamrielFit(null);
    dropGroundCache();
  }
}

/** A step that crosses one pixel east (TERRAIN_SIZE is 819.2 m) from the pixel's corner. */
const TERRAIN_STEP = 819.2 * 1.5;

/** A location's map pixel, MapsFile's own law. */
const mapPixelOf = (loc) => longitudeLatitudeToMapPixel(loc.mapTableData.longitude, loc.mapTableData.latitude);
