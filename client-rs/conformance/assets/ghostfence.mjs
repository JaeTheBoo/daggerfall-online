// The Ghostfence's models as the JS makes them (src/world/tamriel/ghostfenceModel.js): the pylon's model and solid,
// its footing at a few depths, Ghostgate's model and solid, and the fence's two pictures, each as FNV hashes of its
// buffers and its sub-meshes.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const gf = await import('../../../src/world/tamriel/ghostfenceModel.js');

/** A model's buffers and layout as hashes. */
const geo = (g) => ({
  vertexCount: g.positions.length / 3,
  positions: fnv(g.positions),
  normals: fnv(g.normals),
  uvs: fnv(g.uvs),
  indexCount: g.indices.length,
  indices: fnv(g.indices),
  subMeshes: g.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});
const pic = (p) => ({ width: p.width, height: p.height, data: fnv(p.data) });

export default async function () {
  const pics = gf.ghostfencePictures();
  return {
    pylonModel: geo(gf.pylonModel()),
    pylonSolid: geo(gf.pylonSolid()),
    footings: [0, 0.5, 4, 24].map((d) => {
      const f = gf.pylonFooting(d);
      return { depth: d, model: geo(f.model), solid: geo(f.solid) };
    }),
    ghostgateModel: geo(gf.ghostgateModel()),
    ghostgateSolid: geo(gf.ghostgateSolid()),
    pictures: { stone: pic(pics.stone), orb: pic(pics.orb) },
  };
}
