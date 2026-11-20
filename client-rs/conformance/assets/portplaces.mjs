// A port town's places as the JS builds them: the lighthouse (src/world/lighthouseModel.js: its model, the beacon's
// flames, the gallery's guard, the boxes the host presses) and the shipyard (src/world/shipyardModel.js: its model and
// boxes), both with the yards' face kit (merchantYardModels.js YARD_MESH_KIT), and every picture they wear (portArt.js).
// Procedural: no ARENA2 bytes are read. Recorded: each model's array hashes, sub-meshes and sight marks; dfo_scene::port matches them
// (crates/dfo-scene/tests/portplaces.rs).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const L = await import('../../../src/world/lighthouseModel.js');
const S = await import('../../../src/world/shipyardModel.js');
const A = await import('../../../src/world/portArt.js');

const model = (m) => ({
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  sight: m.sight ? fnv(m.sight) : null,
  vertices: m.positions.length / 3,
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
});
const f64 = (v) => fnv(Float64Array.from(v));

export default async function () {
  const g = L.guardBand();
  return {
    lighthouse: model(L.buildLighthouseModel()),
    fire: model(L.buildLighthouseFire()),
    guard: { positions: fnv(g.positions), indices: fnv(g.indices) },
    lighthouseBoxes: f64([...L.doorBox(), ...L.hatchBox(), ...L.lanternBox(), ...L.STEP_BOX, ...Object.values(L.LIGHTHOUSE_POINTS).flat()]),
    shipyard: model(S.buildShipyardModel()),
    art: A.portArt().map(([rec, img]) => [rec, img.width, img.height, fnv(img.colors)]),
    how: Object.entries(A.PORT_HOW).map(([rec, h]) => [Number(rec), h.cutout, h.glows]),
    shipyardBoxes: f64([...S.shipsSignBox(), ...S.hullBox(), ...S.noticesBox(), ...S.crewSignBox(), ...S.HULL_STATIONS]),
  };
}
