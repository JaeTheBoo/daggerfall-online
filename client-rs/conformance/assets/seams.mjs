// The holes in Daggerfall's own models, closed (src/world/arch3dSeams.js patchSeams): every ARCH3D mesh read in record
// order (the reader's scratch carries over), and for each model with seam rules the patched corners' positions
// (x, y, z per point, f32) as an FNV hash, with how many corners the rules moved.
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { SEAM_RULES, patchSeams } from '../../../src/world/arch3dSeams.js';
import { fnv, readArena2 } from './_util.mjs';

export default function (arena2) {
  const f = new Arch3dFile();
  if (!f.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const models = {};
  for (let i = 0; i < f.count; i++) {
    const id = f.getRecordId(i);
    const m = f.getMesh(i);
    if (!SEAM_RULES[id] || m.subMeshes === null) continue;
    const p = patchSeams(id, m);
    const xyz = [];
    let moved = 0;
    p.subMeshes.forEach((sm, s) =>
      sm.planes.forEach((pl, k) =>
        pl.points.forEach((q, j) => {
          xyz.push(q.x, q.y, q.z);
          if (q !== m.subMeshes[s].planes[k].points[j]) moved++;
        }),
      ),
    );
    models[id] = { points: xyz.length / 3, moved, xyz: fnv(Float32Array.from(xyz)) };
  }
  return { models };
}
