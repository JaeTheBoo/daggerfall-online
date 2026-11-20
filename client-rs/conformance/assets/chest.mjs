// The owner's chest (src/world/chestModel.js): each classic chest's model and the Aurum coffer shut and open, as FNV
// hashes of their buffers and their sub-meshes.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const C = await import('../../../src/world/chestModel.js');

const geo = (g) => ({
  vertexCount: g.positions.length / 3,
  positions: fnv(g.positions),
  normals: fnv(g.normals),
  uvs: fnv(g.uvs),
  indices: fnv(g.indices),
  subMeshes: g.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});

export default async function () {
  const models = {};
  for (const id of C.CHEST_MODELS) models[id] = geo(C.chestModel(C.CHEST_BOXES[id], C.CHEST_LOOKS[id]));
  models[C.AURUM_COFFER_MODELS.shut] = geo(C.chestModel(C.AURUM_COFFER_BOX, C.AURUM_COFFER_LOOK));
  models[C.AURUM_COFFER_MODELS.open] = geo(C.chestModel(C.AURUM_COFFER_BOX, C.AURUM_COFFER_LOOK, true));
  return { models };
}
