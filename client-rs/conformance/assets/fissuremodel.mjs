// A brass fissure's model (dfo_scene::fissure_model): fissureModel.js's layout, vents, solids, clearances, stands and
// model under made-up ground. Procedural: no ARENA2 bytes. Matched by crates/dfo-scene/tests/fissuremodel.rs.
import './_worldpins.mjs';
import * as M from '../../../src/world/fissureModel.js';
import { model, f64s } from './_mesh.mjs';

export const IDS = [[0, 0, 0, 0], [3, 1, 12, 2], [20001, 2, 405, 0], [7, 3, 5, 4]];
// Made-up ground, written the same in the Rust test.
export const GROUNDS = [
  () => 0,
  (x, z) => 0.02 * x * x - 0.03 * z + 0.01 * x * z,
  (x, z) => (x > 3 ? NaN : 0.1 * z + 0.5),
];
export const PARTS = [{}, { ground: false }, { solid: false }];
export const STANDS = [[0, [7, 10], false], [5, [7, 10], true], [12, [7, 10], false], [3, [2, 3], true]];
const POINTS = [];
for (let x = -11; x <= 11; x += 1.5) for (let z = -9; z <= 9; z += 1.25) POINTS.push([x, z]);

const id = ([n, stage, area, k]) => ({ n, stage, area, k });

export default async function () {
  return {
    layouts: IDS.map((i) => {
      const L = M.fissureLayout(id(i));
      return f64s([
        ...L.spine.flatMap((s) => [s.x, s.z, s.w]),
        ...L.branches.flatMap((b) => b.flatMap((s) => [s.x, s.z, s.w])),
        ...L.slabs.flatMap((s) => [s.x, s.z, s.len, s.wid, s.lift, s.side, s.a]),
        ...L.cogs.flatMap((g) => [g.x, g.z, g.r, g.a, g.lean]),
        L.pipe.x, L.pipe.z, L.pipe.a, L.pipe.gap, L.pillar.x, L.pillar.z, L.pillar.a,
      ]);
    }),
    vents: IDS.map((i) => f64s(M.fissureVents(id(i)).flat())),
    solids: IDS.map((i) => {
      const S = M.fissureSolids(M.fissureLayout(id(i)));
      return f64s([...S.boxes.flatMap((b) => [b.x, b.z, b.a, b.hx, b.hz]), ...S.rods.flatMap((r) => [r.x0, r.z0, r.x1, r.z1, r.r]),
        ...POINTS.map(([x, z]) => M.solidClearance(S, x, z))]);
    }),
    stands: IDS.flatMap((i) => STANDS.map(([n, ring, colossus]) => {
      const s = M.fissureStands(id(i), n, { ring, colossus });
      return [s.foes.length, f64s(s.foes.flat()), s.colossus ? f64s(s.colossus) : null];
    })),
    models: IDS.flatMap((i) => GROUNDS.flatMap((g) => PARTS.map((p) => model(M.buildFissureModel(id(i), g, p))))),
    bare: M.FISSURE_BARE_R,
  };
}
