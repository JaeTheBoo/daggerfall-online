// The figureheads as the JS builds them: figureheadArt.js carvingArt (each picture's record, size and RGBA hash),
// roleRecords under each paint, and figureheadModels.js's every carving (its buffers' hashes, sub-meshes and sight),
// as built and under one paint. The ship paints and the carvings' ids are the rules' and travel with it as data.
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const art = await import('../../../src/world/ships/figureheadArt.js');
const mod = await import('../../../src/world/ships/figureheadModels.js');
const livery = await import('../../../src/systems/naval/shipLivery.js');
const heads = await import('../../../src/systems/naval/figurehead.js');

const model = (m) => ({
  vertexCount: m.positions.length / 3,
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  sight: fnv(m.sight),
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});

export default async function () {
  const ids = heads.FIGUREHEADS.filter(Boolean);
  return {
    paints: livery.SHIP_PAINTS.slice(1).map((p) => p.rgb),
    ids,
    art: art.carvingArt().map(([rec, img]) => [rec, img.width, img.height, fnv(img.colors)]),
    roles: [-1, 0, 3, livery.PAINT_MAX, livery.PAINT_MAX + 1, 2.5].map((p) => {
      const r = art.roleRecords(p);
      return [p, [0, 1, 2, 3, 4].map((k) => r[k])];
    }),
    recordRgb: Array.from({ length: livery.PAINT_MAX + 5 }, (_, r) => [...art.recordRgb(r)]),
    carvings: Object.fromEntries(ids.map((id) => [id, model(mod.carvingModel(id))])),
    painted: Object.fromEntries(ids.map((id) => [id, mod.paintedCarving(id, 5).subMeshes.map((s) => [s.role, s.textureRecord])])),
    box: mod.CARVING_BOX,
  };
}
