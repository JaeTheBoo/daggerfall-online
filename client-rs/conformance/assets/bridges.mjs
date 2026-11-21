// Bridges as the JS builds them (src/world/road/bridgeModels.js buildBridgeMesh on src/world/road/roadBridges.js
// bridgeShape): a road's stone bridge and a track's timber one over made-up crossings - square and skew, narrow and
// wide - in their pixel's frame. Procedural: no ARENA2 bytes are read. Recorded: each crossing (the Rust side's input),
// its mesh's array hashes, sub-meshes, box and openings; dfo_scene::bridge matches them (crates/dfo-scene/tests/bridges.rs).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const M = await import('../../../src/world/road/bridgeModels.js');
const RB = await import('../../../src/world/road/roadBridges.js');

const CROSSINGS = [
  { kind: 'road', x: 1000.4, y: 1500.6, ux: 1, uy: 0, sin: 1, width: 30, level: 12.5 },
  { kind: 'road', x: 1000.2, y: 1500.3, ux: 0.6, uy: -0.8, sin: 0.5, width: 64, level: -3 },
  { kind: 'road', x: 33.7, y: 801.1, ux: -0.28, uy: 0.96, sin: 0.2, width: 18, level: 40 },
  { kind: 'track', x: 1000.5, y: 1500.5, ux: 0, uy: 1, sin: 0.9, width: 26, level: 5 },
  { kind: 'track', x: 2100.9, y: 300.2, ux: 0.8, uy: 0.6, sin: 0.4, width: 40, level: 0 },
];

export default async function () {
  return {
    bridges: CROSSINGS.map((c) => {
      const b = RB.bridgeShape(c);
      const px = Math.floor(c.x),
        py = Math.floor(c.y);
      const { mesh, box } = M.buildBridgeMesh(b, px, py);
      return {
        crossing: c,
        px,
        py,
        openings: fnv(Float64Array.from(M.openings(b).flat())),
        box: fnv(Float64Array.from(box)),
        mesh: {
          positions: fnv(mesh.positions),
          normals: fnv(mesh.normals),
          uvs: fnv(mesh.uvs),
          indices: fnv(mesh.indices),
          subMeshes: mesh.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
        },
      };
    }),
  };
}
