// The exterior ground of one world map pixel, as src/world/terrain/terrainGen.js generatePixelTerrain builds it with
// no location, roads, landforms or nature options (the Bay's WOODS.WLD read as WoodsFile reads it, clamped past its
// edges): FNV-1a of the samples, the raw and converted tilemaps, the grid's positions and normals, and the shared
// indices (terrainSurface.js buildTerrainIndices). Pixels inside the Bay and past each side of it, at stride 1 and at
// the far ring's stride 4.
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { generatePixelTerrain } from '../../../src/world/terrain/terrainGen.js';
import { buildTerrainIndices } from '../../../src/world/terrain/terrainSurface.js';
import { fnv, readArena2 } from './_util.mjs';

// [px, py]: Bay pixels (inland hills, a coast, open sea), then past its west, east, north and south edges.
export const PIXELS = [
  [207, 213],
  [110, 160],
  [659, 206],
  [20, 450],
  [-30, 100],
  [1100, -40],
  [600, -12],
  [480, 530],
];

export default function (arena2) {
  const woods = new WoodsFile();
  if (!woods.load(readArena2(arena2, 'WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const pixels = [];
  for (const [px, py] of PIXELS) {
    for (const stride of [1, 4]) {
      const t = generatePixelTerrain({ woods, px, py, stride, tilemap: new Uint8Array(128 * 128), climateType: 300 });
      pixels.push({
        px,
        py,
        stride,
        samples: fnv(t.samples),
        tilemap: fnv(t.tilemap),
        tilemapBytes: fnv(t.tilemapBytes),
        vertices: t.positions.length / 3,
        positions: fnv(t.positions),
        normals: fnv(t.normals),
      });
    }
  }
  const indices = [1, 2, 4, 8].map((stride) => ({ stride, count: buildTerrainIndices(stride).length, hash: fnv(buildTerrainIndices(stride)) }));
  return { pixels, indices };
}
