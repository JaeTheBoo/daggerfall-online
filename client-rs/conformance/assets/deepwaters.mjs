// Deep Waters over the Bay as the JS builds it (src/world/deepWater): the distance bake's global half over all of
// WOODS.WLD (deepWatersBake.js buildGlobal, no location rects), then for a few pixels the bake's per-pixel planes and
// queries, the pixel's DeepWaterTileData, the seafloor's hole mask read through it (deepWaterFloor.js), the cap's
// decision and index cull (deepWaterCap.js) and the sea's surface mesh (deepWaterSurface.js). Also a location's
// pixel (a made-up rect, DFU's blend) and a scripted ripple field (water/waterRipples.js). Hashes are FNV over the
// arrays' bytes; crates/dfo-terrain/tests/deepwaters.rs matches them.
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { generatePixelTerrain } from '../../../src/world/terrain/terrainGen.js';
import {
  buildGlobal,
  DeepWatersBake,
  pixelWaterSampler,
  fineMaskBits,
  coarseCandidateBits,
} from '../../../src/world/deepWater/deepWatersBake.js';
import { DeepWaterTileData } from '../../../src/world/deepWater/deepWaterTileData.js';
import { computeHoleMask } from '../../../src/world/deepWater/deepWaterFloor.js';
import { capDecision, clippedTerrainIndices } from '../../../src/world/deepWater/deepWaterCap.js';
import { buildSurfaceMesh, shouldHaveSurface } from '../../../src/world/deepWater/deepWaterSurface.js';
import { createRipples } from '../../../src/world/water/waterRipples.js';
import { fnv, readArena2 } from './_util.mjs';

const SIZE = 819.2;
/** The stub climate map both sides read: mostly land climates, a scatter of ocean. */
export const stubClimate = (x, y) => ((x * 31 + y * 17) % 9 === 0 ? 223 : 224 + ((x + 2 * y) % 9));
/** A made-up location rect for the blend path. */
export const RECT = { xMin: 40, xMax: 88, yMin: 36, yMax: 92 };
export const PIXELS = [
  [659, 206], // coast, partly sea
  [647, 163],
  [849, 279],
  [205, 17], // an inland lake: fine water, no sea
  [500, 250], // open sea
  [0, 0], // the map's corner: clamps
  [207, 213], // land
];
const f64 = (v) => fnv(Float64Array.from(v));
const bools = (v) => fnv(Uint8Array.from(v, (b) => (b ? 1 : 0)));
const fracs = () => {
  const out = [];
  for (let i = 0; i <= 16; i++) for (let j = 0; j <= 16; j++) out.push([j / 16 - 0.03125, i / 16 + 0.01]);
  return out;
};
const locals = () => {
  const out = [];
  for (let i = 0; i <= 16; i++) for (let j = 0; j <= 16; j++) out.push([j * 53.3 - 30, i * 53.3 - 30]);
  return out;
};

