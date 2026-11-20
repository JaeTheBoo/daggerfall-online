// Skyrim's plants as the JS stands them (src/world/tamriel/skyrimFloraMesh.js standSkyrimFlora, over skyrimFlora.js's
// catalogue): made-up plants, hosts and landmark floats (the Rust test's same) at two pixels, the mesh caught at its
// door and hashed; and the catalogue's picks and hanging records.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const fm = await import('../../../src/world/tamriel/skyrimFloraMesh.js');
const fl = await import('../../../src/world/tamriel/skyrimFlora.js');

export const plants = () => [
  { record: 0, centers: [[10.5, 3.2, 40.25], [200.75, 8, 13.5], [611.1, -2.5, 777.7]], size: { w: 0.9, h: 0.7 } },
  { record: 22, centers: [[55, 1, 66], [56.3, 1.2, 66.8]], size: { w: 0.5, h: 0.45 } },
];
export const hosts = () =>
  Array.from({ length: 40 }, (_, i) => ({ c: [i * 19.7 + 3, 10 + (i % 5), 800 - i * 17.3], h: 2 + (i % 7) * 1.5, tree: i % 3 !== 0 }));
/** Landmark floats: x, y, z, yaw, scale, kind, variant, look - spires, groves and a parasol among them. */
export const props = () =>
  Float32Array.from(
    Array.from({ length: 24 }, (_, i) => [i * 31.1 + 5, 20 + i, 700 - i * 25.5, i * 0.3, 0.4 + (i % 4) * 0.35, i % 6, i % 3, 0]).flat(),
  );

export default async function () {
  const cases = [];
  for (const [px, py] of [
    [210, 120],
    [-1133, -402],
  ]) {
    let mesh = null;
    const n = fm.standSkyrimFlora(plants(), hosts(), props(), px, py, { addStatic: (m) => (mesh = m), unionBox: () => {} });
    cases.push({
      px,
      py,
      n,
      positions: fnv(mesh.positions),
      normals: fnv(mesh.normals),
      uvs: fnv(mesh.uvs),
      indices: fnv(mesh.indices),
      subMeshes: mesh.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
    });
  }
  return {
    cases,
    none: fm.standSkyrimFlora([], [], null, 0, 0, { addStatic: () => {}, unionBox: () => {} }),
    hanging: fl.SKYRIM_HANGING_RECORDS,
    picks: ['pinewood', 'reach', 'frozenCoast', 'tundra'].map((z) => fl.skyrimCoverPicks(z, 3)),
    paths: fl.SKYRIM_FLORA_PATHS,
    rocks: [510, 511, 504].flatMap((a) => [1, 2, 6, 17, 18, 27, 30].map((r) => fm.isSkyrimMossRock(a, r))),
  };
}
