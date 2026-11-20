// Elite Gate meshes (src/world/eliteGates): the arc's one mesh kit (meshKit.js createMeshKit, every shape it lays and
// its pack, meshKitBounds), the Spire's underside (egUndersideModel.js buildEgUndersideModel) in each band, in the
// fall's dress and in THE WRECK's (egVista.js EG_VISTA_UNDER_DRESS), and egPlatformModel.js's tube lid and isle.
// Procedural: no ARENA2 bytes are read. Recorded: each packed model's array hashes and sub-meshes; dfo_scene::elite
// matches them (crates/dfo-scene/tests/elitegates.rs).
import { createMeshKit, meshKitBounds } from '../../../src/world/eliteGates/meshKit.js';
import { buildEgUndersideModel } from '../../../src/world/eliteGates/egUndersideModel.js';
import { EG_VISTA_UNDER_DRESS } from '../../../src/world/eliteGates/egVista.js';
import { egIsleModel, egTubeLidModel } from '../../../src/world/eliteGates/egPlatformModel.js';
import { fnv } from './_util.mjs';

const model = (m) => ({
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  vertices: m.positions.length / 3,
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});

/** Every shape the kit lays, each in its own record (so a wrong one names itself by its sub-mesh), packed once. */
export function kitSampler() {
  const kit = createMeshKit({ start: 4 });
  kit.tri(1, [0, 0, 0], [1, 0, 0], [0, 1, 0]);
  kit.tri(1, [0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, -1], true, [0.1, 0.2], [0.3, 0.4], [0.5, 0.6]);
  kit.tri(1, [2, 0, 0], [3, 1, 0], [2, 1, 1], [9, 9, 9], false);
  kit.quad(2, [0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1], [0, -1, 0]);
  kit.quad(2, [0, 2, 0], [1, 2, 0], [1, 3, 1], [0, 3, 1], [0.5, 0, 0.5], false);
  kit.box(3, [-1.25, 0, -0.5], [2, 3.5, 1.75]);
  kit.box(3, [0, -2, 0], [4, -1.7, 3], { skip: ['bottom', 'nz'], uvScale: 0.25 });
  kit.prism(4, [[0, 0], [3, 0.5], [2.5, 2], [-0.5, 1.5], [-1, 0.25]], -1.5, 0.75, { bottom: true });
  kit.prism(4, [[5, 5], [5, 7], [8, 6]], 0, 2, { top: false, uvScale: 0.3 });
  kit.extrude(5, [[-0.3, -0.4], [0.3, -0.4], [0.3, 0.4], [-0.3, 0.4]], [1, 2, 3], [7, 1.5, -2]);
  kit.extrude(5, [[0, 0], [1, 0.2], [0.4, 1.1]], [0, 0, 0], [0, 0.5, 4], { caps: false, uvScale: 1 });
  kit.lathe(6, [[0, -3], [0, -2.5], [0.42, -2], [0.6, -1.75], [0.6, -0.7], [0.85, -0.35], [0.85, 0]], 8, { centre: [3, -4.5, -2] });
  kit.lathe(6, [[1, 0], [1.5, 1], [0, 2]], 5, { a0: 0.3, a1: 2.1, uvScale: 0.7 });
  kit.sweep(7, [[-0.1, -0.1], [0.1, -0.1], [0.1, 0.1], [-0.1, 0.1]], [[0, 0, 0], [1, 0.5, 0], [2, 0.25, 1.5], [2.5, 3, 2]]);
  kit.sweep(7, [[0, -0.2], [0.2, 0.1], [-0.2, 0.1]], [[0, 0, 0], [3, 0, 0], [3, 0, 3], [0, 1, 3]], { closed: true });
  kit.sweep(7, [[0, 0], [1, 0], [0, 1]], [[0, 0, 0], [0, 4, 0]]);
  const src = { positions: [0, 0, 0, 1, 0, 0, 0, 1, 0, 1, 1, 0.5], normals: [0, 0, 1, 0, 0, 1, 0, 0.6, 0.8, 0, 0, 1], uvs: [0, 0, 1, 0, 0, 1, 0.25, 0.75], indices: [0, 1, 2, 1, 3, 2] };
  kit.mesh(8, src, { at: [10, -2, 0.5] });
  kit.mesh(8, src, { start: 3, count: 1 });
  return kit;
}

export default async function () {
  const kit = kitSampler();
  const packed = kit.pack(38241);
  const b = meshKitBounds(packed.positions);
  const out = {
    kit: { ...model(packed), triangles: kit.triangleCount, bounds: [...b.box, ...b.centre, b.r] },
    underside: [],
    wreck: [],
    lid: [],
    isle: [],
  };
  for (let band = 0; band < 4; band++) {
    out.underside.push(model(buildEgUndersideModel(band)));
    out.wreck.push(model(buildEgUndersideModel(band, { recs: EG_VISTA_UNDER_DRESS })));
    out.lid.push(model(egTubeLidModel(band, 6 + band, 4.5, 3.25)));
    out.isle.push(model(egIsleModel(band, 9 + band * 1.5)), model(egIsleModel(band, 7.25, { down: 3.1, lite: true })));
  }
  return out;
}
