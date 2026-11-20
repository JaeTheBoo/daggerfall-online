// Deep Waters' seafloor as the JS builds it over one pixel (src/world/deepWater/deepWaterFloor.js computeHoleMask,
// buildFloorMesh and the floor's height probes, over deepBathymetry.js sampleDepthMeters and
// deepWaterClassification.js), on real ground inside and past the Bay and on two open-sea grids. The pixel's
// DeepWaterTileData and the bake are a stub of plain laws (`stubTile`), the Rust test's same: the distance field and
// the global bake are not this part's. Also a sweep of sampleDepthMeters.
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { generatePixelTerrain } from '../../../src/world/terrain/terrainGen.js';
import {
  computeHoleMask,
  buildFloorMesh,
  sampleMeshLocalY,
  sampleMeshLocalYAndSlope,
  carvedFloorLocalY,
} from '../../../src/world/deepWater/deepWaterFloor.js';
import { sampleDepthMeters, climateBaseDepth, climateBandSignal } from '../../../src/world/deepWater/deepBathymetry.js';
import { DW_OCEAN_LOCAL_Y, DW_TERRAIN_HEIGHT } from '../../../src/world/deepWater/deepWatersPixel.js';
import { MapsFile } from '../../../src/formats/mapsFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { preloadTamrielTrace } from '../../../src/ui/tamrielTrace.js';
import { fitBayToPicture, setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { isWaterPixel } from '../../../src/ui/overworldModel.js';
import { groundWoods, dropGroundCache } from '../../../src/world/tamriel/tamrielGround.js';
import { fnv, readArena2 } from './_util.mjs';

const SIZE = 819.2;
/** The stub tile: a coast 120 m round (100, 50), a climate base rising east, the carve and the bake by fractions. */
export function stubTile(px, py, fallback) {
  return {
    mapPixelX: px,
    mapPixelY: py,
    usesLocalWaterFallback: fallback,
    getDistanceToEdgeMeters: (lx, lz) => Math.max(0, Math.sqrt((lx - 100) * (lx - 100) + (lz - 50) * (lz - 50)) - 120),
    getBlendedClimate: (lx) => ({ baseDepth: climateBaseDepth(231) + lx * 0.01, band: climateBandSignal(231) }),
    getNoiseWorldCoords: (lx, lz) => [px * SIZE + lx, lz - py * SIZE],
    isCarvedWater: (x, y, fx, fz) => fx + fz > 0.3,
    isCarvedWaterLocal: (lx, lz) => lx > 0 && lz > 0 && lx < SIZE && lz < SIZE && (lx + lz) / SIZE > 0.3,
  };
}
export const stubBake = { isWaterAt: (x, y, fx, fz) => fz < 0.8 };
/** Past the pixel's edge, a streamed neighbour 33.5 m up; nothing inside it. */
export const stubNearby = (lx, lz) => (lx < 0 || lz < 0 || lx > SIZE || lz > SIZE ? 33.5 : null);

const probes = () => {
  const out = [];
  for (let i = 0; i <= 12; i++) for (let j = 0; j <= 12; j++) out.push([j * 68.4 - 2, i * 68.4 - 2]);
  return out;
};
const f64 = (v) => fnv(Float64Array.from(v));

function floorCase(name, px, py, samples, tilemap, fallback, waterDepth, nearby) {
  const mapData = { samples, tilemap };
  const tile = stubTile(px, py, fallback);
  const mask = computeHoleMask(mapData, tile, stubBake);
  const row = { name, px, py, fallback, waterDepth, nearby: !!nearby, samples: fnv(samples), tilemap: fnv(tilemap) };
  if (!mask) return { ...row, mask: null };
  const floor = buildFloorMesh({
    mapData,
    tile,
    holes: mask.holes,
    oceanLocalY: DW_OCEAN_LOCAL_Y,
    terrainHeight: DW_TERRAIN_HEIGHT,
    waterDepth,
    nearbyLocalY: nearby ?? undefined,
  });
  const dw = { holes: mask.holes, floor };
  const ys = [],
    slopes = [],
    carved = [];
  for (const [x, z] of probes()) {
    ys.push(sampleMeshLocalY(floor, x, z) ?? NaN);
    const s = sampleMeshLocalYAndSlope(floor, x, z);
    slopes.push(s ? s.localY : NaN, s ? s.slopeDegrees : NaN);
    carved.push(carvedFloorLocalY(dw, x, z) ?? NaN);
  }
  return {
    ...row,
    holes: fnv(mask.holes),
    carvedCells: mask.holes.reduce((n, h) => n + (h ? 0 : 1), 0),
    floor: {
      vertexCount: floor.positions.length / 3,
      positions: fnv(floor.positions),
      colors: fnv(floor.colors),
      uvs: fnv(floor.uvs),
      indexCount: floor.indices.length,
      indices: fnv(floor.indices),
      floorGridIndexCount: floor.floorGridIndexCount,
      vertexLocalY: fnv(floor.vertexLocalY),
      floorQuadWater: fnv(floor.floorQuadWater),
    },
    probes: { ys: f64(ys), slopes: f64(slopes), carved: f64(carved) },
  };
}

function realCase(name, woods, px, py, fallback, waterDepth, nearby) {
  const t = generatePixelTerrain({ woods, px, py, stride: 4, tilemap: new Uint8Array(128 * 128), climateType: 300 });
  return floorCase(name, px, py, t.samples, t.tilemap, fallback, waterDepth, nearby);
}

export default async function (arena2) {
  const bytes = (n) => readArena2(arena2, n);
  const woods = new WoodsFile();
  if (!woods.load(bytes('WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const sea = new Float32Array(129 * 129),
    seaTiles = new Uint8Array(128 * 128);
  // a made-up coast: heights falling east to west across the sea line, tiles mixing DFU's 0xFF, water and land
  const ramp = Float32Array.from({ length: 129 * 129 }, (_, k) => ((k % 129) / 128) * 0.04);
  const mixed = Uint8Array.from({ length: 128 * 128 }, (_, k) => (k % 7 === 0 ? 0xff : k % 5 === 0 ? 5 : k % 3 === 0 ? 2 : 0));
  const cases = [
    floorCase('rampMixed', 310, 405, ramp, mixed, true, 30, stubNearby),
    realCase('bayCoast', woods, 659, 206, false, null, stubNearby),
    realCase('bayCoastFallback', woods, 659, 206, true, 60, null),
    realCase('bayInland', woods, 207, 213, false, null, null),
    floorCase('openSea', 300, 400, sea, seaTiles, false, null, stubNearby),
    floorCase('openSeaFallback', 300, 400, sea, seaTiles, true, 120, null),
  ];
  const pal = new DFPalette();
  pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const fitAt = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), woods.getHeightMapValue(x, y)), trace });
  setTamrielTrace(trace);
  setTamrielFit({ ox: fitAt.ox * fitAt.ppu, oy: fitAt.oy * fitAt.ppu, ppu: fitAt.ppu });
  const past = [];
  try {
    const ground = groundWoods(woods);
    past.push(realCase('pastBayCoast', ground, 1335, -412, false, null, stubNearby));
  } finally {
    setTamrielTrace(null);
    setTamrielFit(null);
    dropGroundCache();
  }
  const depths = [];
  for (const d of [0, 30, 128, 200, 400, 1600, 1900, 2800, 5000])
    for (const wd of [null, 1, 60, 250])
      for (const base of [28, 165, 210])
        for (let k = 0; k < 6; k++) depths.push(sampleDepthMeters(-3000 + k * 1777.7, 2500 - k * 931.3, base, d, wd));
  return { oceanLocalY: f64([DW_OCEAN_LOCAL_Y, DW_TERRAIN_HEIGHT]), cases, past, depths: { count: depths.length, hash: f64(depths) } };
}
