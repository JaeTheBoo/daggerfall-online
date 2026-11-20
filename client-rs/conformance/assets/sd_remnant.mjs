// The Hour's Remnant, its pictures, the Works and the islands' hang (dfo_scene::sd::{realm_art, hang_art, brass_sky,
// remnant_art, remnant, works, island}): every picture by record, the brass grade and its GLSL, every body mesh and its
// parts, the back-dial, the hand, the lamps, the hearts and the gear, the train and its gears, layGear's options, the
// islands' plans, roots, chains and far set, and every matrix. Procedural. Matched by crates/dfo-scene/tests/sd_remnant.rs.
import './_worldpins.mjs';
import { realmArt } from '../../../src/world/superDungeon/sdRealmArt.js';
import { sdBrassGrade, SD_BRASS_GLSL } from '../../../src/world/superDungeon/sdBrassSky.js';
import { remnantArt, remnantLookArt, tellLit } from '../../../src/world/superDungeon/sdRemnantArt.js';
import * as R from '../../../src/world/superDungeon/sdRemnantModel.js';
import * as W from '../../../src/world/superDungeon/sdWorksModel.js';
import * as I from '../../../src/world/superDungeon/sdIslandModel.js';
import { faces } from '../../../src/world/gate/gateModel.js';
import { packRealmFaces } from '../../../src/world/superDungeon/sdRealm.js';
import { SD_BLOW_COLOR } from '../../../src/scenes/superDungeon/sdRemnantBlows.js';
import { model, picture, f64s } from './_mesh.mjs';

const art = (list) => list.map(([rec, a]) => [rec, picture(a.albedo), picture(a.emission)]);
const mat = (m) => f64s(Float64Array.from(m));
const ENDINGS = [null, 'wayrest', 'blades', 'nowhere'];
const METALS = ['brass', 'gold', 'silver'];

/** layGear in each of its options (sd_remnant.rs lay_gear_sampler, call for call). */
export function layGearSampler() {
  const out = [];
  const at = (u, w, y) => [u * 0.9 + 3, y + 1, w * 1.1 - 2];
  const cases = [
    { r: 5, teeth: 24, at },
    { r: 3, teeth: 12, at, under: true, phase: 0.4, uvM: 3 },
    { r: 2, teeth: 10, at, spokes: false, tipV: [0.3, 0.4], shape: { ...W.SD_WORKS_TOOTH, h: 0.5, rim: 0.3 } },
  ];
  for (const c of cases) {
    const f = faces();
    W.layGear(f, 7, c);
    out.push(model(packRealmFaces(f)));
  }
  return out;
}

export default async function () {
  const grades = [];
  for (const rgb of [[0.1, 0.2, 0.3], [0.9, 0.85, 0.7], [0.5, 0.5, 0.5], [0, 0, 0], [1.2, 1, 1]])
    for (const w of [0, 0.3, 1, 1.5, -1, NaN]) grades.push(...sdBrassGrade(rgb, w));
  const tells = [];
  for (const key of ['sole', 'fist', 'blade', 'rib'])
    for (const heat of [0, 1, 2]) for (let k = 0; k < 64; k++) tells.push(tellLit(key, heat, k % 64, (k * 7) % 32));
  const now = [[0, 0, 0], [3.25, 0.03, 1.2], [17.9, -0.02, -4]];
  const isl = I.SD_HANG_ISLANDS;
  return {
    realmArt: art(realmArt()),
    grades: f64s(grades),
    glsl: SD_BRASS_GLSL,
    remnantArt: art(remnantArt()),
    lookArt: art(remnantLookArt(SD_BLOW_COLOR)),
    tells,
    bodies: METALS.flatMap((m) => ENDINGS.map((e) => model(R.buildRemnantModel(m, e)))),
    parts: [R.buildRemnantParts('brass', null), R.buildRemnantParts('silver', 'sentinel')].map((ps) => ps.map(model)),
    dials: METALS.map((m) => model(R.buildBackDialModel(m))),
    hand: model(R.buildDialHandModel()),
    lamps: model(R.buildRibLampsModel()),
    lampsAt: f64s(Array.from({ length: 8 }, (_, n) => R.ribLampAt(n)).flat()),
    torn: ENDINGS.map((e) => model(R.buildTornHeartModel(e))),
    gear: model(R.buildGearModel()),
    hearts: ENDINGS.map((e) => model(R.buildHeartModel(e))),
    remnantMatrix: [mat(R.remnantMatrix(1, 2, 3, 0.7, 1)), mat(R.remnantMatrix(-4, 0, 9.5, -2.2, R.remnantScale(true)))],
    works: f64s(W.SD_WORKS.flatMap((g) => [g.teeth, g.r, g.x, g.y, g.z, g.w, g.phase, +g.lite, ...g.at])),
    worksGears: W.SD_WORKS.map((g) => model(W.buildWorksGear(g))),
    worksMatrix: W.SD_WORKS.flatMap((g) => now.map((n) => mat(W.worksMatrix(g, n, new Float32Array(16))))),
    layGear: layGearSampler(),
    islands: f64s(isl.flatMap((i) => [i.x, i.z, i.y, i.r, i.seed, i.spires, i.chains, i.gears])),
    plans: [false, true].flatMap((lite) =>
      isl.map((i) => {
        const p = I.hangPlan(i, { lite });
        return [
          p.foot, p.rb, p.L0, p.seed,
          ...p.spires.flatMap((s) => [s.x, s.z, s.R, s.len, s.bendA, s.bend]),
          ...p.anchors.flat(),
          ...p.gears.flatMap((g) => [g.spire, g.t, g.a, g.r, g.teeth]),
        ];
      }),
    ),
    hang: [false, true].flatMap((lite) => I.SD_HANG_STAGES.map((s) => model(I.buildHangModel(s, { lite })))),
    chains: [false, true].flatMap((lite) =>
      isl.map((i) => {
        const c = I.buildChainModel(i, { lite });
        return { model: model(c.model), axle: f64s([...c.axle.p, ...c.axle.d]), m: now.map((n) => mat(I.chainMatrix(c.axle, n, new Float32Array(16)))) };
      }),
    ),
    swing: f64s([0, 0.1, 0.25, 1, 1.5, 2.75, 9.99, -0.3].map(I.chainSwing)),
    far: model(I.buildFarIslandsModel()),
    farMatrix: now.map((n) => mat(I.farIslandsMatrix(n, new Float32Array(16)))),
  };
}
