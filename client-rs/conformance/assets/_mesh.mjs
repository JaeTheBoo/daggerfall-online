// Shared by the src/world drawing parts (sd*, cards, stars, interiors): a packed model and a picture as FNV hashes.
// Procedural: none of these read ARENA2 bytes.
import { fnv } from './_util.mjs';

/** A packed model ({ positions, normals, uvs, indices, subMeshes }) as its array hashes and sub-meshes. */
export const model = (m) => ({
  positions: fnv(Float32Array.from(m.positions)),
  normals: fnv(Float32Array.from(m.normals)),
  uvs: fnv(Float32Array.from(m.uvs)),
  indices: fnv(Uint32Array.from(m.indices)),
  vertices: m.positions.length / 3,
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});

/** A picture ({ width, height, colors }) as its size and its texels' hash. */
export const picture = (img) => ({ width: img.width, height: img.height, colors: fnv(Uint8Array.from(img.colors)) });

/** Numbers as a hash of their 64-bit floats. */
export const f64s = (a) => fnv(Float64Array.from(a));
