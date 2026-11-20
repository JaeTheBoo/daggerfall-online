// Falinesti's and Helstrom's landmarks as the model door serves them (capitalModels.js installCapitals:
// vanillaTexels(northward(build()))): the Great Graht-Oak (capitalFalinesti.js) and the Xanmeer, the Hist, the
// boardwalks and the palisade (capitalHelstrom.js), each as FNV hashes of its buffers and its sub-meshes.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const { vanillaTexels, northward } = await import('../../../src/world/capitalModels.js');
const { buildGrahtOak } = await import('../../../src/world/capitalFalinesti.js');
const he = await import('../../../src/world/capitalHelstrom.js');
const { CAPITAL_MODELS } = await import('../../../src/world/tamrielCapitals.js');

const geo = (g) => ({
  vertexCount: g.positions.length / 3,
  positions: fnv(Float32Array.from(g.positions)),
  normals: fnv(Float32Array.from(g.normals)),
  uvs: fnv(Float32Array.from(g.uvs)),
  indexCount: g.indices.length,
  indices: fnv(Uint32Array.from(g.indices)),
  subMeshes: g.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});

export default async function () {
  const builds = {
    [CAPITAL_MODELS.grahtOak]: buildGrahtOak,
    [CAPITAL_MODELS.xanmeer]: he.buildXanmeer,
    [CAPITAL_MODELS.hist]: he.buildHist,
    [CAPITAL_MODELS.helstromWalks]: he.buildHelstromWalks,
    [CAPITAL_MODELS.palisade]: he.buildPalisade,
  };
  const models = {};
  for (const [id, build] of Object.entries(builds)) models[id] = geo(vanillaTexels(northward(build())));
  return { models };
}
