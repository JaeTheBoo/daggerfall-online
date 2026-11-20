// What a body passes in a placed model (src/world/signSolid.js sightMarksOf): every ARCH3D shop sign (43700-43799)
// through dfMeshToModel, and the Great Graht-Oak as the model door serves it, each as how many triangles it has, how
// many a body passes and an FNV hash of the marks (null when the model is all a body's).
import './_worldpins.mjs';
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { dfMeshToModel } from '../../../src/world/meshReader.js';
import { fnv, readArena2 } from './_util.mjs';

const { sightMarksOf } = await import('../../../src/world/signSolid.js');
const { vanillaTexels, northward } = await import('../../../src/world/capitalModels.js');
const { buildGrahtOak } = await import('../../../src/world/capitalFalinesti.js');

const out = (marks, tris) =>
  marks ? { tris, passed: marks.reduce((a, b) => a + b, 0), marks: fnv(marks) } : { tris, marks: null };

export default async function (arena2) {
  const arch = new Arch3dFile();
  if (!arch.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const models = {};
  for (let id = 43690; id <= 43800; id++) {
    const i = arch.getRecordIndex(id);
    if (i === -1) continue;
    const m = dfMeshToModel(arch.getMesh(i), () => ({ width: 64, height: 64 }));
    models[id] = out(sightMarksOf(id, m), m.indices.length / 3);
  }
  const oak = vanillaTexels(northward(buildGrahtOak()));
  models[910140] = out(sightMarksOf(910140, oak), oak.indices.length / 3);
  return { models };
}
