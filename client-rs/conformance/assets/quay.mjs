// A berth's quay as the JS draws it (src/world/quayModel.js buildQuayModel, buildGangwayModel) from plans
// src/systems/naval/quays.js planQuay lays on a made-up coast: a short quay with the crane, a second berth, and a long
// pier over a shelf (its jetty, lamps and ramp). Procedural: no ARENA2 bytes are read. Recorded: each plan (the rules'
// output, the Rust side's input) and its model's array hashes; dfo_scene::port::quay matches them
// (crates/dfo-scene/tests/quay.rs).
import './_worldpins.mjs';
import { fnv } from './_util.mjs';

const Q = await import('../../../src/systems/naval/quays.js');
const M = await import('../../../src/world/quayModel.js');
const { findHarbour } = await import('../../../src/systems/naval/shipLife.js');

const SEA = 34;
const coast = (x, z) => !(z > 200 || (x > 300 && x < 400 && z > -300));
const H = findHarbour({ rect: { minX: -100, maxX: 100, minZ: 220, maxZ: 420 }, isWater: coast });
const beach = (x, z) => (coast(x, z) ? SEA - 8 : SEA + 3);
const shelf = (x, z) => (z > 200 ? SEA + 2 : z > 140 ? SEA - 1.2 : SEA - 8);
const low = (x, z) => (z > 200 ? SEA + 0.4 : z > 140 ? SEA - 1.2 : SEA - 8);
const far = findHarbour({ rect: { minX: -100, maxX: 100, minZ: 220, maxZ: 420 }, isWater: (x, z) => shelf(x, z) < SEA - 3 });

const model = (m) => ({
  positions: fnv(m.positions),
  normals: fnv(m.normals),
  uvs: fnv(m.uvs),
  indices: fnv(m.indices),
  subMeshes: m.subMeshes.map((s) => [s.textureArchive, s.textureRecord, s.startIndex, s.primitiveCount]),
  collider: m.collider ? [m.collider.positions.length / 3, m.collider.indices.length] : null,
});

export default async function () {
  const plans = [
    Q.planQuay({ berth: H.berths[0], hull: H.hull, key: 'port:1', index: 0, seaY: SEA, groundAt: beach }),
    Q.planQuay({ berth: H.berths[1], hull: H.hull, key: 'port:1', index: 1, seaY: SEA, groundAt: beach }),
    Q.planQuay({ berth: far.berths[0], hull: H.hull, key: 'port:2', index: 0, seaY: SEA, groundAt: shelf }),
    Q.planQuay({ berth: far.berths[0], hull: H.hull, key: 'port:3', index: 0, seaY: SEA, groundAt: low }),
  ];
  return {
    quays: plans.map((plan) => ({ plan, model: model(M.buildQuayModel(plan)) })),
    gangway: model(M.buildGangwayModel()),
  };
}