function pixelCase(woods, bake, px, py) {
  // BAY-OWN: the global bake is the Bay frame's own 1000 x 500 array.
  const i = py * 1000 + px;
  const g = { cls: bake.classes[i], state: bake.state[i] };
  const t = generatePixelTerrain({ woods, px, py, stride: 1, tilemap: new Uint8Array(128 * 128), climateType: 300 });
  const mapData = { samples: t.samples, tilemap: t.tilemap };
  const climateIndex = g.cls === 2 || g.cls === 1 ? 223 : stubClimate(px, py);
  const tile = new DeepWaterTileData({ mapPixelX: px, mapPixelY: py, mapData, climateIndex, climateAt: stubClimate, bake });
  const F = fracs(),
    L = locals();
  const holes = computeHoleMask(mapData, tile, bake);
  const cap = capDecision(px, py, mapData, t.tilemapBytes, bake);
  const patched = cap.tilemap ?? t.tilemapBytes;
  const cull = [1, 4].flatMap((s) => [false, true].map((ring) => clippedTerrainIndices(patched, s, ring)));
  const surface = buildSurfaceMesh({ mapPixelX: px, mapPixelY: py, mapData, tilemapBytes: t.tilemapBytes, tile, bake });
  return {
    px,
    py,
    ...g,
    samples: fnv(t.samples),
    tilemap: fnv(t.tilemap),
    tilemapBytes: fnv(t.tilemapBytes),
    sea: bake.seaBits(px, py) ? fnv(bake.seaBits(px, py)) : null,
    fine: fnv(bake.fineBits(px, py)),
    full: fnv(bake.fullBits(px, py)),
    dist: fnv(bake._plane('dist', px, py)),
    edge: fnv(bake._plane('edge', px, py)),
    distM: f64(F.map(([x, z]) => bake.sampleDistanceMeters(px, py, x, z))),
    edgeM: f64(F.map(([x, z]) => bake.sampleEdgeDistanceMeters(px, py, x, z))),
    isWater: bools(F.map(([x, z]) => bake.isWaterAt(px, py, x, z))),
    carved: bools(F.map(([x, z]) => bake.isCarvedWater(px, py, x, z))),
    has: [
      bake.mapPixelHasWaterCells(px, py),
      bake.mapPixelHasLandCells(px, py),
      bake.mapPixelHasFineWaterCells(px, py),
      bake.mapPixelOrCardinalNeighborHasWaterCells(px, py),
    ],
    tile: {
      climateIndex,
      biome: tile.biomeClimateIndex,
      ocean: tile.isOceanConnected,
      fallback: tile.usesLocalWaterFallback,
      edgeDist: f64(L.map(([x, z]) => tile.getDistanceToEdgeMeters(x, z))),
      climate: f64(L.flatMap(([x, z]) => {
        const c = tile.getBlendedClimate(x, z);
        return [c.baseDepth, c.band];
      })),
      noise: f64(L.flatMap(([x, z]) => tile.getNoiseWorldCoords(x, z))),
      carvedLocal: bools(L.map(([x, z]) => tile.isCarvedWaterLocal(x, z))),
      baked: bools(L.map(([x, z]) => tile.isBakedWater(x, z))),
    },
    holes: holes ? { holes: fnv(holes.holes), any: holes.anyHoles ?? holes.any ?? null } : null,
    cap: { hide: cap.hide, tilemap: cap.tilemap ? fnv(cap.tilemap) : null },
    cull: cull.map((c) => (c ? fnv(c) : null)),
    surface: {
      should: shouldHaveSurface(px, py, mapData, bake),
      mesh: surface
        ? {
            positions: fnv(surface.positions),
            uvs: fnv(surface.uvs),
            indices: fnv(surface.indices),
            cells: surface.cells ? fnv(surface.cells) : null,
            quads: surface.indices.length / 6,
          }
        : null,
    },
  };
}

function rippleScript() {
  const r = createRipples();
  const frames = [];
  const push = () => frames.push([fnv(r.bytes), r.version(), r.asleep(), r.packed[0], r.packed[1], fnv(Float64Array.of(r.heightAt(3.2, -4.1)))]);
  r.recenter(3.1, -4.2);
  r.disturb(3.1, -4.2, 0.08, 1.0);
  r.disturb(4.6, -3.9, 0.05, 0.7);
  push();
  for (let k = 0; k < 6; k++) {
    r.step(1 / 30 + k * 0.004);
    push();
  }
  r.recenter(7.9, -1.3); // slides the field, a wake left where it was
  r.step(0.07);
  push();
  r.disturb(8.2, -1.0, 0.1, 0.4);
  r.step(0.5); // a stall: four steps at most
  push();
  for (let k = 0; k < 400; k++) r.step(0.1);
  push();
  return frames;
}

export default async function (arena2) {
  const woods = new WoodsFile();
  if (!woods.load(readArena2(arena2, 'WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const global = buildGlobal(woods);
  const bake = new DeepWatersBake({ woods, global });
  const pixels = PIXELS.map(([x, y]) => pixelCase(woods, bake, x, y));
  // A location's pixel: the whole pixel sampled and blended to the rect.
  const s = pixelWaterSampler(woods, 659, 206, RECT, null);
  return {
    global: {
      state: fnv(global.state),
      classes: fnv(global.classes),
      partialIndex: fnv(global.partialIndex),
      partialBits: fnv(global.partialBits),
      stats: global.stats,
    },
    pixels,
    location: { fine: fnv(fineMaskBits(s)), coarse: fnv(coarseCandidateBits(s)) },
    ripples: rippleScript(),
  };
}
