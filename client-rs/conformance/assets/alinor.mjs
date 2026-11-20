// Alinor's landmarks as the model door serves them (capitalModels.js: vanillaTexels(northward(build()))), from
// capitalAlinor.js, and its measures' helpers (alinorStairY, alinorAbutments, alinorTowers, alinorRiverGaps).
// Procedural: no ARENA2 bytes.
import './_worldpins.mjs';
import { model, f64s } from './_mesh.mjs';

const A = await import('../../../src/world/capitalAlinor.js');
const { vanillaTexels, northward } = await import('../../../src/world/capitalModels.js');
const { CAPITAL_MODELS } = await import('../../../src/world/tamrielCapitals.js');

export default async function () {
  const built = {
    [CAPITAL_MODELS.alinorPalace]: A.buildAlinorPalace,
    [CAPITAL_MODELS.alinorHarbour]: A.buildAlinorHarbour,
    [CAPITAL_MODELS.alinorWall]: A.buildAlinorWall,
    [CAPITAL_MODELS.alinorBridges]: A.buildAlinorBridges,
  };
  const g = A.alinorRiverGaps();
  return {
    models: Object.fromEntries(Object.entries(built).map(([id, b]) => [id, model(vanillaTexels(northward(b())))])),
    stairY: f64s([-10, 0, 40, 55, 70, 97, 120].map((z) => A.alinorStairY(z))),
    abutments: f64s(A.alinorAbutments().flat()),
    towers: f64s(A.alinorTowers().flat()),
    riverGaps: f64s([...g.east, ...g.west]),
  };
}
