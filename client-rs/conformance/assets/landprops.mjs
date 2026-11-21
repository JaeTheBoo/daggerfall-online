// The landmarks past the Bay as the JS makes them (src/world/lands/landPropMesh.js landPropMesh): every kind, variant
// and LOD, each as FNV hashes of its vertex buffers, its submeshes and its measures (top, reach, stalk, foot, parts).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const { landPropMesh, LAND_KINDS, LAND_VARIANTS, LAND_LODS } = await import('../../../src/world/lands/landPropMesh.js');
const f64 = (v) => fnv(Float64Array.from(v));

export default async function () {
  const meshes = [];
  for (const kind of LAND_KINDS)
    for (let variant = 0; variant < LAND_VARIANTS[kind]; variant++)
      for (let lod = 0; lod < LAND_LODS; lod++) {
        const g = landPropMesh(kind, variant, lod);
        meshes.push({
          kind,
          variant,
          lod,
          vertexCount: g.positions.length / 3,
          positions: fnv(g.positions),
          normals: fnv(g.normals),
          uvs: fnv(g.uvs),
          subs: g.subs,
          measures: f64([g.top, g.reach, g.stalk, g.foot]),
          parts: f64(g.parts.flatMap((p) => [p.x, p.z, p.r, p.h])),
        });
      }
  return { kinds: LAND_KINDS, meshes };
}
