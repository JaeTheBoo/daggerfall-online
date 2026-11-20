// Roads and the Bay's repairs as the JS builds them: Basic Roads' network (roadsProducer.js loadModRoads, waterOffPaths)
// painted into a pixel's tiles by terrainGen.js generatePixelTerrain (roadPainter.js paintRoads, smoothRoadHeights,
// roadDry.js dryRoadHeights), with and without a town's DFU rect, on the Bay and just past it; towns on their own
// outlines (TOWN-SHAPES: the stamp, the ground mask, the road ring, the blend and the nature round it); and the world host's two
// repairs (terrainHelper.js dilateCoastalClimate, smoothLocationNeighbourhood); and the puddle records' water masks the
// water pass cuts its sheet by (puddleMask.js markPuddleWater); and the Eltheric Ocean's ground (ethericSea.js etherWoods). Fixtures hold FNV-1a hashes only.
import { readFileSync } from 'node:fs';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { MapsFile, getWorldClimateSettings, longitudeLatitudeToMapPixel } from '../../../src/formats/mapsFile.js';
import { BlocksFile } from '../../../src/formats/blocksFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { preloadTamrielTrace } from '../../../src/ui/tamrielTrace.js';
import { fitBayToPicture, setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { isWaterPixel } from '../../../src/ui/overworldModel.js';
import { groundWoods, groundClimateIndex, dropGroundCache } from '../../../src/world/tamriel/tamrielGround.js';
import { generatePixelTerrain } from '../../../src/world/terrain/terrainGen.js';
import { setLocationTiles } from '../../../src/world/terrain/terrainTiles.js';
import { layoutNature } from '../../../src/world/terrain/terrainNature.js';
import { waterOffPaths, MOD_ROADS } from '../../../src/world/roadsProducer.js';
import { dilateCoastalClimate, smoothLocationNeighbourhood } from '../../../src/world/terrain/terrainHelper.js';
import { buildMapDict } from '../../../src/systems/map/mapDirectory.js';
import { TextureFile } from '../../../src/formats/textureFile.js';
import { markPuddleWater, PUDDLE_RECORDS } from '../../../src/world/puddleMask.js';
import { etherWoods, etherClimateIndex, isleOfCell, veilhaven, ETHER_BOX, ETHER_MARGIN } from '../../../src/world/ethericSea.js';
import { fnv, readArena2 } from './_util.mjs';

const W = 1000, H = 500;

/** Basic Roads' four arrays off the repo's vendor folder, as loadModRoads hands them on. */
function modRoads() {
  const read = (u) => new Uint8Array(readFileSync(new URL(u)));
  return waterOffPaths({ roads: read(MOD_ROADS.roads), tracks: read(MOD_ROADS.tracks), rivers: read(MOD_ROADS.rivers), streams: read(MOD_ROADS.streams) });
}

/** Pixels that exercise the painter, the first of each kind in scan order (deterministic). */
function picks(net, land) {
  const D = (b) => (b & 0x55) !== 0;   // a diagonal bit
  const want = {
    'road cardinal': (i) => net.roads[i] && !D(net.roads[i]) && !net.tracks[i],
    'road diagonal': (i) => D(net.roads[i]),
    'road elbow': (i) => (net.roads[i] & 0xaa) === 0xa0 || (net.roads[i] & 0xaa) === 0x0a,
    'track only': (i) => !net.roads[i] && net.tracks[i] && !net.rivers[i] && !net.streams[i],
    'track diagonal': (i) => !net.roads[i] && D(net.tracks[i]),
    'river and stream': (i) => net.rivers[i] && net.streams[i],
    'river diagonal': (i) => D(net.rivers[i]) && net.streams[i],
    'stream only': (i) => !net.roads[i] && !net.tracks[i] && !net.rivers[i] && net.streams[i],
    'corner only': (i) => {
      const x = i % W;
      return !net.roads[i] && !net.tracks[i] && x > 0 && x < W - 1 && ((net.roads[i + 1] & 0x5) || (net.roads[i - 1] & 0x50));
    },
  };
  const out = [];
  for (const [name, ok] of Object.entries(want)) {
    for (let i = W * 2; i < W * (H - 2); i += 7) {
      if (land(i % W, Math.floor(i / W)) && ok(i)) { out.push({ name, px: i % W, py: Math.floor(i / W) }); break; }
    }
  }
  // a road crossing the Bay's west and east edges, and the first pixel past each
  for (const x of [0, W - 1]) {
    for (let y = 2; y < H - 2; y++) {
      if (net.roads[y * W + x]) { out.push({ name: `edge ${x}`, px: x, py: y }, { name: `past ${x}`, px: x === 0 ? -1 : W, py: y }); break; }
    }
  }
  return out;
}

export default async function (arena2) {
  const bytes = (n) => readArena2(arena2, n);
  const bay = new WoodsFile();
  if (!bay.load(bytes('WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const blocks = new BlocksFile();
  if (!blocks.load(bytes('BLOCKS.BSA'))) throw new Error('BLOCKS.BSA did not load');
  const net = modRoads();
  const pal = new DFPalette();
  pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const fitAt = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), bay.getHeightMapValue(x, y)), trace });
  setTamrielTrace(trace);
  setTamrielFit({ ox: fitAt.ox * fitAt.ppu, oy: fitAt.oy * fitAt.ppu, ppu: fitAt.ppu });
  try {
    const ground = groundWoods(bay);
    const climateAt = groundClimateIndex(maps.getClimateIndex.bind(maps));
    const hashes = (t) => ({ samples: fnv(t.samples), tilemap: fnv(t.tilemap), tilemapBytes: fnv(t.tilemapBytes), paths: fnv(t.paths) });
    const pixels = [];
    for (const p of picks(net, (x, y) => bay.getHeightMapValue(x, y) > 8)) {
      const climateType = getWorldClimateSettings(climateAt(p.px, p.py)).climateType;
      const row = { ...p, runs: [] };
      for (const [water, smooth] of [[true, true], [false, false]]) {
        const t = generatePixelTerrain({ woods: ground, px: p.px, py: p.py, tilemap: new Uint8Array(128 * 128), climateType, roads: { ...net, water, smooth } });
        row.runs.push({ water, smooth, ...hashes(t) });
      }
      pixels.push(row);
    }

    // towns a road reaches, under DFU's rect (a `capital` stamps the blocks' whole ground, as world.mjs reads it)
    const towns = [];
    for (let r = 0; r < maps.regionCount && towns.length < 3; r++) {
      const table = maps.getRegion(r).mapTable ?? [];
      for (let l = 0; l < table.length && towns.length < 3; l++) {
        if (table[l].locationType !== 0 && table[l].locationType !== 2) continue;
        const { x: px, y: py } = longitudeLatitudeToMapPixel(table[l].longitude, table[l].latitude);
        if (!net.roads[py * W + px]) continue;
        const loc = maps.getLocation(r, l);
        const stamp = new Uint8Array(128 * 128);
        const cap = setLocationTiles({ ...loc, capital: {} }, maps, blocks, stamp);
        const raw = { xMin: cap.xMin, xMax: cap.xMax - 1, yMin: cap.yMin, yMax: cap.yMax - 1 };
        if (!(raw.xMin > 0 && raw.yMin > 0 && raw.xMax < 127 && raw.yMax < 127)) continue;
        const clear = loc.mapTableData.locationType === 0 ? 3 : 2;
        const rect = { xMin: raw.xMin - clear, xMax: raw.xMax + clear, yMin: raw.yMin - clear, yMax: raw.yMax + clear };
        const climateType = getWorldClimateSettings(climateAt(px, py)).climateType;
        const t = generatePixelTerrain({ woods: ground, px, py, tilemap: Uint8Array.from(stamp), locationRect: rect, hasLocation: true, climateType, roads: { ...net, water: true, smooth: true } });
        towns.push({ region: r, location: l, name: loc.name, px, py, rect, ...hashes(t) });
      }
    }

    // towns on their own outlines (setLocationTiles as the world reads it): a city, a coast town, a hamlet, a village
    const shaped = [];
    const flatsHash = (flats) => fnv(Float64Array.from(flats.flatMap((f) => [f.record, f.x, f.y, f.z])));
    const named = [['Daggerfall', 'Daggerfall'], ['Wayrest', 'Wayrest'], ['Sentinel', null], ['Betony', null]];
    for (const [region, want] of named) {
      const r = maps.getRegionIndex(region), table = maps.getRegion(r).mapTable, names = maps.getRegion(r).mapNames;
      const picks = want ? [names.indexOf(want)] : [table.findIndex((e) => e.locationType === 2), table.findIndex((e) => e.locationType === 3)];
      for (const l of picks.filter((i) => i >= 0)) {
        const loc = maps.getLocation(r, l);
        const { x: px, y: py } = longitudeLatitudeToMapPixel(table[l].longitude, table[l].latitude);
        const stamp = new Uint8Array(128 * 128);
        const rect = setLocationTiles(loc, maps, blocks, stamp);
        if (!rect.shape) throw new Error(`${loc.name}: no outline`);
        const climateType = getWorldClimateSettings(climateAt(px, py)).climateType;
        const t = generatePixelTerrain({ woods: ground, px, py, tilemap: Uint8Array.from(stamp), locationRect: rect, hasLocation: true, climateType, roads: { ...net, water: true, smooth: true } });
        const flats = layoutNature(t.samples, t.tilemap, { mapPixelX: px, mapPixelY: py, rawWorldHeight: ground.getHeightMapValue(px, py), climateType, locationRect: rect });
        shaped.push({
          region: r, location: l, name: loc.name, px, py, rect: { xMin: rect.xMin, xMax: rect.xMax, yMin: rect.yMin, yMax: rect.yMax },
          shape: fnv(rect.shape), stamp: fnv(stamp), mask: fnv(t.townGround), ...hashes(t), flats: flats.length, flatsHash: flatsHash(flats),
        });
      }
    }

    // the Eltheric Ocean's ground composed over the continent's, as the world host composes it
    const sea = etherWoods(ground), seaClimate = etherClimateIndex(climateAt);
    const area = (x0, y0, n) => {
      const h = new Uint8Array(n * n), c = new Uint8Array(n * n), l = new Uint8Array(n * n * 25);
      for (let j = 0; j < n; j++) for (let i = 0; i < n; i++) {
        h[j * n + i] = sea.getHeightMapValue(x0 + i, y0 + j);
        c[j * n + i] = seaClimate(x0 + i, y0 + j);
        const m = sea.getLargeMapData(x0 + i, y0 + j);
        for (let a = 0; a < 5; a++) for (let b = 0; b < 5; b++) l[(j * n + i) * 25 + a * 5 + b] = m[a][b];
      }
      return { x0, y0, n, heights: fnv(h), climates: fnv(c), large: fnv(l) };
    };
    const etherAreas = [area(ETHER_BOX.x0 - ETHER_MARGIN - 8, ETHER_BOX.y0 + 2000, 160), area(7900, -5300, 160), area(3000, -3000, 120)];
    let wild = null;
    for (let cy = 5; cy < 400 && !wild; cy++) for (let cx = 5; cx < 400 && !wild; cx++) { const i = isleOfCell(cx, cy); if (i?.kind === 'wild' && i.peak > 25) wild = i; }
    const haven = veilhaven();
    const etherPixels = [];
    for (const [name, px, py] of [['haven', haven.px, haven.py], ['wild isle', wild.px, wild.py], ['open sea', 4000, -5000], ['law margin', ETHER_BOX.x0 - 3, -4000]]) {
      const climate = seaClimate(px, py);
      const t = generatePixelTerrain({ woods: sea, px, py, tilemap: new Uint8Array(128 * 128), climateType: getWorldClimateSettings(climate).climateType });
      etherPixels.push({ name, px, py, climate, height: sea.getHeightMapValue(px, py), samples: fnv(t.samples), tilemap: fnv(t.tilemap), tilemapBytes: fnv(t.tilemapBytes) });
    }

    // the world host's repairs, on fresh readers
    const dilated = maps.climatePak;
    const changed = dilateCoastalClimate(maps, 2);
    const woods = new WoodsFile();
    woods.load(bytes('WOODS.WLD'));
    const smoothed = smoothLocationNeighbourhood(buildMapDict(maps), woods);
    const repairs = { changed, climate: fnv(dilated.buffer), smoothed, heights: fnv(woods.heightMapBuffer) };

    // each puddle record's mask in four climates' ground sets, as exterior.js hands the classic layers to markPuddleWater
    const puddles = [];
    for (const archive of [2, 102, 302, 402]) {
      const name = `TEXTURE.${String(archive).padStart(3, '0')}`;
      const tex = new TextureFile();
      if (!tex.load(bytes(name), name, pal)) throw new Error(`${name} did not load`);
      const classic = [];
      for (let r = 0; r < tex.recordCount; r++) classic.push(tex.getColor32(tex.getDFBitmap(r, 0), 0));
      const marked = markPuddleWater(classic);
      const alpha = (l) => Uint8Array.from({ length: l.width * l.height }, (_, i) => l.colors[i * 4 + 3]);
      puddles.push({ archive, records: PUDDLE_RECORDS.map((r) => ({ record: r, size: marked[r].width, alpha: fnv(alpha(marked[r])) })) });
    }

    return { ether: { areas: etherAreas, pixels: etherPixels }, shaped, puddles, net: { roads: fnv(net.roads), tracks: fnv(net.tracks), rivers: fnv(net.rivers), streams: fnv(net.streams) }, pixels, towns, repairs };
  } finally {
    setTamrielTrace(null);
    setTamrielFit(null);
    dropGroundCache();
  }
}
