// The merchant yards' drawing as the JS builds it: every picture of merchantYardArt.js yardArt (record, size and a
// hash of its RGBA), and each yard's model of merchantYardModels.js (its buffers' hashes, its sub-meshes and its
// sight marks), with the sign and bench boxes and the keepers' points.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const art = await import('../../../src/world/merchantYards/merchantYardArt.js');
const mod = await import('../../../src/world/merchantYards/merchantYardModels.js');

const model = (m) => ({
  vertexCount: m.positions.length / 3,
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  sight: fnv(m.sight),
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});
const kinds = ['stable', 'transport', 'carpenter'];

export default async function () {
  return {
    art: art.yardArt().map(([rec, img]) => [rec, img.width, img.height, fnv(img.colors)]),
    models: Object.fromEntries(kinds.map((k) => [k, model(mod.buildYardModel(k))])),
    signBoxes: Object.fromEntries(kinds.map((k) => [k, fnv(Float64Array.from(mod.signBoxOf(k)))])),
    bench: fnv(Float64Array.from(mod.benchBoxOf())),
  };
}
