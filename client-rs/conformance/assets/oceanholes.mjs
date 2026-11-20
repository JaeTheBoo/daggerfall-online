// The ocean holes' drawing half (dfo_terrain::ocean_holes) against src/world/oceanHoles.js: the pit hash and
// placement over Bay and Tamriel pixels, the floor's fall on a made floor mesh (flattened and not), the opening's
// height, the flooded level, the placed bounds, the disc and the miasma puff. Procedural: reads no ARENA2 bytes.
// Matched by crates/dfo-terrain/tests/oceanholes.rs.
import './_worldpins.mjs';
import { f64s } from './_mesh.mjs';
import { fnv } from './_util.mjs';

const PIXELS = [];
for (let y = -40; y < 1400; y += 37) for (let x = -60; x < 2200; x += 53) PIXELS.push([x, y]);

/** A 65 x 65 floor 4096 m square, bumpy, then a ring of wall vertices. */
function floorMesh(bump) {
  const p = [];
  for (let z = 0; z < 65; z++)
    for (let x = 0; x < 65; x++) {
      const wx = x * 64,
        wz = z * 64;
      p.push(wx, -80 + bump * Math.sin(wx * 0.01) * Math.cos(wz * 0.013), wz);
    }
  for (let i = 0; i < 40; i++) p.push(i * 100, -300, 4096);
  return p;
}

export default async function () {
  const H = await import('../../../src/world/oceanHoles.js');
  const hashes = f64s(PIXELS.flatMap(([x, y]) => [H.stableHash(x, y, 0), H.stableHash(x, y, 1094867283), H.stableHash(x, y, 0xdeadbeef)]));
  const pits = PIXELS.map(([x, y]) => [0, 0.25, 0.5, 1, 1.5, NaN].map((r) => (H.isPitPixel(x, y, r) ? 1 : 0)).join('')).join(',');
  const places = f64s(PIXELS.flatMap(([x, y]) => [H.placementFraction(x, y, 0), H.placementFraction(x, y, 0x41424344)]));
  const depths = f64s(Array.from({ length: 300 }, (_, i) => [H.getFloorPitDepth(i * 0.17, 1), H.getFloorPitDepth(i * 0.31, 2.5)]).flat());
  const spots = [
    { fractionX: 0.4, fractionZ: 0.55, sizeX: 4096, sizeZ: 4096, scale: 1, allowFlatten: true, bump: 30 },
    { fractionX: 0.4, fractionZ: 0.55, sizeX: 4096, sizeZ: 4096, scale: 1, allowFlatten: false, bump: 30 },
    { fractionX: 0.3, fractionZ: 0.7, sizeX: 4096, sizeZ: 4096, scale: 3, allowFlatten: true, bump: 2 },
    { fractionX: 0.02, fractionZ: 0.5, sizeX: 4096, sizeZ: 4096, scale: 2, allowFlatten: true, bump: 40 },
  ];
  const deform = spots.map(({ bump, ...o }) => {
    const r = H.deformSeafloorVertices(floorMesh(bump), o);
    const grid = new Array(65 * 65).fill(0);
    H.heightGridFromPositions(r.positions, grid);
    return [f64s(r.positions), r.flattened, f64s(grid)];
  });
  const floorAt = (x, z) => (x > 1000 ? -60 - 0.01 * x + 0.02 * z : x > 500 ? 40 : null);
  const openings = f64s(
    [
      [900, 300, 0, -70, 1],
      [1005, 1000, 0, -90, 1],
      [480, 0, -2, -50, 2],
      [2000, 1500, 0, -2000, 0.5],
    ].map(([x, z, s, f, k]) => H.findPitOpeningY(floorAt, x, z, s, f, k)),
  );
  const levels = f64s(
    [
      [0, -Infinity, 0],
      [-12.3, 4.1, -50],
      [3.0125, 1, 0],
      [-100, -90, 900],
      [0, 0, -2000],
      [0.0125, -10, 0],
    ].map(([a, b, c]) => H.abyssWaterLevel(a, b, c)),
  );
  const m = [0.9, 0.1, 0, 0, -0.1, 0.9, 0.2, 0, 0, -0.3, 1.1, 0, 5, 7, -3, 1];
  const tops = f64s([H.boundsTopY(floorMesh(10), m), H.boundsTopY([], m), H.boundsTopY([1, 2, 3, -1, 5, 0.5], m)]);
  const disc = H.createDiscMesh();
  const tex = H.createMiasmaTexture();
  const colours = f64s(
    [-0.2, 0, 0.25, 0.5, 0.51, 0.8, 1, 2].flatMap((s) =>
      H.getMidpointColor(s, [0, 0, 0, 1], H.ABYSS_FOG_COLOR, [0.3, 0.6, 0.9, 0.5]),
    ),
  );
  const sliders = f64s([-1, 0, 0.3, 0.5, 1, 7, NaN].map((v) => H.getScaledSliderValue(v, 0.25)));
  return {
    hashes,
    pits: fnv(new TextEncoder().encode(pits)),
    places,
    depths,
    deform,
    openings,
    levels,
    tops,
    disc: [fnv(disc.positions), fnv(disc.normals), fnv(disc.indices)],
    tex: fnv(tex.pixels),
    colours,
    sliders,
    surface: f64s([H.oceanSurfaceWorldY(12.3, 0.4), H.ENTRANCE_HALF_HEIGHT]),
  };
}
