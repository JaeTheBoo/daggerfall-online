// Torval's landmarks (dfo_scene::makers::torval) against src/world/capitalTorval.js: each model as built (the map's
// frame) and as the model door serves it (northward, at vanilla's texel density), the palace's door, the estate's beds
// and the walls' towers. Procedural: reads no ARENA2 bytes. Matched by crates/dfo-scene/tests/torval.rs.
import './_worldpins.mjs';
import * as T from '../../../src/world/capitalTorval.js';
import { estateBeds } from '../../../src/world/capitalPlans.js';
import { northward, vanillaTexels, CAPITAL_TEXEL_METRES } from '../../../src/world/capitalModels.js';
import { model, f64s } from './_mesh.mjs';

const MODELS = [
  [910150, T.buildManePalace],
  [910151, T.buildTwoMoonsTemple],
  [910152, T.buildTorvalQuay],
  [910153, T.buildTorvalWall],
  [910154, T.buildManeEstate],
];

export default async function () {
  const door = T.buildManePalace().doors[0];
  return {
    built: MODELS.map(([id, f]) => [id, model(f())]),
    served: MODELS.map(([id, f]) => [id, model(vanillaTexels(northward(f()), CAPITAL_TEXEL_METRES))]),
    door: [door.index, door.type, ...['vert0', 'vert1', 'vert2', 'normal'].flatMap((k) => [door[k].x, door[k].y, door[k].z])],
    beds: f64s(estateBeds().flat()),
    towers: f64s(T.torvalTowers().flat()),
  };
}
