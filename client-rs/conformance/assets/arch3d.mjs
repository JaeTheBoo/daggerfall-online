// Every ARCH3D.BSA mesh as src/formats/arch3dFile.js decomposes it, read in record order on one reader (its scratch
// buffers carry over from record to record, so order matters). Per mesh: counts, and FNV-1a hashes of three flat
// arrays: vertices (x, y, z, nx, ny, nz per point, f32), UVs (u, v per point, f32) and faces (per submesh: texture
// archive, texture record, triangles, plane count; per plane: point count, UV method; i32). A failed record is ok: false.
import { Arch3dFile } from '../../../src/formats/arch3dFile.js';
import { fnv, readArena2 } from './_util.mjs';

export default function (arena2) {
  const f = new Arch3dFile();
  if (!f.load(readArena2(arena2, 'ARCH3D.BSA'))) throw new Error('ARCH3D.BSA did not load');
  const meshes = [];
  for (let i = 0; i < f.count; i++) {
    const id = f.getRecordId(i);
    const m = f.getMesh(i);
    if (m.subMeshes === null) {
      meshes.push({ id, ok: false });
      continue;
    }
    const vertices = [];
    const uvs = [];
    const faces = [];
    for (const sm of m.subMeshes) {
      faces.push(sm.textureArchive, sm.textureRecord, sm.totalTriangles, sm.planes.length);
      for (const p of sm.planes) {
        faces.push(p.points.length, p.uvGenerationMethod);
        for (const q of p.points) {
          vertices.push(q.x, q.y, q.z, q.nx, q.ny, q.nz);
          uvs.push(q.u, q.v);
        }
      }
    }
    meshes.push({
      id,
      ok: true,
      objectId: m.objectId,
      radius: m.radius,
      size: [m.size.x, m.size.y, m.size.z],
      centre: [m.centre.x, m.centre.y, m.centre.z],
      totalVertices: m.totalVertices,
      totalTriangles: m.totalTriangles,
      subMeshes: m.subMeshes.length,
      vertices: fnv(new Float32Array(vertices)),
      uvs: fnv(new Float32Array(uvs)),
      faces: fnv(new Int32Array(faces)),
    });
  }
  return { count: f.count, meshes };
}
