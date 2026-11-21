// deepWatersHost.js's water-column queries (waterColumn, swimmableSeafloorY, rawWaterColumn) against the Rust
// (crates/dfo-rulesh deep_columns). The methods live in the host's closure (its bake, its geometry settings); the
// cases make the same calls in the same order over a made-up tile (whole arithmetic, so the Rust side builds the same
// one) and a made-up heightmap, tilemap and floor mesh.
const src = '../../../src/';
const { sampleMeshLocalY, TILE_WORLD_SIZE } = await import(`${src}world/deepWater/deepWaterFloor.js`);
const { DW_OCEAN_LOCAL_Y } = await import(`${src}world/deepWater/deepWatersPixel.js`);
const { isLocalPointWater } = await import(`${src}world/deepWater/deepWaterClassification.js`);
const { sampleDepthMeters } = await import(`${src}world/deepWater/deepBathymetry.js`);
const { rulesCases, mulberry32 } = await import('./cases.mjs');

const { add, write } = rulesCases();
// the made-up pixel: a heightmap low in its south, a tilemap with water in rows, a floor mesh with holes
const samples = Float32Array.from({ length: 129 * 129 }, (_, i) => Math.fround(((i * 37) % 101) / 101 * 0.02 + ((i / 129) | 0) / 129 * 0.01));
const tilemap = Uint8Array.from({ length: 128 * 128 }, (_, i) => ((i * 7) % 11 < 6 ? 0 : (i * 3) % 64));
const floor = { vertexLocalY: Float32Array.from({ length: 65 * 65 }, (_, i) => -10 - ((i * 13) % 29) * 1.5), floorQuadWater: Uint8Array.from({ length: 64 * 64 }, (_, i) => (i % 7 ? 1 : 0)) };
const tileOf = (k) => ({
  isOceanConnected: k !== 1, hasDistanceField: k !== 2,
  isCarvedWaterLocal: (lx, lz) => (Math.floor(lx / 7) + Math.floor(lz / 5)) % 4 !== 0,
  getNoiseWorldCoords: (lx, lz) => [lx * 1.5 + k * 819.2, lz * 1.25 - k * 409.6],
  getBlendedClimateBaseDepth: (lx, lz) => 40 + lx * 0.01 - lz * 0.002,
  getDistanceToEdgeMeters: (lx, lz) => lz * 0.3 + lx * 0.05,
});
// the host's three methods, verbatim but for `this.tileOf` and `geometry`
function swimmableSeafloorY(entry, tile, waterDepth, lx, lz, baseY = 0) {
  const s = entry?.deepWaters;
  if (!s || !tile || !tile.isOceanConnected || !tile.hasDistanceField) return null;
  const fx = lx / TILE_WORLD_SIZE, fz = lz / TILE_WORLD_SIZE;
  if (fx < 0 || fx > 1 || fz < 0 || fz > 1) return null;
  if (!isLocalPointWater({ samples: entry.samples, tilemap: entry.tilemap }, fx, fz)) return null;
  if (!tile.isCarvedWaterLocal(lx, lz)) return null;
  if (s.floor) {
    const y = sampleMeshLocalY(s.floor, lx, lz);
    return y == null ? null : baseY + y;
  }
  const [nx, nz] = tile.getNoiseWorldCoords(lx, lz);
  return baseY + DW_OCEAN_LOCAL_Y - sampleDepthMeters(nx, nz, tile.getBlendedClimateBaseDepth(lx, lz), tile.getDistanceToEdgeMeters(lx, lz), waterDepth);
}
function waterColumn(entry, tile, waterDepth, lx, lz, baseY = 0) {
  const seafloorY = swimmableSeafloorY(entry, tile, waterDepth, lx, lz, baseY);
  if (seafloorY == null) return null;
  const oceanY = baseY + DW_OCEAN_LOCAL_Y;
  const depth = oceanY - seafloorY;
  return depth > 0 ? { oceanY, seafloorY, depth } : null;
}
function rawWaterColumn(entry, tile, waterDepth, lx, lz, baseY = 0) {
  const s = entry?.deepWaters;
  if (!s || !tile || !tile.isOceanConnected || !tile.hasDistanceField) return null;
  const fx = lx / TILE_WORLD_SIZE, fz = lz / TILE_WORLD_SIZE;
  if (fx < 0 || fx > 1 || fz < 0 || fz > 1) return null;
  if (!isLocalPointWater({ samples: entry.samples, tilemap: entry.tilemap }, fx, fz)) return null;
  if (!tile.isCarvedWaterLocal(lx, lz)) return null;
  const oceanY = baseY + DW_OCEAN_LOCAL_Y;
  const [nx, nz] = tile.getNoiseWorldCoords(lx, lz);
  const seafloorY = baseY + DW_OCEAN_LOCAL_Y - sampleDepthMeters(nx, nz, tile.getBlendedClimateBaseDepth(lx, lz), tile.getDistanceToEdgeMeters(lx, lz), waterDepth);
  const mesh = s.floor ? sampleMeshLocalY(s.floor, lx, lz) : null;
  return { oceanY, seafloorY, renderedSeafloorY: mesh != null ? baseY + mesh : seafloorY, depth: oceanY - seafloorY };
}

const rng = mulberry32(31337);
for (let n = 0; n < 600; n++) {
  const k = n % 5; // 0, 3, 4 open tiles; 1 not ocean-connected; 2 no distance field
  const pixel = n % 11 === 10 ? 'none' : n % 3 === 0 ? 'floor' : n % 3 === 1 ? 'bare' : 'tilemap';
  const entry = pixel === 'none' ? {} : { deepWaters: pixel === 'floor' ? { floor } : {}, samples, tilemap: pixel === 'tilemap' ? tilemap : null };
  const tile = n % 13 === 12 ? null : tileOf(k);
  const lx = n % 17 === 0 ? -1 : rng() * 830, lz = n % 19 === 0 ? 820 : rng() * 819.2;
  const baseY = n % 2 ? 0 : rng() * 40 - 20;
  const wd = [200, 100, 350][n % 3];
  add('columns', [k, pixel, tile !== null, wd, lx, lz, baseY], {
    swim: swimmableSeafloorY(entry, tile, wd, lx, lz, baseY),
    water: waterColumn(entry, tile, wd, lx, lz, baseY),
    raw: rawWaterColumn(entry, tile, wd, lx, lz, baseY),
  });
}
console.log(`d_deep_columns: ${write('d_deep_columns.json')} cases`);
