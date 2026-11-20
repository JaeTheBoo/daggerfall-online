// The Orrery's hall (dfo_scene::sd::{hall, hall_art, sky_art, orrery, pillar}): every mesh sdHall.js, sdOrreryModel.js
// and sdPillarModel.js build, their matrices and posed banners, the sky's sign strip and every picture the hall wears.
// Procedural. Matched by crates/dfo-scene/tests/sd_hall.rs.
import './_worldpins.mjs';
import * as H from '../../../src/world/superDungeon/sdHall.js';
import { hallArt } from '../../../src/world/superDungeon/sdHallArt.js';
import { sdSkySigns } from '../../../src/world/superDungeon/sdSkyArt.js';
import * as O from '../../../src/world/superDungeon/sdOrreryModel.js';
import { pillarVisual, sdPillarDials, sdLanterns } from '../../../src/world/superDungeon/sdPillarModel.js';
import { faces } from '../../../src/world/gate/gateModel.js';
import { packRealmFaces } from '../../../src/world/superDungeon/sdRealm.js';
import { fnv } from './_util.mjs';
import { model, picture, f64s } from './_mesh.mjs';

const f32 = (a) => fnv(Float32Array.from(a));
const opt = (m) => (m ? model(m) : null);
export const HOURS = [0, 1, 2.5, 6, 11.75, 12, 13.3, -2];
export const AGES = [-1, 0, 0.5, 1.5, 3, 5];
export const FRAYS = [[0, 48, false], [5, 48, false], [39, 48, false], [40, 48, false], [48, 48, false], [60, 48, false], [3.7, 36, false], [0, 36, false], [0, 48, true]];
export const LITS = [0, 1, 2.5, 6, 9];
export const SLOTS = [0, 1, 7, 12345, 4000000000];
export const POSES = [[3, 0, -1, -1], [6.1, 0.8, 0.3, -1], [100.13, 0.9, -1, 0.5], [7, 0.2, 0.9, 2], [0.1, 0.76, 0.79, Infinity]];

export default async function () {
  const sky = sdSkySigns();
  const banners = AGES.map((age) => {
    const pos = new Float32Array(H.SD_BANNER_VERTS * 3), nrm = new Float32Array(H.SD_BANNER_VERTS * 3);
    H.bannerPose(age, pos, nrm);
    return [fnv(pos), fnv(nrm)];
  });
  const pillars = faces();
  for (let k = 0; k < 4; k++) pillarVisual(pillars, k, { stone: 56, brass: 1 });
  return {
    sky: { width: sky.width, height: sky.height, data: fnv(sky.data) },
    art: hallArt().map(([rec, a]) => [rec, picture(a.albedo), picture(a.emission)]),
    hall: model(H.buildHallModel()),
    stones: [0, 1, 2, 3, 4, 5].map((i) => model(H.buildStoneModel(i))),
    bezels: [0, 1, 2, 3, 4, 5].map((i) => model(H.buildBezelModel(i))),
    hand: model(H.buildHandModel()),
    gear: model(H.buildCrownGearModel()),
    banner: model(H.buildBannerModel()),
    banners,
    lit: LITS.map((n) => opt(H.buildLitModel(n))).concat([opt(H.buildLitModel(3, 17))]),
    fray: FRAYS.map(([n, c, blaze]) => opt(H.buildFrayModel(n, c, { blaze }))),
    band: model(H.buildBandModel()),
    bridge: model(H.buildBridgeModel()),
    plates: [0, 5, 11].map((j) => model(H.buildBridgePlateModel(j))),
    hands: f32([0, 1, 2, 3, 4, 5].flatMap((i) => HOURS.flatMap((h) => [...H.handMatrix(i, h)]))),
    gears: f32([0, 1, 2, 3, 4, 5].flatMap((i) => HOURS.flatMap((h) => [...H.crownGearMatrix(i, h)]))),
    bandM: f32([-0.5, 0, 0.3, 0.999, 1, 2].flatMap((k) => [...H.bandMatrix(k)])),
    plateM: f32([0, 4, 11].flatMap((j) => [-1, 0, 0.25, 0.7, 1].flatMap((k) => [...H.plateMatrix(j, k)]))),
    solids: f32(H.hallSolidTris()),
    floors: f32(H.hallFloorTris()),
    dials: f64s([0, 1, 2, 3, 4, 5].flatMap((i) => H.dialCentre(i))),
    strokes: f64s(['XII', 'I', 'IV', 'VIII', 'IX', 'XI'].flatMap((s) => H.numeralStrokes(s).flat()).concat(H.numeralStrokes('VII', 1.3).flat())),
    hangs: SLOTS.map((s) => f64s(O.ringHang(s).flatMap((h) => [h.tilt, h.axis, h.dir]))),
    poses: f64s(SLOTS.slice(0, 2).flatMap((s) => {
      const hang = O.ringHang(s);
      return POSES.flatMap(([t, fr, sn, co]) => [0, 1, 2, 3, 4, 5].flatMap((k) => [...O.ringPose(k, hang, t, fr, sn, co)]));
    })),
    ringM: f32(POSES.flatMap(([t, fr, sn, co]) => {
      const hang = O.ringHang(3);
      return [0, 1, 2, 3, 4, 5].flatMap((k) => [...O.ringMatrix(k, hang, O.ringPose(k, hang, t, fr, sn, co))]);
    })),
    hubM: f32([0, 0.5, -2, 10].flatMap((s) => [...O.hubMatrix(s)])),
    rings: [0, 1, 2, 3, 4, 5].map((k) => model(O.buildOrbitRing(k))).concat([model(O.buildOrbitRing(2, 12))]),
    hub: model(O.buildOrreryHub()),
    gem: O.gemCentre(),
    pillars: model(packRealmFaces(pillars)),
    pillarDials: f64s(sdPillarDials().flatMap((d) => [d.k, d.j, ...d.at, ...d.n, ...d.right])),
    lanterns: f64s(sdLanterns().flat()),
  };
}
