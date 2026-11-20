// World of Daggerfall's stretched pieces as the JS re-maps them (src/world/worldOfDaggerfall/wodRockUv.js wodRockUvs):
// ARCH3D's rock pebbles and a fort's, a dock's planks through dfMeshToModel (every texture 64 x 64), each under a few
// matrices (uniform, a pebble's small stretch, a palisade's, a mountain's, a float32 scale of 4), its arrays hashed or
// 'same' where the model comes back as it was.
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { dfMeshToModel } from '../../../src/world/meshReader.js';
import { wodRockUvs, pieceStretch } from '../../../src/world/worldOfDaggerfall/wodRockUv.js';
import { fnv, readArena2 } from './_util.mjs';

export const MODELS = [60610, 60714, 60720, 41719, 43001, 58041, 6804, 61027, 41106];
export const SCALES = [
  [2.65, 2.65, 2.65],
  [1.2, 1, 1],
  [6, 2, 4],
  [200, 5800, 300],
  [3.9999998, 1, 1],
];
/** T * R * S, column-major, R a turn about y of cos 0.6 / sin 0.8, as a float32 matrix. */
export function matrixOf([sx, sy, sz]) {
  return Float32Array.from([0.6 * sx, 0, -0.8 * sx, 0, 0, sy, 0, 0, 0.8 * sz, 0, 0.6 * sz, 0, 12.5, -3, 40, 1]);
}

export default async function (arena2) {
  const arch = new Arch3dFile();
  if (!arch.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const cases = [];
  for (const id of MODELS) {
    const i = arch.getRecordIndex(id);
    if (i === -1) {
      cases.push({ id, missing: true });
      continue;
    }
    const cpu = dfMeshToModel(arch.getMesh(i), () => ({ width: 64, height: 64 }));
    for (const s of SCALES) {
      const m = matrixOf(s);
      const out = wodRockUvs(cpu, m, id);
      cases.push({
        id,
        scale: s,
        stretch: fnv(Float64Array.from([pieceStretch(m)])),
        out:
          out === cpu
            ? 'same'
            : {
                vertexCount: out.positions.length / 3,
                positions: fnv(out.positions),
                normals: fnv(out.normals),
                uvs: fnv(out.uvs),
                indices: fnv(out.indices),
              },
      });
    }
  }
  return { cases };
}
