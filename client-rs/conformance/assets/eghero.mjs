// The Elite Gates' baked hero fragments (src/world/eliteGates/egHeroFragModel.js): each fragment's model as
// egHeroFragModel packs it and its collider laid at a made-up origin. The meshes are the repo's own bakes
// (src/assets/egfrags), no ARENA2 bytes. Matched by crates/dfo-scene/tests/eghero.rs.
import './_worldpins.mjs';
import { readdirSync } from 'node:fs';
import { egHeroFragModel, egHeroFragCollider } from '../../../src/world/eliteGates/egHeroFragModel.js';
import { fnv } from './_util.mjs';

const dir = new URL('../../../src/assets/egfrags/', import.meta.url);
export default async function () {
  return readdirSync(dir)
    .filter((n) => n.endsWith('.mesh.json'))
    .sort()
    .map((file) => {
    const id = file.replace(/\.mesh\.json$/, ''),
      m = egHeroFragModel(id);
    return {
      id,
      positions: fnv(m.positions),
      normals: fnv(m.normals),
      uvs: fnv(m.uvs),
      indices: fnv(m.indices),
      subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
      collider: fnv(egHeroFragCollider(id, [1.5, -2, 3.25])),
    };
  });
}
