// The Unmoored Steps and the Rift (dfo_scene::sd::{steps, steps_art, rift, rift_art}): every step mesh, the dissolve
// stages, the pendulum (both tiers), the Crumble's chunks (both tiers), the grit, waystone, vane (each Ending and none),
// the checkpoints, the breath, the colliders and edges, the vane's yaw; every Steps and Rift picture; the Rift's parts at
// two sizes, the iris at several apertures, the shards, the studs at several counts, the Return whole and in parts, its
// hand and plate. Procedural. Matched by crates/dfo-scene/tests/sd_steps.rs.
import './_worldpins.mjs';
import * as M from '../../../src/world/superDungeon/sdStepsModel.js';
import * as A from '../../../src/world/superDungeon/sdStepsArt.js';
import * as R from '../../../src/world/superDungeon/sdRiftModel.js';
import { sdRiftArt } from '../../../src/world/superDungeon/sdRiftArt.js';
import { SD_COURSE } from '../../../src/world/superDungeon/sdSteps.js';
import { model, picture, f64s } from './_mesh.mjs';

const art = (a) => ({ albedo: picture(a.albedo), emission: picture(a.emission) });

export default async function () {
  const C = A.SD_CRUMBLE_CRACKS;
  return {
    steps: M.SD_STEP_KINDS.map((k) => model(M.buildStepModel(k))),
    dissolve: M.SD_BEAT_DISSOLVE.keep.map((k) => model(M.buildBeatDissolve(k))),
    tris: M.SD_STEP_KINDS.map((k) => {
      const t = M.stepTris(k);
      return [f64s(t.positions), t.indices];
    }),
    edges: M.SD_STEP_KINDS.map((k) => f64s(M.stepEdges(k).flat(2))),
    pendulum: [model(M.buildPendulum()), model(M.buildPendulum({ teeth: false }))],
    pendulumAngle: f64s([-40, -3, -0.5, 0, 1.25, 2, 30].map(M.pendulumAngle)),
    chunks: [4, 2].map((n) => M.buildCrumbleChunks(n).map((c) => ({ ...model(c.model), at: f64s(c.at), poly: f64s(c.poly.flat()) }))),
    grit: [model(M.buildGritModel()), model(M.buildGritModel(7))],
    waystone: model(M.buildWaystoneModel()),
    waystones: f64s(M.SD_WAYSTONES.flat()),
    vaneAt: f64s(M.SD_VANE.at),
    vane: [null, 'daggerfall', 'sentinel', 'wayrest', 'orsinium', 'underking', 'blades', 'nobody'].map((e) => model(M.buildVaneModel(e))),
    vaneYaw: f64s(Array.from({ length: 120 }, (_, k) => M.vaneYawAt(k * 0.173 - 7))),
    checks: model(M.buildChecksModel()),
    checkFloor: f64s(M.checkFloorTris()),
    breath: model(M.buildBreathModel()),
    course: SD_COURSE.end,
    cracks: f64s([...C.at, ...C.across.flat(), ...C.along.flat(), ...C.branches.flat(2)]),
    crackDistance: f64s(Array.from({ length: 50 }, (_, k) => A.crackDistance(k * 0.05 - 1.2, 1.1 - k * 0.045)).flat()),
    hourAngle: f64s([[0, 1], [1, 0], [0, -1], [-1, 0], [-0.3, 0.2], [0.5, -0.7]].map(([x, z]) => A.hourAngle(x, z))),
    stepsArt: A.stepsArt().map(([rec, a]) => [rec, art(a)]),
    beatWarn: [art(A.beatArt(10, false, 0x5d92, { warn: [250, 250, 250], dash: true })), art(A.beatArt(3, true, 77, { dash: true }))],
    seeded: [art(A.driftArt(9)), art(A.riserArt(10)), art(A.crumbleArt(2, 11)), art(A.partsArt(false, 12))],
    riftArt: sdRiftArt().map(([rec, a]) => [rec, art(a)]),
    rift: [3.2, 5.5].map((size) => ({
      centreY: R.riftCentreY(size),
      gear: model(R.buildRiftGear(size)),
      ring: model(R.buildHourRing(size)),
      studs: [[24, 0], [10, 3], [0, 0], [20, 10]].map(([l, e]) => model(R.buildRiftStuds(size, l, e))),
      iris: [0, 0.3, 0.75, 1, 1.4, -0.2].map((a) => model(R.irisModel(size, a))),
      shards: [0, 1, 2].map((k) => model(R.buildRiftShard(size, k))),
      stat: [model(R.buildRiftStatic(size)), model(R.buildRiftStatic(size, { archive: 302, record: 3 }))],
    })),
    ret: [[2.2, 3.4], [1.6, 2.8]].map(([w, h]) => ({
      whole: model(R.buildReturnModel(w, h)),
      parts: R.SD_RETURN_PARTS.map((n) => model(R.buildReturnParts(w, h)[n])),
      spring: R.returnSpringAt(w, h),
      dial: f64s(R.returnDialAt(h)),
    })),
    hand: model(R.buildReturnHand()),
    plate: model(R.buildReturnPlate()),
  };
}
